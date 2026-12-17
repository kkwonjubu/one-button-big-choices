//! The end of the match and the outcome of a recall still on the way (sections 6 and 7 of the
//! G2 spec): after the match is over no recall is Pending; only gold above 0 expires as a loss.

use gold_keeper::autoplay::ALL;
use gold_keeper::{gold_at, play, play_with, Event, Match, Outcome, Phase, MATCH_TICKS};

/// Recall at camp timer `first` in sortie 1, then at camp timer `rest` in every later sortie,
/// except in the sortie whose camp starts at `last_start`, where the recall comes at `last`.
fn scripted(seed: u64, first: u32, rest: u32, last_start: u32, last: u32) -> Match {
    play_with(seed, |m: &Match| match m.phase() {
        Phase::Ready => true,
        Phase::Camp => {
            let camp_start = m.clock() - m.camp_timer();
            let at = if m.sortie() == 1 {
                first
            } else if camp_start == last_start {
                last
            } else {
                rest
            };
            m.camp_timer() == at
        }
        _ => false,
    })
}

fn expired_events(m: &Match) -> usize {
    m.events()
        .iter()
        .filter(|(_, e)| matches!(e, Event::Expired { .. }))
        .count()
}

#[test]
fn ends_in_recall_with_zero_gold() {
    // A recall at camp timer 0 in every sortie: one sortie is 60 + 30 + 48 = 138 ticks, so the
    // camp of sortie 20 starts at 60 + 19 * 138 = 2682 and its recall is still on the way at
    // tick 2700.
    let m = scripted(1207, 0, 0, 0, 0);
    assert_eq!(m.end_phase(), Some(Phase::Recall));
    let last = *m.recalls().last().unwrap();
    assert_eq!(last.press_tick, 2682);
    assert_eq!(last.gold, 0);
    assert_eq!(last.outcome, Outcome::Expired);
    assert_eq!(expired_events(&m), 0);
    assert_eq!(m.counts().expired, 0);
    assert_eq!(m.worst_loss(), None);
}

#[test]
fn ends_in_homeward_with_zero_gold() {
    // Sortie 1 recalls at camp timer 100 (shifting later camps by 100 ticks), then camp timer
    // 0: the camp of sortie 18 starts at 198 + 100 + 16 * 138 = 2506, sortie 19 at 2644. Its
    // recall at 2644 leaves Recall at 2674 and is in Homeward at tick 2700.
    let m = scripted(1207, 100, 0, 0, 0);
    assert_eq!(m.end_phase(), Some(Phase::Homeward));
    let last = *m.recalls().last().unwrap();
    assert_eq!(last.press_tick, 2644);
    assert_eq!(last.gold, 0);
    assert_eq!(last.outcome, Outcome::Expired);
    assert_eq!(expired_events(&m), 0);
    assert_eq!(m.counts().expired, 0);
    assert_eq!(m.worst_loss(), None);
    // The first sortie kept gold_at(100); nothing was lost.
    assert_eq!(m.score(), gold_at(100));
}

#[test]
fn ends_in_recall_with_gold() {
    // As above, but the recall in the camp that starts at 2644 comes at camp timer 50 (clock
    // 2694), so 4 gold is still in Recall at tick 2700.
    let m = scripted(1207, 100, 0, 2644, 50);
    assert_eq!(m.end_phase(), Some(Phase::Recall));
    let last = *m.recalls().last().unwrap();
    assert_eq!(last.press_tick, 2694);
    assert_eq!(last.gold, gold_at(50));
    assert_eq!(last.gold, 4);
    assert_eq!(last.outcome, Outcome::Expired);
    assert_eq!(expired_events(&m), 1);
    assert!(m.events().contains(&(
        MATCH_TICKS,
        Event::Expired {
            sortie: last.sortie,
            gold: 4
        }
    )));
    assert_eq!(m.counts().expired, 1);
    let w = m.worst_loss().unwrap();
    assert_eq!((w.gold, w.sortie, w.tick), (4, last.sortie, MATCH_TICKS));
}

#[test]
fn no_recall_is_pending_after_the_match() {
    for seed in 1..=200u64 {
        for p in ALL {
            let m = play(seed, p);
            assert_eq!(m.phase(), Phase::Over);
            for r in m.recalls() {
                assert_ne!(
                    r.outcome,
                    Outcome::Pending,
                    "{} seed {seed} sortie {}",
                    p.name(),
                    r.sortie
                );
            }
        }
    }
}
