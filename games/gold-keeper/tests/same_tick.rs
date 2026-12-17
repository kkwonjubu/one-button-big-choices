//! Acceptance check 13 of the G2 spec: the order inside one step (section 2.1), each case as
//! its own test.

use gold_keeper::{play_with, Event, Match, Phase, Plan, MATCH_TICKS, RECALL_TICKS};

#[test]
fn check13a_start_press_leaves_the_clock_at_zero() {
    let mut m = Match::new(1207);
    for _ in 0..5 {
        m.step(false);
    }
    assert_eq!(m.phase(), Phase::Ready);
    assert_eq!(m.waited(), 5);
    assert_eq!(m.clock(), 0);
    m.step(true);
    assert_eq!(m.phase(), Phase::Outbound);
    assert_eq!(m.clock(), 0);
    assert_eq!(m.counts().wasted, 0);
    assert_eq!(m.counts().sorties, 1);
    m.step(false);
    assert_eq!(m.clock(), 1);
}

/// Play sortie 1 of `seed` with a recall at camp timer `at`, then never press again.
fn recall_at(seed: u64, at: u32) -> Match {
    play_with(seed, |m: &Match| match m.phase() {
        Phase::Ready => true,
        Phase::Camp => m.sortie() == 1 && m.camp_timer() == at,
        _ => false,
    })
}

#[test]
fn check13b_hunter_on_the_tick_recall_would_end_reaches_the_scout() {
    let seed = 1207;
    let plan = Plan::new(seed, 1);
    let m = recall_at(seed, plan.arrival - RECALL_TICKS);
    let r = m.recalls()[0];
    assert_eq!(r.sortie, 1);
    assert_eq!(r.to_arrival, RECALL_TICKS);
    assert!(m.events().contains(&(
        r.press_tick + RECALL_TICKS,
        Event::Reached {
            sortie: 1,
            gold: r.gold
        }
    )));
    assert!(!m
        .events()
        .iter()
        .any(|(_, e)| matches!(e, Event::Kept { sortie: 1, .. })));
    // One tick earlier and the scout gets away.
    let m = recall_at(seed, plan.arrival - RECALL_TICKS - 1);
    assert!(m
        .events()
        .iter()
        .any(|(_, e)| matches!(e, Event::Kept { sortie: 1, .. })));
}

#[test]
fn check13c_gold_reaching_the_base_on_tick_2700_is_kept() {
    // Find a seed where the scout is in the camp at clock 2622 with the hunter more than 30
    // ticks away; before that the player plays like Ideal.
    for seed in 1..=1000u64 {
        let mut pressed = None;
        let m = play_with(seed, |m: &Match| {
            if m.phase() == Phase::Ready {
                return true;
            }
            if m.clock() < 2622 {
                return gold_keeper::Autoplayer::Ideal.presses(m);
            }
            if m.clock() == 2622 && m.phase() == Phase::Camp {
                let plan = m.current_plan().unwrap();
                if plan.arrival - m.camp_timer() > RECALL_TICKS {
                    pressed = Some((m.sortie(), m.score()));
                    return true;
                }
            }
            false
        });
        if let Some((sortie, before)) = pressed {
            let r = *m.recalls().last().unwrap();
            assert_eq!(r.press_tick, 2622);
            assert!(m.events().contains(&(
                MATCH_TICKS,
                Event::Kept {
                    sortie,
                    gold: r.gold
                }
            )));
            assert_eq!(m.score(), before + r.gold);
            assert_eq!(m.counts().expired, 0);
            assert!(!m
                .events()
                .iter()
                .any(|(_, e)| matches!(e, Event::Expired { .. })));
            println!("check13c: seed {seed}");
            return;
        }
    }
    panic!("no seed in 1..=1000 has the scout in the camp at clock 2622");
}

#[test]
fn check13d_hunter_on_tick_2700_is_a_loss_not_an_expiry() {
    // Shift the timing with the recall of sortie 1, then never press: find a seed and a
    // recall tick where a later hunter arrives exactly on tick 2700.
    for seed in 1..=1000u64 {
        let first = Plan::new(seed, 1);
        for at in 0..=(first.arrival - RECALL_TICKS - 1) {
            let m = recall_at(seed, at);
            let last_reach = m
                .events()
                .iter()
                .filter(|(_, e)| matches!(e, Event::Reached { .. }))
                .last()
                .copied();
            if let Some((MATCH_TICKS, Event::Reached { sortie, gold })) = last_reach {
                assert!(sortie > 1);
                assert!(gold > 0);
                assert_eq!(m.counts().expired, 0);
                assert!(!m
                    .events()
                    .iter()
                    .any(|(_, e)| matches!(e, Event::Expired { .. })));
                assert_eq!(m.end_phase(), Some(Phase::Lost));
                assert_eq!(m.events().last(), Some(&(MATCH_TICKS, Event::MatchOver)));
                println!("check13d: seed {seed}, first recall at camp timer {at}");
                return;
            }
        }
    }
    panic!("no seed in 1..=1000 has a hunter arriving on tick 2700");
}
