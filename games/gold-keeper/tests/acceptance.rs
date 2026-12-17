//! Acceptance checks 1 to 11 of the G2 spec (docs/spec/G2_gold_keeper_rules.md, section 10).
//! Check 12 is the file list, checked with git; check 13 is in `same_tick.rs`.

use gold_keeper::autoplay::{ALL, IDEAL_MARGIN};
use gold_keeper::{
    play, play_with, Autoplayer, Event, Match, Outcome, Phase, Plan, DEFAULT_SEED,
    HOMEWARD_TICKS, MATCH_TICKS, OUTBOUND_TICKS, RECALL_TICKS,
};

fn plans(seed: u64) -> Vec<Plan> {
    (1..=12).map(|s| Plan::new(seed, s)).collect()
}

fn score(seed: u64, p: Autoplayer) -> u32 {
    play(seed, p).score()
}

#[test]
fn check01_same_seed_same_plans_and_results() {
    let seeds = [1207u64, 1, 42, 99999];
    for &seed in &seeds {
        assert_eq!(plans(seed), plans(seed), "plans of seed {seed}");
        for p in ALL {
            let a = play(seed, p);
            let b = play(seed, p);
            assert_eq!(a.score(), b.score(), "score of {} on seed {seed}", p.name());
            assert_eq!(a.events(), b.events(), "events of {} on seed {seed}", p.name());
        }
    }
    // The plans do not depend on the player: every plan a match fixes is the plan of the seed.
    for &seed in &seeds {
        for p in ALL {
            let mut seen = Vec::new();
            play_with(seed, |m: &Match| {
                if let Some(plan) = m.current_plan() {
                    if seen.last() != Some(plan) {
                        seen.push(*plan);
                    }
                }
                p.presses(m)
            });
            for plan in &seen {
                assert_eq!(*plan, Plan::new(seed, plan.sortie));
            }
        }
    }
    // Two different seeds give different plans.
    for (i, &a) in seeds.iter().enumerate() {
        for &b in &seeds[i + 1..] {
            assert_ne!(plans(a), plans(b), "seeds {a} and {b}");
        }
    }
}

#[test]
fn check02_every_match_ends_over_at_2700() {
    for seed in 1..=200u64 {
        for p in ALL {
            let m = play(seed, p);
            assert_eq!(m.phase(), Phase::Over, "{} seed {seed}", p.name());
            assert_eq!(m.clock(), MATCH_TICKS, "{} seed {seed}", p.name());
            assert_eq!(m.events().last(), Some(&(MATCH_TICKS, Event::MatchOver)));
        }
    }
}

#[test]
fn check03_never_keeps_nothing() {
    for seed in 1..=200u64 {
        let m = play(seed, Autoplayer::Never);
        assert_eq!(m.score(), 0, "seed {seed}");
        assert_eq!(m.counts().kept, 0, "seed {seed}");
    }
}

#[test]
fn check04_first_sortie_settles_within_ten_seconds() {
    for seed in 1..=200u64 {
        let p = Plan::new(seed, 1);
        assert!((180..=240).contains(&p.warning), "seed {seed}: warning {}", p.warning);
        assert!(OUTBOUND_TICKS + p.arrival <= 600, "seed {seed}: arrival {}", p.arrival);
    }
    // The bound itself: 60 + latest warning + longest approach.
    assert!(OUTBOUND_TICKS + 240 + 156 <= 600);
}

#[test]
fn check05_mash_below_a_fifth_of_react_and_ideal() {
    let (mut mash, mut react, mut ideal) = (0u64, 0u64, 0u64);
    for seed in 1..=200u64 {
        let m = score(seed, Autoplayer::Mash);
        let r = score(seed, Autoplayer::React);
        let i = score(seed, Autoplayer::Ideal);
        assert!(m * 5 < r, "seed {seed}: Mash {m}, React {r}");
        assert!(m * 5 < i, "seed {seed}: Mash {m}, Ideal {i}");
        mash += u64::from(m);
        react += u64::from(r);
        ideal += u64::from(i);
    }
    println!("check05 totals seeds 1..=200: Mash {mash}, React {react}, Ideal {ideal}");
}

#[test]
fn check06_react_beats_early() {
    let react: u64 = (1..=200u64)
        .map(|s| u64::from(score(s, Autoplayer::React)))
        .sum();
    let early: u64 = (1..=200u64)
        .map(|s| u64::from(score(s, Autoplayer::Early)))
        .sum();
    println!("check06 totals seeds 1..=200: React {react}, Early {early}");
    assert!(react > early);
}

#[test]
fn check07_late_then_ideal() {
    let (mut kept, mut reached) = (0u64, 0u64);
    for seed in 1..=200u64 {
        let m = play(seed, Autoplayer::LateThenIdeal);
        let c = m.counts();
        assert_eq!(c.reached, 1, "seed {seed}");
        assert!(c.kept >= 2, "seed {seed}: kept {}", c.kept);
        let first_kept = m
            .events()
            .iter()
            .find(|(_, e)| matches!(e, Event::Kept { .. }))
            .map(|(t, _)| *t)
            .expect("a kept sortie");
        assert!(first_kept < MATCH_TICKS, "seed {seed}");
        // The one reach is the first sortie, in Recall.
        assert!(m
            .events()
            .iter()
            .any(|(_, e)| matches!(e, Event::Reached { sortie: 1, .. })));
        kept += u64::from(c.kept);
        reached += u64::from(c.reached);
    }
    println!("check07 totals seeds 1..=200: LateThenIdeal kept {kept}, reached {reached}");
}

#[test]
fn check08_mash_react_ideal_per_seed() {
    let mut react_below_ideal = 0u32;
    for seed in 1..=1000u64 {
        let m = score(seed, Autoplayer::Mash);
        let r = score(seed, Autoplayer::React);
        let i = score(seed, Autoplayer::Ideal);
        assert!(m < r, "seed {seed}: Mash {m}, React {r}");
        if r < i {
            react_below_ideal += 1;
        }
    }
    println!("check08 seeds 1..=1000: Mash < React on 1000, React < Ideal on {react_below_ideal}");
    assert!(react_below_ideal >= 900, "React < Ideal on {react_below_ideal}");
}

/// Find a seed in 1..=1000 and a recall press at a clock in `lo..=hi` whose hunter arrives
/// more than 30 ticks after the press. Before the window the player plays like Ideal.
/// Returns the ended match, the press tick and the score just before the press.
fn find_late_recall(lo: u32, hi: u32) -> Option<(u64, Match, u32, u32)> {
    for seed in 1..=1000u64 {
        let mut hit: Option<(u32, u32)> = None;
        let m = play_with(seed, |m: &Match| {
            if m.phase() == Phase::Camp && (lo..=hi).contains(&m.clock()) {
                if hit.is_none() {
                    let plan = m.current_plan().expect("plan in camp");
                    if plan.arrival - m.camp_timer() > RECALL_TICKS {
                        hit = Some((m.clock(), m.score()));
                        return true;
                    }
                }
                return false;
            }
            if m.clock() >= lo && m.phase() != Phase::Ready {
                return false;
            }
            Autoplayer::Ideal.presses(m)
        });
        if let Some((tick, before)) = hit {
            return Some((seed, m, tick, before));
        }
    }
    None
}

fn assert_expired_not_kept(m: &Match, press_tick: u32, score_before: u32) {
    let recall = m
        .recalls()
        .iter()
        .find(|r| r.press_tick == press_tick)
        .expect("the recall");
    let sortie = recall.sortie;
    assert!(!m
        .events()
        .iter()
        .any(|(_, e)| matches!(e, Event::Kept { sortie: s, .. } if *s == sortie)));
    let expired: Vec<_> = m
        .events()
        .iter()
        .filter(|(_, e)| matches!(e, Event::Expired { .. }))
        .collect();
    assert_eq!(expired.len(), 1);
    assert_eq!(
        expired[0],
        &(
            MATCH_TICKS,
            Event::Expired {
                sortie,
                gold: recall.gold
            }
        )
    );
    assert_eq!(m.score(), score_before);
    assert_eq!(m.counts().expired, 1);
}

#[test]
fn check09a_match_ends_during_recall() {
    let (seed, m, tick, before) =
        find_late_recall(2671, 2699).expect("a seed in 1..=1000 with a recall at 2671..=2699");
    println!("check09a: seed {seed}, press at clock {tick}");
    assert_eq!(m.end_phase(), Some(Phase::Recall));
    assert_expired_not_kept(&m, tick, before);
}

#[test]
fn check09b_match_ends_during_homeward() {
    let (seed, m, tick, before) =
        find_late_recall(2623, 2670).expect("a seed in 1..=1000 with a recall at 2623..=2670");
    println!("check09b: seed {seed}, press at clock {tick}");
    assert_eq!(m.end_phase(), Some(Phase::Homeward));
    assert_expired_not_kept(&m, tick, before);
}

#[test]
fn check10_kept_exactly_78_ticks_after_the_press() {
    assert_eq!(RECALL_TICKS + HOMEWARD_TICKS, 78);
    for seed in 1..=200u64 {
        for p in [Autoplayer::Ideal, Autoplayer::React, Autoplayer::Early] {
            let m = play(seed, p);
            for r in m.recalls() {
                let kept = m.events().iter().find(
                    |(_, e)| matches!(e, Event::Kept { sortie, .. } if *sortie == r.sortie),
                );
                // Ideal, React and Early are never reached: a recall is kept 78 ticks after
                // its press, or, if that is after the end, expires.
                let want = if r.press_tick + 78 <= MATCH_TICKS {
                    (Some(r.press_tick + 78), Outcome::Kept)
                } else {
                    (None, Outcome::Expired)
                };
                assert_eq!(
                    (kept.map(|(t, _)| *t), r.outcome),
                    want,
                    "{} seed {seed} sortie {}",
                    p.name(),
                    r.sortie
                );
            }
        }
    }
    // A press at clock 2622 is still kept, on tick 2700.
    let (seed, m, tick, before) =
        find_late_recall(2622, 2622).expect("a seed in 1..=1000 with a recall at 2622");
    println!("check10: seed {seed}, press at clock {tick}");
    let recall = *m.recalls().iter().find(|r| r.press_tick == 2622).unwrap();
    assert!(m.events().contains(&(
        MATCH_TICKS,
        Event::Kept {
            sortie: recall.sortie,
            gold: recall.gold
        }
    )));
    assert_eq!(m.score(), before + recall.gold);
    assert_eq!(m.counts().expired, 0);
}

fn ordered(seed: u64) -> bool {
    let m = score(seed, Autoplayer::Mash);
    let r = score(seed, Autoplayer::React);
    let i = score(seed, Autoplayer::Ideal);
    m < r && r < i
}

#[test]
fn check11_default_seed() {
    let chosen = if ordered(1207) {
        Some(1207u64)
    } else {
        (1208..=2207u64).find(|&s| ordered(s))
    };
    let chosen = chosen.expect("a seed where Mash < React < Ideal holds");
    println!(
        "check11: default seed {chosen}: Mash {}, React {}, Ideal {}",
        score(chosen, Autoplayer::Mash),
        score(chosen, Autoplayer::React),
        score(chosen, Autoplayer::Ideal)
    );
    assert_eq!(DEFAULT_SEED, chosen);
}

#[test]
fn ideal_is_never_reached() {
    for seed in 1..=200u64 {
        let m = play(seed, Autoplayer::Ideal);
        assert_eq!(m.counts().reached, 0, "seed {seed}");
    }
    assert_eq!(IDEAL_MARGIN, 36);
}
