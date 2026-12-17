//! G5 acceptance check 6 (docs/spec/G5_gold_keeper_words_screens.md): the pure sound rules of
//! section 7, the footstep cadence over one approach, and no sound from the preview.

use std::path::PathBuf;

use gold_keeper::screens::Game;
use gold_keeper::sheet::Rig;
use gold_keeper::sound::{sounds, Cue, SoundId, LOST_CLICK_TICKS};
use gold_keeper::view::Stage;
use gold_keeper::{Autoplayer, Match, Phase, DEFAULT_SEED};

fn stage() -> Stage {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../materials/gold-keeper/art");
    Stage::new(Rig::load(&dir).unwrap())
}

/// Every (tick, before, after, cues) of one match with a player.
fn cues_of(seed: u64, player: Autoplayer, st: &Stage) -> Vec<(Match, Match, Vec<Cue>)> {
    let mut m = Match::new(seed);
    let mut out = Vec::new();
    while !m.is_over() {
        let before = m.clone();
        m.step(player.presses(&before));
        let c = sounds(&before, &m, st);
        out.push((before, m.clone(), c));
    }
    out
}

fn has(c: &[Cue], s: SoundId, volume: f64) -> bool {
    c.iter().any(|q| q.sound == s && (q.volume - volume).abs() < 1e-12)
}

#[test]
fn check6_each_row_of_section_7() {
    let st = stage();
    let ideal = cues_of(DEFAULT_SEED, Autoplayer::Ideal, &st);
    let mut rows = [0usize; 4];
    for (b, a, c) in &ideal {
        let entered = |p: Phase| b.phase() != p && a.phase() == p;
        assert_eq!(entered(Phase::Recall), has(c, SoundId::Whoosh, 0.8), "whoosh at {}", a.clock());
        assert_eq!(entered(Phase::Homeward), has(c, SoundId::Wind, 0.7), "wind at {}", a.clock());
        let back_out = b.phase() == Phase::Homeward && a.phase() == Phase::Outbound;
        assert_eq!(back_out, has(c, SoundId::Click, 0.4), "click 0.4 at {}", a.clock());
        rows[0] += usize::from(entered(Phase::Recall));
        rows[1] += usize::from(entered(Phase::Homeward));
        rows[3] += usize::from(back_out);
    }
    let never = cues_of(DEFAULT_SEED, Autoplayer::Never, &st);
    let mut latch_at = Vec::new();
    let mut click_at = Vec::new();
    for (i, (b, a, c)) in never.iter().enumerate() {
        let entered_lost = b.phase() != Phase::Lost && a.phase() == Phase::Lost;
        assert_eq!(entered_lost, has(c, SoundId::Latch, 0.6), "latch at {}", a.clock());
        if entered_lost {
            latch_at.push(i);
        }
        if has(c, SoundId::Click, 0.6) {
            click_at.push(i);
        }
        assert!(!has(c, SoundId::Whoosh, 0.8) && !has(c, SoundId::Wind, 0.7));
    }
    rows[2] = latch_at.len();
    assert!(!latch_at.is_empty());
    assert_eq!(click_at.len(), latch_at.len(), "one click per Lost");
    for (l, c) in latch_at.iter().zip(&click_at) {
        assert_eq!(c - l, LOST_CLICK_TICKS as usize, "the click comes 21 ticks after the latch");
    }
    assert!(rows.iter().all(|&r| r > 0), "every row happens: {rows:?}");
    println!(
        "check6: whoosh {} / wind {} / latch+click {} / click after Homeward {} times, each on its tick",
        rows[0], rows[1], rows[2], rows[3]
    );
}

#[test]
fn check6_footsteps_over_one_approach() {
    let st = stage();
    let never = cues_of(DEFAULT_SEED, Autoplayer::Never, &st);
    // The first approach: from the first warning to the first Lost.
    let first_lost = never
        .iter()
        .position(|(b, a, _)| b.phase() != Phase::Lost && a.phase() == Phase::Lost)
        .unwrap();
    let mut steps: Vec<(usize, u8, f64)> = Vec::new();
    for (i, (_, a, c)) in never[..=first_lost].iter().enumerate() {
        for q in c {
            if let SoundId::Step(n) = q.sound {
                let p = a.hunter_progress().unwrap_or(0.0);
                assert!((q.volume - (0.45 + 0.55 * p)).abs() < 1e-12);
                steps.push((i, n, q.volume));
            }
        }
    }
    assert!(steps.len() >= 2, "steps over one approach: {steps:?}");
    for w in steps.windows(2) {
        assert_eq!(w[1].0 - w[0].0, 32, "one step every 32 run frames: {steps:?}");
        assert_eq!(w[1].1, (w[0].1 + 1) % 5, "the files take turns");
        assert!(w[1].2 >= w[0].2, "louder as the hunter comes");
    }
    println!(
        "check6: first approach of seed {DEFAULT_SEED}: {} footsteps, files {:?}, volume {:.3} .. {:.3}",
        steps.len(),
        steps.iter().map(|s| s.1).collect::<Vec<_>>(),
        steps[0].2,
        steps.last().unwrap().2
    );
}

#[test]
fn check6_no_sound_from_the_preview() {
    let st = stage();
    let mut g = Game::new(DEFAULT_SEED);
    for _ in 0..2000 {
        assert!(g.tick(false, &st).is_empty());
    }
    assert!(g.preview().unwrap().loops() >= 1);
    println!("check6: 2000 ticks of the preview start screen, no sound");
}

#[test]
fn sound_ids_are_nine_and_distinct() {
    let idx: std::collections::BTreeSet<usize> = SoundId::ALL.iter().map(|s| s.index()).collect();
    assert_eq!(idx, (0..9).collect());
}
