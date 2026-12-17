//! G5 acceptance check 11 (docs/spec/G5_gold_keeper_words_screens.md, section 10): the foot
//! point G, the ground marks at G, the shadow at the end of Outbound, and the coin piles.

use std::path::PathBuf;

use gold_keeper::font::FontMetrics;
use gold_keeper::screens::panel_texts;
use gold_keeper::sheet::{Rig, P2};
use gold_keeper::view::{layout, time_text, view_state, Carried, Stage, CAMP_S};
use gold_keeper::words::{Words, ENGLISH};
use gold_keeper::{Autoplayer, Match, Phase, DEFAULT_SEED};

fn stage() -> Stage {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../materials/gold-keeper/art");
    Stage::new(Rig::load(&dir).unwrap())
}

fn dist(a: P2, b: P2) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

#[test]
fn check11_foot_point_and_ground_marks_at_g() {
    let st = stage();
    let g = st.ground;
    assert!(dist(g, P2::new(1120.1, 712.1)) <= 0.5, "G is {g:?}");
    let mut m = Match::new(DEFAULT_SEED);
    let mut standing = 0;
    while !m.is_over() {
        let p = Autoplayer::LateThenIdeal.presses(&m);
        m.step(p);
        let v = view_state(&m, &st);
        // The ellipse, the arc, the column and the ring are drawn around v.ground.
        assert_eq!(v.ground, g);
        if matches!(m.phase(), Phase::Ready | Phase::Camp | Phase::Recall | Phase::Lost) && v.scout.is_some() {
            assert_eq!(v.scout_shadow, Some(g), "standing shadow at G in {:?}", m.phase());
            standing += 1;
        }
    }
    println!(
        "check11: G = ({:.2}, {:.2}), {:.3} world px from (1120.1, 712.1); S = ({}, {}); ground marks and standing shadow at G on {standing} ticks",
        g.x,
        g.y,
        dist(g, P2::new(1120.1, 712.1)),
        CAMP_S.x,
        CAMP_S.y
    );
}

#[test]
fn check11_column_is_brightest_at_its_foot_and_fades_to_nothing() {
    use gold_keeper::render::column_alpha;
    assert!((column_alpha(0.5, 0.0) - 0.45).abs() < 1e-12, "45% at the foot in the middle");
    for t in 0..=100 {
        let s = f64::from(t) / 100.0;
        assert!(column_alpha(s, 1.0).abs() < 1e-12, "nothing at the top");
        assert!(column_alpha(0.0, s).abs() < 1e-12 && column_alpha(1.0, s).abs() < 1e-12, "nothing at the sides");
        for q in 0..=100 {
            let r = f64::from(q) / 100.0;
            assert!(column_alpha(s, r) <= column_alpha(0.5, 0.0) + 1e-12);
            // Smooth: a step of 1% moves the opacity by less than 2 percentage points.
            assert!((column_alpha(s, r) - column_alpha((s + 0.01).min(1.0), r)).abs() < 0.02);
            assert!((column_alpha(s, r) - column_alpha(s, (r + 0.01).min(1.0))).abs() < 0.02);
        }
    }
    // The foot band meets the column without a step and fades to nothing below G.
    use gold_keeper::render::column_foot_alpha;
    for t in 0..=100 {
        let s = f64::from(t) / 100.0;
        assert!((column_foot_alpha(s, 0.0) - column_alpha(s, 0.0)).abs() < 1e-12);
        assert!(column_foot_alpha(s, 1.0).abs() < 1e-12);
        for q in 0..100 {
            let r = f64::from(q) / 100.0;
            let step = (column_foot_alpha(s, r) - column_foot_alpha(s, r + 0.01)).abs();
            assert!(step < 0.02, "the band fades smoothly");
        }
    }
    println!("check11: column opacity 0.45 at the foot middle, 0 at the top, left and right, smooth; the foot band below G meets it and fades to 0");
}

#[test]
fn check11_shadow_comes_to_g_without_a_jump() {
    let st = stage();
    let mut m = Match::new(DEFAULT_SEED);
    let mut ends = 0;
    let mut worst: f64 = 0.0;
    let mut prev: Option<(Phase, Option<P2>)> = None;
    while !m.is_over() {
        let p = Autoplayer::Ideal.presses(&m);
        m.step(p);
        let v = view_state(&m, &st);
        if let Some((Phase::Outbound, Some(a))) = prev {
            if m.phase() == Phase::Camp {
                let b = v.scout_shadow.unwrap();
                worst = worst.max(dist(a, b));
                ends += 1;
            }
        }
        prev = Some((m.phase(), v.scout_shadow));
    }
    assert!(ends > 0);
    // A step of the walk, not a jump: the shadow moves no more on this tick than the
    // largest move of one Outbound tick.
    let mut m = Match::new(DEFAULT_SEED);
    let mut step_max: f64 = 0.0;
    let mut last: Option<P2> = None;
    while !m.is_over() {
        let p = Autoplayer::Ideal.presses(&m);
        m.step(p);
        let v = view_state(&m, &st);
        if m.phase() == Phase::Outbound {
            if let (Some(a), Some(b)) = (last, v.scout_shadow) {
                step_max = step_max.max(dist(a, b));
            }
            last = v.scout_shadow;
        } else {
            last = None;
        }
    }
    assert!(worst <= step_max.max(1.0), "jump {worst} vs walk step {step_max}");
    println!("check11: {ends} Outbound ends; shadow move into Camp at most {worst:.2} world px (walk step at most {step_max:.2})");
}

#[test]
fn check11_coin_piles_stay_clear_of_the_time_text() {
    let st = stage();
    let fm = FontMetrics::built_in();
    let words = Words::parse(ENGLISH).unwrap();
    let mut m = Match::new(DEFAULT_SEED);
    let mut states = 0;
    let mut top_min = f64::MAX;
    let (hw, hh) = layout::COIN_HALF;
    while !m.is_over() {
        let p = Autoplayer::LateThenIdeal.presses(&m);
        m.step(p);
        if !matches!(m.phase(), Phase::Camp | Phase::Recall) {
            continue;
        }
        let base = view_state(&m, &st);
        for coins in 1..=14u32 {
            let mut v = base.clone();
            v.carried = Some(Carried {
                gold: coins * 10,
                coins,
                fly: 0.0,
            });
            let (_, drawn) = panel_texts(&v, true, &st, &words, &fm);
            assert_eq!(drawn.len(), coins as usize);
            // Piles of at most 5: count coins per x.
            let mut xs: Vec<i64> = drawn.iter().map(|c| (c.0.x * 1000.0).round() as i64).collect();
            xs.sort_unstable();
            let mut run = 1;
            for w in xs.windows(2) {
                run = if w[0] == w[1] { run + 1 } else { 1 };
                assert!(run <= 5, "a pile of more than 5");
            }
            for (c, _, _) in &drawn {
                let top = c.y - hh;
                top_min = top_min.min(top);
                assert!(top > layout::COIN_TOP_LIMIT, "coin top {top} reaches y 130");
                for (ticks, size) in [(2700u32, layout::TIME_SIZE), (599, layout::TIME_SIZE_BIG)] {
                    let t = time_text(ticks);
                    let (x, y, w, h) = layout::time_text_box(fm.width(&t, size), size);
                    let apart = c.x + hw < x || c.x - hw > x + w || c.y + hh < y || c.y - hh > y + h;
                    assert!(apart, "coin at {c:?} touches the time text box at {size}");
                }
            }
        }
        states += 1;
    }
    println!("check11: {states} Camp/Recall ticks x 1..14 coins: piles of at most 5, highest coin top y {top_min:.2} (> 130), clear of the time text at 22 and 34 px");
}
