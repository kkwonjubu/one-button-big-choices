//! Checks 8 and 9 of docs/spec/G8_frontline_swap_match_input.md (section 6) and the rules of
//! section 5: the board is a pure function from the rules state to shapes, tested without a
//! window.

use frontline_swap::board::{
    board, distance_text, finger_width, glyph_sheets, hit_left, hp_text, mark_kind, outside, picture_scenes, plan,
    preview_rings, shield_x, step_for, time_text, Board, MarkKind, Part, Rgba, Shape, View, PREVIEW_LOOP_STEPS, RED,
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

/// G38 F2: the x of the tip of the tag of hit `i`, the leftmost point of all its shapes.
fn tag_left(b: &Board, i: usize) -> f64 {
    let sheets = glyph_sheets();
    b.all(Part::Hit(i)).iter().filter_map(|s| frontline_swap::board::bounds(&sheets.layout, s)).map(|r| r.0).fold(f64::INFINITY, f64::min)
}

#[test]
fn check8_column_heights_at_full_hp() {
    let m = Match::new(DEFAULT_SEED);
    let b = board_of(&m);
    // G38 F1: a bar 26 px high over each head; the fill at full HP is 1.2 px per HP long and
    // starts at the right end of the black field.
    // In place of the old check of the column's x: the bar begins 103 px (BIG) or 64 px (SMALL)
    // left of the place of its unit, the field 1 px inside it.
    for (unit, len, left) in [(Unit::Big, 144.0, 103.0), (Unit::Small, 96.0, 64.0)] {
        let (bx, _, bw, bh, _) = rect(b.find(Part::Bar(unit)).unwrap());
        let (fx, _, fw, _, field) = rect(b.find(Part::Field(unit)).unwrap());
        let (x, _, w, _, colour) = rect(b.find(Part::Fill(unit)).unwrap());
        assert_eq!((bh, x, w, field), (26.0, fx + fw, len, [0, 0, 0, 255]), "{unit:?}");
        assert_eq!(bw, 2.0 + fw + len);
        assert_eq!((bx, fx), (Places::at_rest(m.front()).x(unit) - left, bx + 1.0), "{unit:?}");
        assert_eq!(colour, frontline_swap::board::unit_colour(unit));
    }
    println!("check 8 with G38 F1: the fills at full HP: BIG 144 px, SMALL 96 px");
}

#[test]
fn check8_hit_heights_and_damage_numbers() {
    let hits = vec![
        Hit { clock: 40, size: HitSize::Small },
        Hit { clock: 50, size: HitSize::Medium },
        Hit { clock: 60, size: HitSize::Big },
    ];
    let b = board_of(&set_up(30, Unit::Big, FULL, hits));
    // G38 F2: a tag 70 x 34 px for each hit, its tip at the left edge of the hit, at the height of
    // its size, with the number and a minus at 30 px centred on its body (black on the small and
    // medium tags, white on the big one).
    for (i, (top, n, ink)) in [(346.0, "-6", [0, 0, 0, 255]), (384.0, "-16", [0, 0, 0, 255]), (346.0, "-38", [255; 4])].into_iter().enumerate() {
        let (_, y, w, h, _) = rect(b.all(Part::Hit(i))[1]);
        let tip = tag_left(&b, i);
        assert_eq!((tip, y, w + 12.0, h), (hit_left(Unit::Big, [10, 20, 30][i]), top, 70.0, 34.0), "hit {i}");
        match b.find(Part::Damage(i)).unwrap() {
            Shape::Text { text, size, x: tx, baseline, centred, colour } => {
                assert_eq!((text.as_str(), *size, *tx, *baseline, *centred, *colour), (n, 30.0, tip + 12.0 + 29.0, top + 28.0, true, ink));
            }
            s => panic!("{s:?}"),
        }
    }
    println!("check 8 with G38 F2: tags at y 346, 384, 346; damage -6, -16, -38");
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
        // G38 F2: the tip of the tag; at 96 steps it waits with its right end at 960.
        let lefts: Vec<f64> = (0..3).map(|i| tag_left(&b, i)).collect();
        let mid = shield + (940.0 - shield) / 2.0;
        assert_eq!(lefts, vec![shield, mid, 890.0], "{front:?}");
        assert_eq!(hit_left(front, 96), 940.0);
        println!("check 8: front {}: left edges {lefts:?} at 0, 48 and 96 steps", front.name());
    }
}

/// The mark on a unit: its length and colour.
fn mark(b: &Board, unit: Unit) -> Option<(f64, Rgba)> {
    b.find(Part::Mark(unit)).map(|s| {
        let (_, _, w, _, c) = rect(s);
        (w, c)
    })
}

#[test]
fn check8_share_marks_stands_and_falls_on_both_units() {
    let big = vec![Hit { clock: 40, size: HitSize::Big }];
    // G38 F1: the unit in front stands the hit: red, as long as the damage (38 HP x 1.2 px), at
    // the right end of the fill; nothing on the unit behind.
    let b = board_of(&set_up(30, Unit::Big, FULL, big.clone()));
    let (fx, _, fw, ..) = rect(b.find(Part::Fill(Unit::Big)).unwrap());
    let (mx, _, mw, ..) = rect(b.find(Part::Mark(Unit::Big)).unwrap());
    assert!((mw - 45.6).abs() < 1e-9 && (mx + mw - fx - fw).abs() < 1e-9, "front, stands: {mx} {mw}");
    assert_eq!(mark(&b, Unit::Big).unwrap().1, RED);
    assert_eq!(mark(&b, Unit::Small), None, "behind: no mark");
    // It would fall: the red part is the whole fill, with no blink (the same at every clock).
    for clock in [0, 24] {
        let b = board_of(&set_up(clock, Unit::Big, [300, 100], big.clone()));
        let fill = rect(b.find(Part::Fill(Unit::Big)).unwrap());
        assert_eq!(rect(b.find(Part::Mark(Unit::Big)).unwrap()), (fill.0, fill.1, fill.2, fill.3, RED), "front, falls at clock {clock}: the whole fill");
        assert!((fill.2 - 36.0).abs() < 1e-9);
        assert_eq!(mark(&b, Unit::Small), None, "behind, falls: no mark");
    }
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
    // G38 F1: BIG is still behind at this step, so it has no mark either.
    assert!(m.front() == Unit::Small && mark(&b, Unit::Big).is_none());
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
    // G38 F3: a unit that is down shows no number; its bar stays, empty.
    let mut m = set_up(30, Unit::Small, [1200, 50], vec![Hit { clock: 30, size: HitSize::Small }]);
    m.step();
    assert!(board_of(&m).find(Part::Hp(Unit::Small)).is_none() && board_of(&m).find(Part::Bar(Unit::Small)).is_some());
    match board_of(&m).find(Part::Hp(Unit::Big)).unwrap() {
        Shape::Text { size, x, baseline, centred, .. } => {
            // G38 F1: white at 30 px, centred in the field of its bar (BIG behind, at x 300:
            // the bar from 197, its field 60 px wide inside the 1 px edge), base line 24 px
            // below the top of the bar at 264.
            assert_eq!((*size, *centred, *baseline), (30.0, true, 264.0 + 24.0));
            assert_eq!(*x, 300.0 - 103.0 + 1.0 + 30.0);
        }
        s => panic!("{s:?}"),
    }
    println!("check 8: HP 1 tenth shows 1, 1195 shows 120, a unit that is down shows none");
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
                // G38 F1: "falls" is told by a red part as long as the whole fill.
                let b = board_of(&m);
                let (len, colour) = mark(&b, front).expect("a mark on the front unit");
                let (.., fill, _, _) = rect(b.find(Part::Fill(front)).unwrap());
                assert_eq!(colour, RED);
                let marked = (len - fill).abs() < 1e-9;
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
    // 22 px from step 24, 30 and 34 px from 30 (G38: the 18 px of the health numbers is gone).
    assert_eq!([22.0, 30.0, 34.0].map(step_for), [24, 30, 30]);
    let p = plan();
    assert_eq!(p.iter().map(|(s, _)| *s).collect::<Vec<_>>(), vec![24, 30]);
    // G38 F2: the minus of the numbers of the hits, only at 30 px.
    assert_eq!(p.iter().map(|(_, c)| c.iter().collect::<String>()).collect::<Vec<_>>(), vec!["0123456789.:", "0123456789.:-"]);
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
            // G38 F2: the tag and its number lie whole in 0..960 at every step; the tag waits
            // while the left edge of the hit is further right than 890.
            let tag = b.all(Part::Hit(0)).iter().filter_map(|s| frontline_swap::board::bounds(&sheets.layout, s)).fold((f64::INFINITY, 0.0f64), |(l, r), x| (l.min(x.0), r.max(x.0 + x.2)));
            let number = frontline_swap::board::bounds(&sheets.layout, b.find(Part::Damage(0)).unwrap()).unwrap();
            assert!(tag.0 >= 0.0 && tag.1 <= 960.0 && number.0 >= tag.0 && number.0 + number.2 <= tag.1, "{front:?} {before}: the tag {tag:?} and its number {number:?}");
            if hit_left(front, before) > tag.0 {
                cut.push(before);
            }
            assert!(outside(&sheets.layout, &b).is_empty(), "{front:?} {before} steps before: {:?}", outside(&sheets.layout, &b));
        }
        // The place where a hit comes into view and its pace stay.
        assert_eq!(hit_left(front, 96), 940.0);
        assert_eq!(cut.first(), Some(&96));
        println!("G19 2.6 with G38 F2: {front:?} in front: the tag waits at the right edge at {} to {} steps before landing and is whole on the screen at every step", cut.last().unwrap(), cut.first().unwrap());
    }
}
