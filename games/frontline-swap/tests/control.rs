//! Checks 1 to 7 of docs/spec/G8_frontline_swap_match_input.md (section 6): the match control
//! of sections 2 to 4, without a window.

use frontline_swap::control::{
    preview_set_up, units_of, Buttons, Control, Places, Press, Preview, RawInput, FRONT_X, BACK_X, PREVIEW_END,
    PREVIEW_HIT, PREVIEW_PRESS, PREVIEW_START, UNITS_PER_STEP,
};
use frontline_swap::{
    hits_for_seed, play, Autoplayer, Counts, Event, Fall, Hit, HitSize, Match, Phase, Unit, DEFAULT_SEED, MATCH_STEPS,
};

const STEP: f64 = 1.0 / 60.0;

/// What two matches must share: distance, falls, counts and HP.
fn result(m: &Match) -> (u64, Vec<Fall>, Counts, [i32; 2], [u32; 2]) {
    (
        m.distance(),
        m.falls().to_vec(),
        m.counts(),
        [m.hp(Unit::Big), m.hp(Unit::Small)],
        [m.down_time(Unit::Big), m.down_time(Unit::Small)],
    )
}

/// A control around a match of the default seed, without the preview.
fn plain(seed: u64) -> Control {
    Control::with_match(Match::new(seed), false)
}

/// Frames of `dt` from the start press until Over: the frames, the steps and the seconds.
fn run(dt: f64) -> (u32, u32, f64) {
    let mut c = plain(DEFAULT_SEED);
    let mut frames = 1;
    let mut steps = c.frame(dt, &[Press::Space]).steps;
    while c.real().phase() != Phase::Over {
        steps += c.frame(dt, &[]).steps;
        frames += 1;
        assert!(frames < 100_000);
    }
    (frames, steps, f64::from(frames) * dt)
}

#[test]
fn check1_pacing_at_three_frame_lengths() {
    for dt in [1.0 / 60.0, 1.0 / 30.0, 1.0 / 144.0] {
        let (frames, steps, seconds) = run(dt);
        println!("check 1: frames of {dt:.6} s: {frames} frames, {steps} steps, the match ends at {seconds:.4} s");
        assert_eq!(steps, MATCH_STEPS);
        assert!((seconds - 45.0).abs() <= dt + 1e-9, "within one frame of 45 s: {seconds}");
    }
}

#[test]
fn check1_a_long_frame_gives_6_steps_and_saves_nothing() {
    let mut c = plain(DEFAULT_SEED);
    c.frame(0.0, &[Press::Space]);
    let long = c.frame(2.0, &[]);
    assert_eq!(long.steps, 6, "one frame of 2 s gives exactly 6 steps");
    assert_eq!(c.real().clock(), 6);
    let next = c.frame(STEP, &[]);
    assert!(next.steps <= 2, "the next frame of 1/60 s gives at most 2 steps");
    println!("check 1: a frame of 2 s gave {} steps, the next frame of 1/60 s {}", long.steps, next.steps);
    // Remainders wait for the next frame.
    let mut c = plain(DEFAULT_SEED);
    c.frame(0.0, &[Press::Space]);
    assert_eq!(c.frame(STEP * 0.5, &[]).steps, 0);
    assert_eq!(c.carry(), UNITS_PER_STEP / 2);
    assert_eq!(c.frame(STEP * 0.5, &[]).steps, 1);
    assert_eq!(c.carry(), 0);
}

#[test]
fn check1_no_time_outside_walking_and_the_end_drops_the_rest() {
    let mut c = plain(DEFAULT_SEED);
    for _ in 0..10 {
        assert_eq!(c.frame(0.05, &[]).steps, 0);
        assert_eq!((c.real().clock(), c.carry()), (0, 0), "no time is gathered in Ready");
    }
    c.frame(0.0, &[Press::Space]);
    while c.real().clock() < MATCH_STEPS - 2 {
        c.frame(STEP, &[]);
    }
    c.frame(STEP * 0.5, &[]);
    let last = c.frame(0.1, &[]);
    assert_eq!((last.steps, c.real().phase()), (2, Phase::Over), "the steps left in the frame are dropped");
    assert_eq!(c.carry(), 0);
    assert_eq!(c.frame(0.1, &[]).steps, 0);
    assert_eq!((c.real().clock(), c.carry()), (MATCH_STEPS, 0));
    assert_eq!(units_of(-1.0), 0);
    assert_eq!(units_of(f64::NAN), 0);
    assert_eq!(units_of(STEP), UNITS_PER_STEP);
}

#[test]
fn check2a_planner_presses_through_the_control_give_the_same_match() {
    let direct = play(DEFAULT_SEED, Autoplayer::Planner);
    let mut c = plain(DEFAULT_SEED);
    c.frame(STEP, &[Press::Pointer]);
    while c.real().phase() != Phase::Over {
        let presses: &[Press] = if Autoplayer::Planner.presses(c.real()) { &[Press::Pointer] } else { &[] };
        assert_eq!(c.frame(STEP, presses).steps, 1);
    }
    assert_eq!(result(c.real()), result(&direct));
    println!(
        "check 2a: Planner, seed {DEFAULT_SEED}: {} mm, {} falls, {:?} both ways",
        direct.distance(),
        direct.falls().len(),
        direct.counts()
    );
}

/// Presses on even clocks only: the start at 0, one every 240 steps, some in a crossing and
/// some while a unit is down. Returns the clocks, the presses in a crossing and the wasted ones.
fn even_press_list(seed: u64) -> (Vec<u32>, u32, u32) {
    let mut m = Match::new(seed);
    let mut list = vec![0];
    m.press();
    let (mut in_crossing, mut while_down) = (0, 0);
    while m.phase() != Phase::Over {
        let c = m.clock();
        let press = c > 0
            && c % 2 == 0
            && if m.crossing() > 0 && c % 6 == 0 && in_crossing < 4 {
                in_crossing += 1;
                true
            } else if !m.both_stand() && c % 20 == 0 && while_down < 4 {
                while_down += 1;
                true
            } else {
                c % 240 == 0
            };
        if press {
            list.push(c);
            m.press();
        }
        m.step();
    }
    (list, in_crossing, while_down)
}

/// The rules alone with presses at the given clocks (a clock may come more than once).
fn rules_alone(seed: u64, clocks: &[u32]) -> Match {
    let mut m = Match::new(seed);
    let mut i = 0;
    loop {
        while i < clocks.len() && clocks[i] == m.clock() {
            m.press();
            i += 1;
        }
        if m.phase() == Phase::Over {
            break;
        }
        m.step();
    }
    assert_eq!(i, clocks.len(), "every press was used");
    m
}

/// Through the control with frames of `n` steps, each frame with the presses at its clock.
fn through_control(seed: u64, clocks: &[u32], n: u32) -> Match {
    let mut c = plain(seed);
    while c.real().phase() != Phase::Over {
        let k = clocks.iter().filter(|&&x| x == c.real().clock()).count();
        let presses = vec![Press::Pointer; k];
        assert_eq!(c.frame(STEP * f64::from(n), &presses).steps, n);
    }
    c.real().clone()
}

#[test]
fn check2b_even_press_clocks_at_one_and_two_steps_a_frame() {
    let (list, in_crossing, while_down) = even_press_list(DEFAULT_SEED);
    assert!(list.len() >= 12 && in_crossing >= 2 && while_down >= 2);
    let alone = rules_alone(DEFAULT_SEED, &list);
    let one = through_control(DEFAULT_SEED, &list, 1);
    let two = through_control(DEFAULT_SEED, &list, 2);
    assert_eq!(result(&one), result(&alone));
    assert_eq!(result(&two), result(&alone));
    assert_eq!(alone.counts().swaps + alone.counts().wasted, list.len() as u32);
    println!(
        "check 2b: {} presses on even clocks ({in_crossing} in a crossing, {while_down} while a unit is down): {} mm, {} falls, {:?} at 1 and 2 steps a frame and in the rules alone",
        list.len(),
        alone.distance(),
        alone.falls().len(),
        alone.counts()
    );
}

#[test]
fn check2c_frames_of_1_144_s_each_press_enters_at_the_next_step() {
    let mut c = plain(DEFAULT_SEED);
    let mut entered = Vec::new();
    let mut frame = 0u32;
    while c.real().phase() != Phase::Over {
        let press = frame % 97 == 0;
        let before = c.real().counts();
        let clock = c.real().clock();
        let report = c.frame(1.0 / 144.0, if press { &[Press::Space] } else { &[] });
        if press {
            entered.push(clock);
            let after = c.real().counts();
            let used = (after.swaps + after.wasted) - (before.swaps + before.wasted);
            assert_eq!((used, report.to_rules), (1, 1), "frame {frame}: none lost or doubled");
        }
        frame += 1;
    }
    let alone = rules_alone(DEFAULT_SEED, &entered);
    assert_eq!(result(c.real()), result(&alone));
    let twice = entered.windows(2).filter(|w| w[0] == w[1]).count();
    println!(
        "check 2c: {frame} frames of 1/144 s, {} presses (entered at {} distinct clocks), {} mm, {:?}",
        entered.len(),
        entered.len() - twice,
        alone.distance(),
        alone.counts()
    );
    assert!(entered.len() >= 60);
}

#[test]
fn check3_two_presses_in_one_frame_in_walking() {
    let mut c = plain(DEFAULT_SEED);
    c.frame(0.0, &[Press::Space]);
    while !(c.real().both_stand() && c.real().crossing() == 0) {
        c.frame(STEP, &[]);
    }
    let (front, swaps) = (c.real().front(), c.real().counts().swaps);
    c.frame(0.0, &[Press::Space, Press::Pointer]);
    assert_eq!((c.real().front(), c.real().counts().swaps), (front, swaps + 2));
}

#[test]
fn check3_space_and_a_tap_in_ready_start_and_swap_back() {
    for dt in [0.0, STEP] {
        let mut c = Control::new(DEFAULT_SEED);
        let r = c.frame(dt, &[Press::Space, Press::Pointer]);
        let m = c.real();
        assert_eq!(m.phase(), Phase::Walking);
        assert_eq!((m.counts().swaps, m.front()), (2, Unit::Small));
        // Before the frame's steps the clock was 0 and the crossing 18.
        assert_eq!((m.clock(), m.crossing()), (r.steps, 18 - r.steps));
        assert!(c.preview().is_none());
    }
}

#[test]
fn check3_a_press_comes_before_the_steps_of_its_frame() {
    let hits = vec![Hit { clock: 40, size: HitSize::Big }];
    for press in [false, true] {
        let mut c = Control::with_match(Match::with_hits(0, hits.clone()), false);
        c.frame(0.0, &[Press::Space]);
        while c.real().clock() < 40 {
            c.frame(STEP, &[]);
        }
        assert!(c.real().crossing() == 0 && c.real().front() == Unit::Big);
        // The hit lands in the first step of this frame.
        c.frame(STEP * 2.0, if press { &[Press::Pointer] } else { &[] });
        let landed: Vec<(Unit, bool)> = c
            .real()
            .log()
            .iter()
            .filter_map(|(clock, e)| match e {
                Event::Landed { unit, crossing, .. } if *clock == 40 => Some((*unit, *crossing)),
                _ => None,
            })
            .collect();
        if press {
            assert_eq!(landed, vec![(Unit::Big, true), (Unit::Small, true)], "the swap came first");
        } else {
            assert_eq!(landed, vec![(Unit::Big, false)]);
        }
    }
}

/// A control whose match ended in the last frame (Idle presses, frames of 0.1 s).
fn ended() -> Control {
    let mut c = plain(DEFAULT_SEED);
    c.frame(0.0, &[Press::Space]);
    while c.real().phase() != Phase::Over {
        c.frame(0.1, &[]);
    }
    c
}

#[test]
fn check4_over_a_press_at_1_4_s_does_nothing_and_at_1_5_s_goes_to_ready() {
    let mut c = ended();
    let r = c.frame(1.4, &[Press::Pointer]);
    assert_eq!((c.real().phase(), r.ignored, r.replays), (Phase::Over, 1, 0), "a press at 1.4 s does nothing");
    let r = c.frame(0.1, &[Press::Pointer]);
    assert_eq!((r.replays, r.to_rules), (1, 0));
    let m = c.real();
    assert_eq!((m.phase(), m.seed(), m.clock(), m.front()), (Phase::Ready, DEFAULT_SEED, 0, Unit::Small));
    assert_eq!((m.hp(Unit::Big), m.hp(Unit::Small)), (1200, 800));
    assert_eq!(m.counts(), Counts::default(), "the press is in no count");
    assert_eq!(m.distance(), 0);
    assert_eq!(m.hits(), hits_for_seed(DEFAULT_SEED).as_slice());
    assert_eq!(c.places(), Places::at_rest(Unit::Small));
    assert!(c.preview().is_none());
    println!("check 4: Over: a press at 1.4 s ignored; at 1.5 s Ready with seed {DEFAULT_SEED}, full HP, SMALL in front, counts 0");
}

#[test]
fn check4_a_second_press_in_that_frame_starts_the_match() {
    let mut c = ended();
    let r = c.frame(1.5, &[Press::Space, Press::Pointer]);
    assert_eq!((r.replays, r.to_rules), (1, 1));
    let m = c.real();
    assert_eq!((m.phase(), m.counts().swaps, m.front()), (Phase::Walking, 1, Unit::Big));
}

#[test]
fn check4_the_1_5_s_count_from_the_frame_in_which_the_match_ended() {
    let mut c = plain(DEFAULT_SEED);
    c.frame(0.0, &[Press::Space]);
    while c.real().clock() < MATCH_STEPS - 1 {
        c.frame(STEP, &[]);
    }
    // The match ends after 1 step of this 0.1 s frame; the rest of the frame is not counted.
    c.frame(0.1, &[]);
    assert_eq!(c.real().phase(), Phase::Over);
    assert_eq!(c.frame(1.45, &[Press::Pointer]).ignored, 1);
    assert_eq!(c.frame(0.05, &[Press::Pointer]).replays, 1);
}

#[test]
fn check5_held_space_and_a_held_finger_give_one_press() {
    let mut b = Buttons::new();
    assert_eq!(b.frame(&[RawInput::SpaceDown { repeat: false }]), vec![Press::Space]);
    for _ in 0..30 {
        // The system repeats a held key; some systems send it without the repeat flag.
        assert!(b.frame(&[RawInput::SpaceDown { repeat: true }]).is_empty());
        assert!(b.frame(&[RawInput::SpaceDown { repeat: false }]).is_empty());
        assert!(b.frame(&[]).is_empty());
    }
    assert!(b.frame(&[RawInput::SpaceUp]).is_empty(), "letting go does nothing");
    assert_eq!(b.frame(&[RawInput::SpaceDown { repeat: false }]), vec![Press::Space]);
    // Down, up and down again in one frame: at most one press from Space.
    assert!(b.frame(&[RawInput::SpaceUp]).is_empty());
    let one = b.frame(&[RawInput::SpaceDown { repeat: false }, RawInput::SpaceUp, RawInput::SpaceDown { repeat: false }]);
    assert_eq!(one, vec![Press::Space]);

    // One touch: the engine sends a mouse press with it. One press, then nothing while held.
    let mut b = Buttons::new();
    assert_eq!(b.frame(&[RawInput::MouseDown, RawInput::TouchDown(7)]), vec![Press::Pointer]);
    for _ in 0..30 {
        assert!(b.frame(&[RawInput::TouchMove(7)]).is_empty());
        assert!(b.frame(&[]).is_empty());
    }
    assert!(b.frame(&[RawInput::MouseUp, RawInput::TouchUp(7)]).is_empty(), "letting go does nothing");
    // Mouse and touch together give at most one; Space and a tap are two.
    assert_eq!(b.frame(&[RawInput::MouseDown, RawInput::TouchDown(8), RawInput::TouchDown(9)]), vec![Press::Pointer]);
    assert_eq!(
        b.frame(&[RawInput::TouchDown(10), RawInput::SpaceDown { repeat: false }]),
        vec![Press::Space, Press::Pointer]
    );
}

#[test]
fn check5_a_held_space_through_the_control_is_one_swap() {
    let mut b = Buttons::new();
    let mut c = plain(DEFAULT_SEED);
    let first = b.frame(&[RawInput::SpaceDown { repeat: false }]);
    c.frame(STEP, &first);
    for _ in 0..120 {
        let p = b.frame(&[RawInput::SpaceDown { repeat: true }]);
        c.frame(STEP, &p);
    }
    assert_eq!((c.real().counts().swaps, c.real().counts().wasted), (1, 0));
}

#[test]
fn check6_the_preview_over_5_loops() {
    let mut p = Preview::new();
    assert_eq!(p.rules().hits_in_view(), &[PREVIEW_HIT], "the hit is in view from the first frame");
    for lp in 0..5 {
        let m = p.rules();
        assert_eq!((m.clock(), m.phase(), m.front(), m.crossing()), (PREVIEW_START, Phase::Walking, Unit::Small, 0));
        assert_eq!((m.hp(Unit::Big), m.hp(Unit::Small)), (1200, 800));
        assert_eq!(p.places(), Places::at_rest(Unit::Small));
        let mut steps = 0;
        let mut landed = Vec::new();
        while p.loops() == lp {
            let clock = p.rules().clock();
            p.step();
            steps += 1;
            if p.loops() > lp {
                break;
            }
            let m = p.rules();
            assert!(m.falls().is_empty() && m.both_stand(), "no unit falls");
            if clock == PREVIEW_PRESS {
                assert_eq!((m.front(), m.counts().swaps), (Unit::Big, 1), "pressed before the step at clock 71");
            }
            if clock == PREVIEW_HIT.clock {
                landed = m.events().to_vec();
                assert_eq!(m.hp(Unit::Big), 820);
            }
            if clock + 1 == PREVIEW_HIT.clock {
                assert_eq!(m.crossing(), 0, "the crossing ends in time");
            }
        }
        assert_eq!(steps, PREVIEW_END - PREVIEW_START, "one loop is 111 steps");
        assert_eq!(
            landed,
            vec![
                Event::Landed { unit: Unit::Big, damage: 380, crossing: false },
                Event::Blocked { unit: Unit::Big, damage: 380 }
            ],
            "BIG takes the hit in front with no crossing and stands"
        );
    }
    println!("check 6: 5 loops of 111 steps: BIG takes the big hit in front at clock 96 with no crossing, 1200 -> 820, no fall");
}

#[test]
fn check6_the_preview_never_touches_the_real_match_and_ends_for_good() {
    let mut c = Control::new(DEFAULT_SEED);
    let before = format!("{:?} {:?} {}", c.real(), c.places(), c.carry());
    for _ in 0..(5 * 111) {
        c.frame(STEP, &[]);
    }
    assert_eq!(c.preview().map(|p| (p.loops(), p.steps())), Some((5, 555)));
    assert_eq!(format!("{:?} {:?} {}", c.real(), c.places(), c.carry()), before, "the real match is byte-same");
    // Frames of another length give the same preview.
    let mut d = Control::new(DEFAULT_SEED);
    for _ in 0..(5 * 111 * 144 / 60) {
        d.frame(1.0 / 144.0, &[]);
    }
    assert_eq!(d.preview().map(|p| p.steps()), Some(555));
    // The start press ends it; no preview after later matches either.
    c.frame(STEP, &[Press::Pointer]);
    assert!(c.preview().is_none() && c.started());
    while c.real().phase() != Phase::Over {
        c.frame(0.1, &[]);
    }
    c.frame(1.5, &[Press::Pointer]);
    assert_eq!(c.real().phase(), Phase::Ready);
    for _ in 0..300 {
        c.frame(STEP, &[]);
        assert!(c.preview().is_none());
    }
}

#[test]
fn check7_the_normal_start_never_gives_the_preview_set_up() {
    let set_up = Match::by_hand(preview_set_up());
    for seed in 0..=2000u64 {
        let mut m = Match::new(seed);
        assert_eq!((m.phase(), m.clock()), (Phase::Ready, 0));
        m.press();
        assert_eq!((m.clock(), m.front(), m.crossing()), (0, Unit::Big, 18));
        assert_ne!(m.hits(), set_up.hits());
    }
    assert_eq!((set_up.clock(), set_up.front(), set_up.crossing(), set_up.phase()), (30, Unit::Small, 0, Phase::Walking));
}

#[test]
fn section5_the_drawn_places_move_once_per_step() {
    let mut c = plain(DEFAULT_SEED);
    assert_eq!((c.places().x(Unit::Small), c.places().x(Unit::Big)), (FRONT_X, BACK_X));
    c.frame(STEP, &[Press::Space]);
    // One crossing step: 25% of what is left.
    assert!((c.places().x(Unit::Big) - (300.0 + 120.0 * 0.25)).abs() < 1e-9);
    assert!((c.places().x(Unit::Small) - (420.0 - 120.0 * 0.25)).abs() < 1e-9);
    // The same places at any frame length.
    let walk = |dt: f64| {
        let mut c = plain(DEFAULT_SEED);
        c.frame(0.0, &[Press::Space]);
        while c.real().clock() < 60 {
            c.frame(dt, &[]);
        }
        c.places()
    };
    assert_eq!(walk(STEP), walk(STEP / 2.0));
    assert_eq!(walk(STEP), walk(STEP * 2.0));
}
