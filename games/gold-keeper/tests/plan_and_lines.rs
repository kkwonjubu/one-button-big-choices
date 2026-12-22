//! The gold formula, the plan ranges and the two result lines (sections 4, 5, 7 and 8 of the
//! G2 spec).

use gold_keeper::plan::{APPROACH, FIRST_WARNING, LATER_WARNING};
use gold_keeper::{
    best_line, fix_line, gold_at, play, play_with, tenths, Autoplayer, BestLine, Event, FixLine,
    Match, Phase, Plan,
};

#[test]
fn gold_formula_matches_the_spec() {
    assert_eq!(gold_at(0), 0);
    assert_eq!(gold_at(180), 25);
    assert_eq!(gold_at(300), 57);
    assert_eq!(gold_at(420), 101);
    // floor(4 t + 1.5 t^2) for every tick up to 20 s, against a float reference.
    for k in 0..=1200u32 {
        let t = f64::from(k) / 60.0;
        let want = (4.0 * t + 1.5 * t * t + 1e-9).floor() as u32;
        assert_eq!(gold_at(k), want, "tick {k}");
    }
}

#[test]
fn plan_ranges_and_strength() {
    for seed in 1..=500u64 {
        for sortie in 1..=12u32 {
            let p = Plan::new(seed, sortie);
            let (lo, hi) = if sortie == 1 {
                FIRST_WARNING
            } else {
                LATER_WARNING
            };
            assert!((lo..=hi).contains(&p.warning));
            assert!((APPROACH.0..=APPROACH.1).contains(&p.approach));
            assert_eq!(p.arrival, p.warning + p.approach);
            assert!((-70.0..=70.0).contains(&p.angle_deg));
        }
    }
    let s: Vec<f64> = (1..=8).map(|n| Plan::new(1, n).strength).collect();
    let want = [1.0, 0.86, 0.72, 0.58, 0.44, 0.30, 0.22, 0.22];
    for (a, b) in s.iter().zip(want) {
        assert!((a - b).abs() < 1e-9, "{a} vs {b}");
    }
}

#[test]
fn presses_in_over_do_nothing_and_are_not_counted() {
    let mut m = play(1207, Autoplayer::Ideal);
    let before = (m.events().len(), m.presses().len(), m.score());
    m.step(true);
    assert_eq!(m.phase(), Phase::Over);
    assert_eq!((m.events().len(), m.presses().len(), m.score()), before);
}

#[test]
fn reports_while_playing() {
    let mut m = Match::new(42);
    assert_eq!(m.seconds_left(), 45.0);
    m.step(true);
    for _ in 0..60 {
        m.step(false);
    }
    assert_eq!(m.phase(), Phase::Camp);
    assert_eq!(m.hunter_progress(), None);
    let plan = *m.current_plan().unwrap();
    while m.camp_timer() < plan.warning {
        m.step(false);
    }
    assert!(m.warning_shown());
    assert_eq!(m.hunter_progress(), Some(0.0));
    assert_eq!(m.carried_gold(), gold_at(plan.warning));
    assert_eq!(m.seconds_left(), f64::from(2700 - m.clock()) / 60.0);
}

#[test]
fn best_line_cases() {
    assert_eq!(best_line(10, None), BestLine::First);
    assert_eq!(best_line(15, Some(10)), BestLine::NewBest { by: 5 });
    assert_eq!(best_line(10, Some(10)), BestLine::SameAsBest);
    assert_eq!(best_line(7, Some(10)), BestLine::Below { by: 3 });
}

#[test]
fn fix_line_cases() {
    // Never: every sortie is reached with no recall.
    let m = play(1207, Autoplayer::Never);
    let w = m.worst_loss().unwrap();
    assert_eq!(
        fix_line(&m),
        FixLine::ReachedNoRecall {
            gold: w.gold,
            ticks_after_warning: Plan::new(1207, w.sortie).approach
        }
    );
    // LateThenIdeal on seed 1207: the recall of sortie 1 comes 24 ticks before the arrival and
    // is reached in Recall with 63 gold, 129 ticks after the warning. At the end 2 gold of
    // sortie 6 expire; that loss is smaller, so the reach is the worst loss.
    let m = play(1207, Autoplayer::LateThenIdeal);
    let first = Plan::new(1207, 1);
    let late_at = first.arrival - 24;
    assert_eq!(gold_at(late_at), 63);
    assert_eq!(late_at - first.warning, 129);
    assert_eq!(m.counts().reached, 1);
    assert_eq!(m.counts().expired, 1);
    assert!(m.events().contains(&(2700, Event::Expired { sortie: 6, gold: 2 })));
    assert_eq!(m.counts().biggest_loss, 63);
    assert_eq!(m.worst_loss().unwrap().sortie, 1);
    assert_eq!(
        fix_line(&m),
        FixLine::ReachedAfterLateRecall {
            gold: 63,
            ticks_after_warning: 129,
            // G29 2.1: the press came 24 ticks before the arrival.
            to_arrival: 24
        }
    );
    // Mash: presses at every clock 6, 12, ..., 2694 (449 match presses). Its cycle of 138
    // ticks (60 + 30 + 48) is a multiple of 6, so each camp press is at camp timer 0: 20
    // recalls with 0 gold, no loss, and 429 wasted presses.
    let m = play(1207, Autoplayer::Mash);
    assert_eq!(m.worst_loss(), None);
    assert_eq!(m.score(), 0);
    assert_eq!(m.match_presses(), 449);
    assert_eq!(m.recalls().len(), 20);
    assert_eq!(m.counts().wasted, 429);
    assert_eq!(fix_line(&m), FixLine::WastedPresses { count: 429 });
    // A recall at camp timer 0 in every sortie: score 0, no loss, no wasted press.
    let m = play_with(1207, |m: &Match| match m.phase() {
        Phase::Ready => true,
        Phase::Camp => m.camp_timer() == 0,
        _ => false,
    });
    assert_eq!(m.score(), 0);
    assert_eq!(m.worst_loss(), None);
    assert_eq!(m.counts().wasted, 0);
    assert_eq!(m.recalls().len(), 20);
    assert_eq!(fix_line(&m), FixLine::StayToPile);
    assert_eq!(tenths(0), 0);
    assert_eq!(tenths(6), 1);
    assert_eq!(tenths(9), 2);
    assert_eq!(tenths(8), 1);
    assert_eq!(tenths(-6), -1);
}

#[test]
fn best_sortie_prefers_the_earlier_on_equal_gold() {
    // Recall at camp timer 180 in every sortie (always before the hunter), so every kept sortie
    // has the same gold; when that recall could no longer get home before the end, recall at
    // once with 0 gold so that nothing expires.
    let m = play_with(1207, |m: &Match| match m.phase() {
        Phase::Ready => true,
        Phase::Camp => {
            let camp_start = m.clock() - m.camp_timer();
            let late = camp_start + 180 + 78 > 2700;
            (late && m.camp_timer() == 0) || (!late && m.camp_timer() == 180)
        }
        _ => false,
    });
    assert_eq!(m.worst_loss(), None);
    assert!(m.counts().kept >= 2);
    assert_eq!(
        fix_line(&m),
        FixLine::BestSortie {
            sortie: 1,
            gold: gold_at(180)
        }
    );
}
