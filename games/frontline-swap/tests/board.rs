//! Checks 8 and 9 of docs/spec/G8_frontline_swap_match_input.md (section 6) and the rules of
//! section 5: the board is a pure function from the rules state to shapes, tested without a
//! window.

use frontline_swap::board::{
    board, distance_text, finger_width, glyph_sheets, hit_left, hp_text, mark_colour, mark_kind, outside, picture_scenes,
    plan, preview_rings, shield_x, step_for, time_text, Board, MarkKind, Part, Rgba, Shape, View, DARK_RED, PREVIEW_LOOP_STEPS, RED,
};
use frontline_swap::control::{Control, Places, Press};
use frontline_swap::{HandSetUp, Hit, HitSize, Match, Phase, Unit, DEFAULT_SEED};

fn set_up(clock: u32, front: Unit, hp: [i32; 2], hits: Vec<Hit>) -> Match {
    Match::by_hand(HandSetUp { seed: 0, clock, front, hp, hits })
}

fn board_of(m: &Match) -> Board {
    board(View {
        m,
        places: Places::at_rest(m.front()),
        preview_steps: None,
    })
}

fn rect(s: &Shape) -> (f64, f64, f64, f64, Rgba) {
    match *s {
        Shape::Rect { x, y, w, h, colour } => (x, y, w, h, colour),
        _ => panic!("not a rectangle: {s:?}"),
    }
}

fn text(s: &Shape) -> &str {
    match s {
        Shape::Text { text, .. } => text,
        _ => panic!("not a text: {s:?}"),
    }
}

const FULL: [i32; 2] = [1200, 800];

#[test]
fn check8_column_heights_at_full_hp() {
    let m = Match::new(DEFAULT_SEED);
    let b = board_of(&m);
    for (unit, h) in [(Unit::Big, 180.0), (Unit::Small, 120.0)] {
        let (_, y, w, ch, _) = rect(b.find(Part::Column(unit)).unwrap());
        let (_, fy, _, fh, colour) = rect(b.find(Part::Fill(unit)).unwrap());
        assert_eq!((w, ch, y + ch), (30.0, h, 440.0), "{unit:?}");
        assert_eq!((fh, fy), (h, 440.0 - h));
        assert_eq!(colour, frontline_swap::board::unit_colour(unit));
    }
    // The column's right edge is 10 px left of the block's left edge.
    let (bx, ..) = rect(b.find(Part::Body(Unit::Small)).unwrap());
    let (cx, ..) = rect(b.find(Part::Column(Unit::Small)).unwrap());
    assert_eq!((bx, cx + 30.0), (420.0 - 20.0, bx - 10.0));
    println!("check 8: columns at full HP: BIG 180 px, SMALL 120 px");
}

#[test]
fn check8_hit_heights_and_damage_numbers() {
    let hits = vec![
        Hit { clock: 40, size: HitSize::Small },
        Hit { clock: 50, size: HitSize::Medium },
        Hit { clock: 60, size: HitSize::Big },
    ];
    let b = board_of(&set_up(30, Unit::Big, FULL, hits));
    for (i, (h, n)) in [(9.0, "6"), (24.0, "16"), (57.0, "38")].into_iter().enumerate() {
        let (x, y, w, hh, _) = rect(b.find(Part::Hit(i)).unwrap());
        assert_eq!((w, hh, y + hh), (26.0, h, 440.0));
        match b.find(Part::Damage(i)).unwrap() {
            Shape::Text { text, size, x: tx, baseline, centred, colour } => {
                assert_eq!((text.as_str(), *size, *tx, *baseline, *centred, *colour), (n, 30.0, x + 1.0, y - 6.0, false, [255; 4]));
            }
            s => panic!("{s:?}"),
        }
    }
    println!("check 8: hit heights 9, 24, 57 px; damage 6, 16, 38");
}

#[test]
fn check8_left_edge_of_a_hit_at_96_48_and_0_steps() {
    for (front, shield) in [(Unit::Big, 467.0), (Unit::Small, 454.0)] {
        assert_eq!(shield_x(front), shield);
        let hits = vec![
            Hit { clock: 100, size: HitSize::Small },
            Hit { clock: 148, size: HitSize::Small },
            Hit { clock: 196, size: HitSize::Small },
        ];
        let b = board_of(&set_up(100, front, FULL, hits));
        let lefts: Vec<f64> = (0..3).map(|i| rect(b.find(Part::Hit(i)).unwrap()).0).collect();
        let mid = shield + (940.0 - shield) / 2.0;
        assert_eq!(lefts, vec![shield, mid, 940.0], "{front:?}");
        assert_eq!(hit_left(front, 96), 940.0);
        println!("check 8: front {}: left edges {lefts:?} at 0, 48 and 96 steps", front.name());
    }
}

/// The mark on a unit: its height and colour.
fn mark(b: &Board, unit: Unit) -> Option<(f64, Rgba)> {
    b.find(Part::Mark(unit)).map(|s| {
        let (_, _, _, h, c) = rect(s);
        (h, c)
    })
}

#[test]
fn check8_share_marks_stands_and_falls_on_both_units() {
    let big = vec![Hit { clock: 40, size: HitSize::Big }];
    // Both stand the hit.
    let b = board_of(&set_up(30, Unit::Big, FULL, big.clone()));
    assert_eq!(mark(&b, Unit::Big), Some((57.0, [255, 255, 255, 150])), "front, stands: white at 59%");
    assert_eq!(mark(&b, Unit::Small), Some((57.0, [255, 255, 255, 71])), "behind, stands: white at 28%");
    // Both would fall: the mark is as high as the damage, at most the fill.
    // (At clock 0 the turn of red and dark red is on red.)
    let b = board_of(&set_up(0, Unit::Big, [300, 100], big.clone()));
    assert_eq!(mark(&b, Unit::Big), Some((45.0, RED)), "front, falls: red");
    assert_eq!(mark(&b, Unit::Small), Some((15.0, [235, 60, 60, 102])), "behind, falls: red at 40%");
    // Red and dark red in turn, 0.4 s (24 steps) each.
    assert_eq!(mark_colour(true, MarkKind::Falls, 0), RED);
    assert_eq!(mark_colour(true, MarkKind::Falls, 23), RED);
    assert_eq!(mark_colour(true, MarkKind::Falls, 24), DARK_RED);
    assert_eq!(mark_colour(true, MarkKind::Falls, 48), RED);
    let b = board_of(&set_up(24, Unit::Small, [300, 100], big.clone()));
    assert_eq!(mark(&b, Unit::Small), Some((15.0, DARK_RED)));
    // No mark in Over, none on a unit that is down, none without a hit in view.
    let mut m = set_up(2690, Unit::Big, FULL, vec![]);
    while m.phase() != Phase::Over {
        m.step();
    }
    assert!(mark(&board_of(&m), Unit::Big).is_none());
    let mut m = set_up(30, Unit::Small, [1200, 50], vec![Hit { clock: 30, size: HitSize::Small }, Hit { clock: 60, size: HitSize::Big }]);
    m.step();
    assert!(!m.stands(Unit::Small));
    let b = board_of(&m);
    assert!(mark(&b, Unit::Small).is_none() && b.find(Part::Down(Unit::Small)).is_some());
    assert!(mark(&b, Unit::Big).is_some());
    assert!(mark(&board_of(&set_up(30, Unit::Big, FULL, vec![])), Unit::Big).is_none());
}

#[test]
fn check8_hp_numbers() {
    assert_eq!((hp_text(1).as_str(), hp_text(0).as_str(), hp_text(1195).as_str()), ("1", "0", "120"));
    assert_eq!(hp_text(1200), "120");
    assert_eq!(hp_text(10), "1");
    assert_eq!(hp_text(11), "2");
    let b = board_of(&set_up(30, Unit::Big, [1195, 1], vec![]));
    assert_eq!(text(b.find(Part::Hp(Unit::Big)).unwrap()), "120");
    assert_eq!(text(b.find(Part::Hp(Unit::Small)).unwrap()), "1");
    // A unit that is down has 0.
    let mut m = set_up(30, Unit::Small, [1200, 50], vec![Hit { clock: 30, size: HitSize::Small }]);
    m.step();
    assert_eq!(text(board_of(&m).find(Part::Hp(Unit::Small)).unwrap()), "0");
    match board_of(&m).find(Part::Hp(Unit::Big)).unwrap() {
        Shape::Text { size, x, baseline, centred, .. } => {
            // Centred on its column, 6 px above its top (BIG behind, at x 300).
            assert_eq!((*size, *centred, *baseline), (30.0, true, 440.0 - 180.0 - 6.0));
            assert_eq!(*x, 300.0 - 33.0 - 10.0 - 15.0);
        }
        s => panic!("{s:?}"),
    }
    println!("check 8: HP 1 tenth shows 1, 0 shows 0, 1195 shows 120");
}

#[test]
fn check9_the_falls_mark_agrees_with_the_rules() {
    let mut cases = 0;
    let mut falls = 0;
    for front in Unit::BOTH {
        for size in [HitSize::Small, HitSize::Medium, HitSize::Big] {
            for hp in 1..=front.full_hp() {
                let mut hps = FULL;
                hps[if front == Unit::Big { 0 } else { 1 }] = hp;
                let mut m = set_up(30, front, hps, vec![Hit { clock: 30, size }]);
                let (_, colour) = mark(&board_of(&m), front).expect("a mark on the front unit");
                let marked = colour == RED || colour == DARK_RED;
                assert_eq!(mark_kind(hp, size.damage()) == MarkKind::Falls, marked);
                m.step();
                let fell = m.falls().iter().any(|f| f.unit == front);
                assert_eq!(marked, fell, "{front:?} {size:?} hp {hp}");
                cases += 1;
                falls += u32::from(fell);
            }
        }
    }
    println!("check 9: {cases} cases (both units, 3 hit sizes, every HP from 1 to full): the falls mark exactly when the rules make the unit fall ({falls} times)");
}

#[test]
fn section5_texts_and_the_plan_of_the_digits() {
    assert_eq!(distance_text(0), "0.0");
    assert_eq!(distance_text(105_900), "105.9");
    assert_eq!(distance_text(123_180), "123.2");
    assert_eq!(distance_text(60), "0.1");
    assert_eq!(time_text(2700), "0:45");
    assert_eq!(time_text(2699), "0:45");
    assert_eq!(time_text(600), "0:10");
    assert_eq!(time_text(1), "0:01");
    assert_eq!(time_text(0), "0:00");
    assert_eq!(time_text(3601), "1:01");
    // 18 px from step 19, 22 px from 24, 30 and 34 px from 30.
    assert_eq!([18.0, 22.0, 30.0, 34.0].map(step_for), [19, 24, 30, 30]);
    let p = plan();
    assert_eq!(p.iter().map(|(s, _)| *s).collect::<Vec<_>>(), vec![19, 24, 30]);
    let sheets = glyph_sheets();
    for (step, chars) in &p {
        for c in chars {
            assert!(sheets.layout.glyph(*step, *c).is_some_and(|g| g.place.is_some()), "{c} at {step}");
        }
    }
    println!(
        "digits: steps {:?}, {} glyphs on {} sheet(s) of {:?}, layout value {:016x}",
        p.iter().map(|(s, _)| *s).collect::<Vec<_>>(),
        sheets.layout.glyphs().len(),
        sheets.layout.sheets().len(),
        sheets.layout.sheets(),
        sheets.layout.value()
    );
}

#[test]
fn section5_the_last_10_s_and_the_dashes() {
    let mut m = set_up(2099, Unit::Big, FULL, vec![]);
    let size = |b: &Board| match b.find(Part::Time).unwrap() {
        Shape::Text { size, baseline, colour, .. } => (*size, *baseline, *colour),
        s => panic!("{s:?}"),
    };
    assert_eq!(size(&board_of(&m)), (22.0, 55.0, [255; 4]));
    m.step();
    assert_eq!(m.steps_left(), 600);
    assert_eq!(size(&board_of(&m)).0, 34.0);
    let mut colours = Vec::new();
    for _ in 0..60 {
        let (s, base, c) = size(&board_of(&m));
        assert_eq!((s, base), (34.0, 60.0));
        colours.push(c);
        m.step();
    }
    // White and orange in turn every 0.25 s (15 steps).
    assert_eq!(colours.iter().filter(|c| **c == [255; 4]).count(), 30);
    assert!(colours.windows(2).filter(|w| w[0] != w[1]).count() >= 3);
    // The dashes move 40 px per metre walked: standing still and walking look different.
    let dashes = |m: &Match| board_of(m).all(Part::Dash).iter().map(|s| rect(s).0).collect::<Vec<_>>();
    let mut m = set_up(30, Unit::Big, FULL, vec![]);
    let still = dashes(&m);
    m.step();
    assert_eq!(m.distance(), 60);
    let moved = dashes(&m);
    assert_ne!(still, moved);
    assert!((still[1] - moved[1] - 2.4).abs() < 1e-9, "60 mm is 2.4 px");
}

#[test]
fn section5_the_preview_layer_finger_and_rings() {
    let c = Control::new(DEFAULT_SEED);
    let b = board(View::of(&c));
    assert!(b.find(Part::PreviewShade).is_some());
    assert!(b.find(Part::Distance).is_none() && b.find(Part::Time).is_none() && b.find(Part::TimeBar).is_none());
    let order: Vec<Part> = b.items.iter().map(|i| i.part).collect();
    let first = |p: Part| order.iter().position(|x| *x == p).unwrap();
    assert!(first(Part::Ground) < first(Part::PreviewShade) && first(Part::PreviewShade) < first(Part::Button));
    assert!(first(Part::Ring) < first(Part::Hit(0)) && first(Part::Button) < first(Part::Hit(0)));
    assert_eq!(order.last(), Some(&Part::FingerRing), "the finger mark over everything");
    assert_eq!((finger_width(30), finger_width(64), finger_width(65)), (Some(28.0), Some(28.0), Some(20.0)));
    assert_eq!((finger_width(80), finger_width(81), finger_width(101), finger_width(102)), (Some(20.0), Some(26.0), Some(26.0), None));
    assert_eq!(preview_rings(0), [(100.0, 1.0), (110.0, 0.5)]);
    assert_eq!(preview_rings(30), [(110.0, 0.5), (100.0, 1.0)]);
    // After the start press the board shows the real match.
    let mut c = Control::new(DEFAULT_SEED);
    c.frame(0.0, &[Press::Space]);
    let b = board(View::of(&c));
    assert!(b.find(Part::PreviewShade).is_none() && b.find(Part::Distance).is_some());
}

#[test]
fn check10_every_panel_column_and_number_of_the_scenes_lies_inside() {
    let sheets = glyph_sheets();
    let scenes = picture_scenes(DEFAULT_SEED);
    let names: Vec<&str> = scenes.iter().map(|(n, _)| *n).collect();
    assert_eq!(
        names,
        [
            "ready_after_one_match",
            "preview_clock_35",
            "preview_clock_71",
            "preview_clock_100",
            "walking_clock_60",
            "walking_clock_1500",
            "unit_down",
            "over"
        ]
    );
    for (name, c) in &scenes {
        let b = board(View::of(c));
        let out = outside(&sheets.layout, &b);
        let (m, preview) = match c.preview() {
            Some(p) => (p.rules(), true),
            None => (c.real(), false),
        };
        println!(
            "scene {name}: {} phase {:?} clock {} front {} crossing {} hp {}:{} hits in view {}; outside: {out:?}",
            if preview { "preview" } else { "real" },
            m.phase(),
            m.clock(),
            m.front().name(),
            m.crossing(),
            m.hp(Unit::Big),
            m.hp(Unit::Small),
            m.hits_in_view().len()
        );
        assert!(out.is_empty(), "{name}: {out:?}");
    }
    let down = &scenes[6].1;
    assert!(!down.real().both_stand());
    assert_eq!(scenes[7].1.real().phase(), Phase::Over);
}

// ---- G19 (docs/spec/G19_frontline_swap_polish.md) 2.1 and 2.6 ----

/// The rings drawn on the board of a control.
fn rings_of(c: &Control) -> Vec<Shape> {
    board(View::of(c)).all(Part::Ring).into_iter().cloned().collect()
}

#[test]
fn g19_2_1_the_rings_at_step_k_of_the_first_and_of_the_fifth_loop_are_the_same() {
    assert_eq!(PREVIEW_LOOP_STEPS, 111);
    for k in 0..PREVIEW_LOOP_STEPS {
        assert_eq!(preview_rings(k), preview_rings(4 * PREVIEW_LOOP_STEPS + k), "step {k}");
    }
    // The preview as the game opens, frames of one step: the board of every step of loop 1
    // and of loop 5 (rules state, places and rings).
    let mut c = Control::new(DEFAULT_SEED);
    let mut first = Vec::new();
    let mut fifth = Vec::new();
    loop {
        let p = c.preview().expect("the preview runs");
        match p.loops() {
            0 => first.push((p.rules().clock(), board(View::of(&c)), rings_of(&c))),
            4 => fifth.push((p.rules().clock(), board(View::of(&c)), rings_of(&c))),
            5 => break,
            _ => {}
        }
        c.frame(1.0 / 60.0, &[]);
    }
    assert_eq!((first.len(), fifth.len()), (111, 111));
    for ((ca, ba, ra), (cb, bb, rb)) in first.iter().zip(&fifth) {
        assert_eq!(ca, cb);
        assert_eq!(ra, rb, "the rings at clock {ca}");
        assert_eq!(ba, bb, "the whole board at clock {ca}");
    }
    // The colour, thickness and the half second between the two rings stay; the size is that of
    // G34 2.1 (radius 100 to 120, in place of 70 to 90).
    let [(r0, a0), (r1, a1)] = preview_rings(0);
    assert_eq!((r0, a0, r1, a1), (100.0, 1.0, 110.0, 0.5));
    for k in 0..PREVIEW_LOOP_STEPS {
        for (r, a) in preview_rings(k) {
            assert!((100.0..120.0).contains(&r) && a > 0.0 && a <= 1.0);
        }
    }
    let Shape::Ring { thickness, colour, .. } = &first[0].2[0] else { panic!() };
    assert_eq!((*thickness, [colour[0], colour[1], colour[2]]), (5.0, [110, 200, 255]));
    println!("G19 2.1: the rings of all 111 steps of loop 1 and loop 5 are the same, and so is the whole board; the pulse counts from the start of each loop");
}

#[test]
fn g19_2_6_a_hit_number_counts_from_the_step_its_block_is_fully_inside() {
    let sheets = glyph_sheets();
    for front in [Unit::Big, Unit::Small] {
        let mut cut = Vec::new();
        for before in (0..=96u32).rev() {
            let m = set_up(1000, front, [1200, 800], vec![Hit { clock: 1000 + before, size: HitSize::Big }]);
            let b = board_of(&m);
            let Shape::Rect { x, w, .. } = *b.find(Part::Hit(0)).unwrap() else { panic!() };
            let coming = x + w > 960.0;
            assert_eq!(frontline_swap::board::hit_coming_in(&b, 0), coming);
            let number = frontline_swap::board::bounds(&sheets.layout, b.find(Part::Damage(0)).unwrap()).unwrap();
            if coming {
                cut.push(before);
            } else {
                assert!(number.0 + number.2 <= 960.0, "{front:?} {before}: the number of a block fully inside is inside");
            }
            assert!(outside(&sheets.layout, &b).is_empty(), "{front:?} {before} steps before: {:?}", outside(&sheets.layout, &b));
        }
        // The place where a hit comes into view and its pace stay.
        assert_eq!(hit_left(front, 96), 940.0);
        assert_eq!(cut.first(), Some(&96));
        println!("G19 2.6: {front:?} in front: the block is cut at x 960 at {} to {} steps before landing; from then on its number lies inside", cut.last().unwrap(), cut.first().unwrap());
    }
}
