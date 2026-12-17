//! Acceptance check 6a of the G4 spec: real time to ticks, without a window.

use gold_keeper::pacing::Pacer;

fn ticks_for(frame: f64, seconds: f64) -> (usize, f64) {
    let mut p = Pacer::new();
    let frames = (seconds / frame).round() as usize;
    let mut ticks = 0;
    for _ in 0..frames {
        ticks += p.frame(frame, false).len();
    }
    (ticks, frame)
}

#[test]
fn check6a_steady_frames_give_2700_ticks_in_45_seconds() {
    for frame in [1.0 / 60.0, 1.0 / 30.0, 1.0 / 144.0] {
        let (ticks, f) = ticks_for(frame, 45.0);
        // Within one frame of 45 s: at most one frame's worth of ticks away from 2700.
        let one_frame_ticks = (f * 60.0).ceil() as usize;
        assert!(
            ticks.abs_diff(2700) <= one_frame_ticks,
            "frame {f}: {ticks} ticks"
        );
        println!("check6a: frame 1/{:.0} s -> {ticks} ticks in 45 s", 1.0 / f);
    }
}

#[test]
fn check6a_a_two_second_frame_gives_six_ticks_and_saves_nothing() {
    let mut p = Pacer::new();
    assert_eq!(p.frame(2.0, false).len(), 6);
    assert!(p.gathered() < 1e-6, "left over {}", p.gathered());
    // Nothing saved up: a short frame after it gives no extra tick.
    assert_eq!(p.frame(0.001, false).len(), 0);
}

#[test]
fn check6a_a_press_in_a_frame_without_a_tick_reaches_the_next_tick() {
    let mut p = Pacer::new();
    // 1/144 s: no tick yet, but the press is kept.
    let t = p.frame(1.0 / 144.0, true);
    assert!(t.is_empty());
    assert!(p.press_waiting());
    let t = p.frame(1.0 / 144.0, false);
    assert!(t.is_empty());
    let t = p.frame(1.0 / 144.0, false);
    assert_eq!(t, vec![true]);
    assert!(!p.press_waiting());
    // The press is taken once only.
    let t = p.frame(1.0 / 60.0, false);
    assert_eq!(t, vec![false]);
}

#[test]
fn check6a_two_presses_before_one_tick_are_one_press() {
    let mut p = Pacer::new();
    assert!(p.frame(1.0 / 200.0, true).is_empty());
    assert!(p.frame(1.0 / 200.0, true).is_empty());
    let t = p.frame(1.0 / 60.0, false);
    assert_eq!(t.iter().filter(|x| **x).count(), 1);
    assert_eq!(t[0], true);
}

#[test]
fn a_tick_takes_at_most_one_press_even_with_many_ticks_in_a_frame() {
    let mut p = Pacer::new();
    let t = p.frame(0.1, true);
    assert_eq!(t, vec![true, false, false, false, false, false]);
}
