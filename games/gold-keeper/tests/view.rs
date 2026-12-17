//! Acceptance checks 1 to 4 and 6 of the G4 spec (docs/spec/G4_gold_keeper_view.md), and the
//! panel layout of check 5. Check 5's pictures come from the program `gold_keeper_pics`;
//! check 6a is in `pacing.rs`.

use std::path::PathBuf;

use gold_keeper::autoplay::ALL;
use gold_keeper::render::flip_rows;
use gold_keeper::sheet::{opaque_bounds, ClipId, Rig, P2};
use gold_keeper::view::{
    cell_dest, layout, to_screen, view_state, Stage, CAMP_S, HUNTER_STOP_DIST, SCREEN_H,
    SCREEN_W, VIEW_ORIGIN,
};
use gold_keeper::{fix_line, play, play_with, Autoplayer, Match, Phase, Plan, DEFAULT_SEED};

fn stage() -> Stage {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../materials/gold-keeper/art");
    Stage::new(Rig::load(&dir).unwrap())
}

/// Step a match with a player until `stop` says so (checked before every step).
fn run_until(seed: u64, player: Autoplayer, stop: impl Fn(&Match) -> bool) -> Match {
    let mut m = Match::new(seed);
    while !stop(&m) && !m.is_over() {
        let p = player.presses(&m);
        m.step(p);
    }
    m
}

// ---- Check 1: a pure function per tick, each phase row of sections 3 and 4 ----

#[test]
fn check1_same_state_same_result_and_state_untouched() {
    let st = stage();
    for p in [Autoplayer::Ideal, Autoplayer::LateThenIdeal, Autoplayer::Never] {
        let mut m = Match::new(DEFAULT_SEED);
        while !m.is_over() {
            let before = format!("{m:?}");
            let a = view_state(&m, &st);
            let b = view_state(&m, &st);
            assert_eq!(a, b);
            assert_eq!(format!("{m:?}"), before, "the view must not change the match");
            let press = p.presses(&m);
            m.step(press);
        }
    }
}

#[test]
fn check1_scout_ready_and_over_idle_at_the_camp_spot() {
    let st = stage();
    let mut m = Match::new(DEFAULT_SEED);
    for _ in 0..100 {
        m.step(false);
    }
    let v = view_state(&m, &st);
    let s = v.scout.unwrap();
    // Ready: frame = clock % N; the clock stays at 0 until the start press.
    assert_eq!(m.clock(), 0);
    assert_eq!((s.clip, s.frame, s.at, s.flip), (ClipId::ScoutIdle, 0, st.camp_spot, true));
    let m = play(DEFAULT_SEED, Autoplayer::Ideal);
    let s = view_state(&m, &st).scout.unwrap();
    assert_eq!((s.clip, s.frame, s.at), (ClipId::ScoutIdle, 2700 % 96, st.camp_spot));
    assert!(view_state(&m, &st).time_text.is_none(), "no time on the result screen");
}

#[test]
fn check1_scout_outbound_run_then_stop() {
    let st = stage();
    let mut m = Match::new(DEFAULT_SEED);
    m.step(true);
    let mut seen = Vec::new();
    for t in 0..60u32 {
        assert_eq!(m.phase(), Phase::Outbound);
        assert_eq!(m.phase_timer(), t);
        let v = view_state(&m, &st);
        let s = v.scout.unwrap();
        if t < 48 {
            assert_eq!((s.clip, s.frame), (ClipId::ScoutRun, (3 * t as usize) % 48));
        } else {
            assert_eq!((s.clip, s.frame), (ClipId::ScoutStop, (t - 48) as usize));
        }
        assert!(s.flip, "the scout faces right");
        // The view starts shifted right by 127 world px and eases back to 0.
        let u = f64::from(t) / 59.0;
        assert!((v.cam.x - VIEW_ORIGIN.x - 127.0 * (1.0 - u) * (1.0 - u)).abs() < 1e-9);
        seen.push(s.at);
        m.step(false);
    }
    // Ends at S; comes in at the left edge of the screen (section 3.2).
    assert_eq!(seen[59], CAMP_S);
    // Tick 0: the ground origin is off the screen, left of x 0, and at most 20 screen px of the
    // cell reach into the screen.
    let first = st.outbound_scout(0);
    let cam0 = P2::new(VIEW_ORIGIN.x + 127.0, VIEW_ORIGIN.y);
    let origin0 = to_screen(first.at, cam0, 1.0);
    let (x, _, w, _) = cell_dest(&st.rig, &first, cam0, 1.0);
    assert!(origin0.x < 0.0, "ground origin at screen x {}", origin0.x);
    assert!(x + w <= 20.0, "the cell reaches {} screen px into the screen", x + w);
    // Every Outbound tick: the whole screen lies inside the background rectangle.
    let (bx, by, bw, bh) = gold_keeper::view::BG_WORLD;
    let mut m = Match::new(DEFAULT_SEED);
    m.step(true);
    let mut least_right_margin = f64::MAX;
    while m.phase() == Phase::Outbound {
        let v = view_state(&m, &st);
        let k = gold_keeper::view::K * v.zoom;
        let (left, top) = (v.cam.x, v.cam.y);
        let (right, bottom) = (left + SCREEN_W / k, top + SCREEN_H / k);
        assert!(left >= bx && top >= by, "tick {}", m.phase_timer());
        assert!(right <= bx + bw && bottom <= by + bh, "tick {}: right {right}, bottom {bottom}", m.phase_timer());
        least_right_margin = least_right_margin.min(bx + bw - right);
        m.step(false);
    }
    // Measured values only (no limit): the opaque pixels of that first frame on the screen.
    // Flipped: cell column c lands at x + w - (c + 1).
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../materials/gold-keeper/art");
    let bytes = std::fs::read(dir.join("scout_run.png")).unwrap();
    let img = macroquad::prelude::Image::from_file_with_format(
        &bytes,
        Some(macroquad::prelude::ImageFormat::Png),
    )
    .unwrap();
    let d = st.rig.clip(ClipId::ScoutRun);
    let (c0, _, _, _) =
        opaque_bounds(&img.bytes, u32::from(img.width), d.cell_rect(first.frame)).unwrap();
    let right = x + w - f64::from(c0);
    // Opaque pixels of that frame that land on the screen (x >= 0).
    let (cx, cy, cw, ch) = d.cell_rect(first.frame);
    let (mut on, mut rows) = (0u32, (u32::MAX, 0u32));
    for yy in 0..ch {
        for xx in 0..cw {
            let a = img.bytes[(((cy + yy) * u32::from(img.width) + cx + xx) * 4 + 3) as usize];
            if a > 0 && x + w - f64::from(xx + 1) >= 0.0 {
                on += 1;
                rows = (rows.0.min(yy), rows.1.max(yy));
            }
        }
    }
    println!(
        "check1 outbound: tick 0 ground origin at screen x {:.2}, cell right side {:.2} (limit 20), visible right side {right:.2} screen px, {on} opaque px on screen, cell rows {}..{}; least right margin of the screen inside the background {least_right_margin:.3} world px",
        origin0.x,
        x + w,
        rows.0,
        rows.1,
    );
    // It moves right every tick while it runs, and never back; the stop clip's pushes are 0 from
    // frame 05 on, so there it stands.
    for (t, w) in seen.windows(2).enumerate() {
        if t < 48 {
            assert!(w[1].x > w[0].x, "tick {t}");
        } else {
            assert!(w[1].x >= w[0].x, "tick {t}");
        }
    }
}

#[test]
fn check1_scout_in_camp_pick_idle_then_look() {
    let st = stage();
    let plan = Plan::new(DEFAULT_SEED, 1);
    let mut m = run_until(DEFAULT_SEED, Autoplayer::Never, |m| m.phase() == Phase::Camp);
    let mut last_look = None;
    while m.phase() == Phase::Camp {
        let ct = m.camp_timer();
        let s = view_state(&m, &st).scout.unwrap();
        assert_eq!(s.at, st.camp_spot);
        if ct < plan.warning {
            let f = ct as usize % 186;
            let want = if f < 90 { (ClipId::ScoutPick, f) } else { (ClipId::ScoutIdle, f - 90) };
            assert_eq!((s.clip, s.frame), want, "camp timer {ct}");
        } else {
            let f = ((ct - plan.warning) as usize).min(11);
            assert_eq!((s.clip, s.frame), (ClipId::ScoutLook, f), "camp timer {ct}");
            last_look = Some(s.frame);
        }
        m.step(false);
    }
    assert_eq!(last_look, Some(11), "the look clip holds its last frame");
}

#[test]
fn check1_scout_recall_homeward_lost() {
    let st = stage();
    // Recall and Homeward with Ideal.
    let mut m = run_until(DEFAULT_SEED, Autoplayer::Ideal, |m| m.phase() == Phase::Recall);
    let s = view_state(&m, &st).scout.unwrap();
    assert_eq!((s.clip, s.frame, s.at, s.alpha), (ClipId::ScoutStop, 11, CAMP_S, 1.0));
    assert!(view_state(&m, &st).recall_column.is_some());
    while m.phase() == Phase::Recall {
        let v = view_state(&m, &st);
        assert!(v.bank_lit);
        assert!((v.bank_bar - f64::from(m.phase_timer()) / 30.0).abs() < 1e-12);
        m.step(false);
    }
    assert_eq!(m.phase(), Phase::Homeward);
    // Near miss (section 7): the hunter would have arrived 12 ticks or less after the Recall
    // ended; when it reaches the empty spot the picture holds for 6 ticks.
    let plan = *m.current_plan().unwrap();
    let recall_end = m.recalls().last().unwrap().camp_timer + 30;
    let near_miss = plan.arrival >= recall_end && plan.arrival - recall_end <= 12;
    let mut held = 0;
    for pt in 0..48u32 {
        assert_eq!(m.phase_timer(), pt);
        let ct = m.camp_timer();
        let hold = near_miss && ct >= plan.arrival && ct - plan.arrival < 6;
        let drawn = if hold { pt - (ct - plan.arrival) } else { pt };
        let v = view_state(&m, &st);
        assert_eq!(v.hold, hold, "pt {pt}");
        if hold {
            held += 1;
            assert_eq!(v.zoom, 1.06);
        }
        if drawn < 18 {
            let s = v.scout.unwrap();
            assert_eq!((s.clip, s.frame, s.at), (ClipId::ScoutStop, 11, CAMP_S));
            assert!((s.alpha - (1.0 - f64::from(drawn) / 18.0)).abs() < 1e-12, "pt {pt}");
            assert!(v.ring.is_some() && v.flash > 0.0);
        } else {
            assert!(v.scout.is_none(), "faded out after 18 ticks");
        }
        assert_eq!(v.bank_lit, drawn < 24);
        m.step(false);
    }
    println!(
        "check1 homeward: seed {DEFAULT_SEED} Ideal sortie 1: arrival {} ticks after the Recall ended, near miss {near_miss}, held {held} ticks",
        i64::from(plan.arrival) - i64::from(recall_end)
    );
    assert_eq!(held, if near_miss { 6 } else { 0 });
    // Lost with Never.
    let mut m = run_until(DEFAULT_SEED, Autoplayer::Never, |m| m.phase() == Phase::Lost);
    for pt in 0..120u32 {
        let v = view_state(&m, &st);
        let red = (1.0 - f64::from(pt) / 24.0).max(0.0);
        assert!((v.scout_red - red).abs() < 1e-12);
        let alpha = if pt < 6 { 1.0 } else { (1.0 - f64::from(pt - 6) / 24.0).max(0.0) };
        match v.scout {
            Some(s) => {
                assert_eq!((s.clip, s.frame, s.at), (ClipId::ScoutStop, 11, CAMP_S));
                assert!((s.alpha - alpha).abs() < 1e-12, "pt {pt}");
            }
            None => assert_eq!(alpha, 0.0, "pt {pt}"),
        }
        assert_eq!(v.hold, pt < 6);
        m.step(false);
    }
}

#[test]
fn check1_hunter_rows() {
    let st = stage();
    let plan = Plan::new(DEFAULT_SEED, 1);
    let big_t = plan.approach;
    let mut m = run_until(DEFAULT_SEED, Autoplayer::Never, |m| m.phase() == Phase::Camp);
    while m.phase() == Phase::Camp {
        let ct = m.camp_timer();
        let v = view_state(&m, &st);
        if ct < plan.warning {
            assert!(v.hunter.is_none() && v.warning.is_none(), "not before the warning");
        } else {
            let t = ct - plan.warning;
            let h = v.hunter.unwrap();
            assert!(!h.flip);
            if t + 10 < big_t {
                let f = (i64::from(t) - i64::from(big_t) + 2).rem_euclid(64) as usize;
                assert_eq!((h.clip, h.frame), (ClipId::HunterRun, f), "t {t}");
                assert!(f < 64);
            } else {
                assert_eq!((h.clip, h.frame), (ClipId::HunterStop, (t + 10 - big_t) as usize));
            }
            let fade = (f64::from(t + 1) / 9.0).min(1.0);
            assert!((h.alpha - fade).abs() < 1e-12, "fades in over 9 ticks");
            assert!(v.warning.is_some());
        }
        m.step(false);
    }
    // Lost: reach for 6 ticks at the stop point, then the lost clip; fades in the last 24.
    assert_eq!(m.phase(), Phase::Lost);
    for pt in 0..120u32 {
        let v = view_state(&m, &st);
        let h = v.hunter.unwrap();
        assert_eq!(h.at, st.hunter_stop);
        if pt < 6 {
            assert_eq!((h.clip, h.frame), (ClipId::HunterReach, 0));
        } else {
            assert_eq!((h.clip, h.frame), (ClipId::HunterLost, ((pt - 6) as usize).min(53)));
        }
        let fade = (f64::from(120 - pt) / 24.0).min(1.0);
        assert!((h.alpha - fade).abs() < 1e-12, "pt {pt}");
        m.step(false);
    }
    // Homeward: the hunter keeps coming to the empty spot (Ideal).
    let mut m = run_until(DEFAULT_SEED, Autoplayer::Ideal, |m| m.phase() == Phase::Homeward);
    let mut shown = 0;
    while m.phase() == Phase::Homeward {
        if let Some(h) = view_state(&m, &st).hunter {
            shown += 1;
            assert!(h.at.dist(st.hunter_stop) <= st.hunter_pace * 40.0);
        }
        m.step(false);
    }
    assert_eq!(shown, 48);
}

#[test]
fn check1_hunter_run_frame_formula_for_all_t() {
    let st = stage();
    for big_t in [84u32, 100, 156] {
        for t in 0..big_t.saturating_sub(10) {
            let (h, _) = st.hunter_at(t, big_t);
            let want = (i64::from(t) - i64::from(big_t) + 2).rem_euclid(64);
            assert_eq!((h.clip, h.frame as i64), (ClipId::HunterRun, want));
        }
        for t in big_t..big_t + 6 {
            assert_eq!(st.hunter_at(t, big_t).0.clip, ClipId::HunterReach);
        }
        assert_eq!(st.hunter_at(big_t + 6, big_t).0.clip, ClipId::HunterLost);
        assert_eq!(st.hunter_at(big_t + 500, big_t).0.frame, 53);
    }
}

// ---- Check 2: feet planted inside one clip ----

/// World positions of both feet of a drawn scout frame, with their lifts.
fn feet(st: &Stage, s: &gold_keeper::view::SpriteDraw) -> [(P2, f64); 2] {
    let f = st.rig.clip(s.clip).feet[s.frame];
    [
        (st.rig.world_of(s.clip, s.at, f.left, s.flip), f.left_lift),
        (st.rig.world_of(s.clip, s.at, f.right, s.flip), f.right_lift),
    ]
}

#[test]
fn check2_planted_feet_stay_within_one_world_px() {
    let st = stage();
    let mut worst: f64 = 0.0;
    let mut pairs = 0;
    let mut check = |a: &gold_keeper::view::SpriteDraw, b: &gold_keeper::view::SpriteDraw| {
        if a.clip != b.clip {
            return;
        }
        for (fa, fb) in feet(&st, a).iter().zip(feet(&st, b).iter()) {
            if fa.1 == 0.0 && fb.1 == 0.0 {
                let d = fa.0.dist(fb.0);
                worst = worst.max(d);
                pairs += 1;
                assert!(d <= 1.0, "{:?} {} -> {}: {d}", a.clip, a.frame, b.frame);
            }
        }
    };
    // The 60 Outbound ticks.
    for t in 0..59 {
        check(&st.outbound_scout(t), &st.outbound_scout(t + 1));
    }
    // Camp loops: pick and idle by the camp timer, and the look clip.
    let mut m = run_until(DEFAULT_SEED, Autoplayer::Never, |m| m.phase() == Phase::Camp);
    let mut prev = view_state(&m, &st).scout.unwrap();
    for _ in 0..400 {
        m.step(false);
        if m.phase() != Phase::Camp {
            break;
        }
        let s = view_state(&m, &st).scout.unwrap();
        check(&prev, &s);
        prev = s;
    }
    for ct in 0..2 * 186u32 {
        let f = |c: u32| {
            let f = c as usize % 186;
            if f < 90 { (ClipId::ScoutPick, f) } else { (ClipId::ScoutIdle, f - 90) }
        };
        let s = |(clip, frame): (ClipId, usize)| gold_keeper::view::SpriteDraw {
            clip,
            frame,
            at: st.camp_spot,
            flip: true,
            alpha: 1.0,
        };
        check(&s(f(ct)), &s(f(ct + 1)));
    }
    println!("check2: {pairs} planted foot pairs, largest move {worst:.4} world px");
}

// ---- Check 3: the joint between the last stop frame and the first idle frame ----

#[test]
fn check3_camp_spot_joins_the_feet() {
    let st = stage();
    let stop = gold_keeper::view::SpriteDraw {
        clip: ClipId::ScoutStop,
        frame: 11,
        at: CAMP_S,
        flip: true,
        alpha: 1.0,
    };
    let idle = gold_keeper::view::SpriteDraw {
        clip: ClipId::ScoutIdle,
        frame: 0,
        at: st.camp_spot,
        flip: true,
        alpha: 1.0,
    };
    let (a, b) = (feet(&st, &stop), feet(&st, &idle));
    let centre = a[0].0.mid(a[1].0).dist(b[0].0.mid(b[1].0));
    let left = a[0].0.dist(b[0].0);
    let right = a[1].0.dist(b[1].0);
    println!(
        "check3: centre {centre:.4} world px; left foot {left:.3} world px; right foot {right:.3} world px; camp spot ({:.3}, {:.3})",
        st.camp_spot.x, st.camp_spot.y
    );
    assert!(centre <= 1.0);
}

// ---- Check 4: the hunter's approach ----

#[test]
fn check4_hunter_reaches_its_stop_point_at_a_steady_pace() {
    let st = stage();
    assert!((CAMP_S.dist(st.hunter_stop) - HUNTER_STOP_DIST).abs() < 1e-9);
    assert!(st.hunter_stop.x > CAMP_S.x, "the hunter comes from the right");
    for seed in [DEFAULT_SEED, 4242, 1, 42] {
        for sortie in 1..=6 {
            let big_t = Plan::new(seed, sortie).approach;
            let (at_t, _) = st.hunter_at(big_t, big_t);
            assert_eq!(at_t.at, st.hunter_stop);
            let dist: Vec<f64> = (0..=big_t).map(|t| st.hunter_at(t, big_t).0.at.dist(st.hunter_stop)).collect();
            for w in dist.windows(2) {
                assert!((w[0] - w[1] - st.hunter_pace).abs() < 1e-9, "steady fall");
            }
        }
    }
    println!("check4: pace {:.4} world px per tick; stop point ({:.2}, {:.2})", st.hunter_pace, st.hunter_stop.x, st.hunter_stop.y);
}

// ---- Check 5 (layout part): panels inside 1280 x 720 ----

#[test]
fn check5_panels_inside_the_screen() {
    for (name, (x, y, w, h)) in layout::panels() {
        assert!(x >= 0.0 && y >= 0.0 && x + w <= SCREEN_W && y + h <= SCREEN_H, "{name}");
    }
    // The map circle's edge is 32 px from the right and bottom of the screen.
    let (cx, cy) = layout::MAP_CENTRE;
    assert_eq!(SCREEN_W - (cx + layout::MAP_RADIUS), 32.0);
    assert_eq!(SCREEN_H - (cy + layout::MAP_RADIUS), 32.0);
    // The camp spot S is on the screen.
    let s = to_screen(CAMP_S, VIEW_ORIGIN, 1.0);
    assert!(s.x > 0.0 && s.x < SCREEN_W && s.y > 0.0 && s.y < SCREEN_H);
}

#[test]
fn check5_capture_rows_turned_top_first() {
    // 2 x 3 RGBA picture: every pixel of row r holds the value r.
    let (w, h) = (2, 3);
    let mut bytes: Vec<u8> = (0..h).flat_map(|r| vec![r as u8; w * 4]).collect();
    flip_rows(&mut bytes, w, h);
    let rows: Vec<u8> = bytes.chunks_exact(w * 4).map(|row| row[0]).collect();
    assert_eq!(rows, vec![2, 1, 0]);
    assert!(bytes.chunks_exact(w * 4).all(|row| row.iter().all(|&b| b == row[0])));
    flip_rows(&mut bytes, w, h);
    assert_eq!(bytes, (0..h).flat_map(|r| vec![r as u8; w * 4]).collect::<Vec<u8>>());
}

// ---- Check 6: the drawing never changes the rules state ----

fn reference_line(seed: u64, player: Autoplayer, m: &Match) -> String {
    let c = m.counts();
    let (kind, a, b) = fix_line(m).code();
    format!(
        "seed={seed} player={} score={} sorties={} kept={} reached={} expired={} wasted={} fix={kind}:{a}:{b}\n",
        player.name(),
        m.score(),
        c.sorties,
        c.kept,
        c.reached,
        c.expired,
        c.wasted,
    )
}

#[test]
fn check6_reference_file_with_the_drawing_running() {
    let st = stage();
    let mut built = String::new();
    for seed in [DEFAULT_SEED, 4242] {
        for player in ALL {
            let m = play_with(seed, |m: &Match| {
                let _ = view_state(m, &st);
                player.presses(m)
            });
            assert_eq!(m.events(), play(seed, player).events());
            built.push_str(&reference_line(seed, player, &m));
        }
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/gold_keeper_autoplay.txt");
    assert_eq!(built, std::fs::read_to_string(path).unwrap());
}
