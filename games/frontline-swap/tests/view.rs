//! The acceptance checks 1 to 7 and 9 of the G9 spec (docs/spec/G9_frontline_swap_view.md,
//! section 7), and the parts of check 8 that need no window. Check 8 itself is the picture
//! program `frontline_swap_pics`.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use frontline_swap::autoplay::{Autoplayer, ALL};
use frontline_swap::board::view::{
    art_dir, background_check_distances, background_pictures, fall_frame, frame_of, ground_shift, height_shares, hunter_height,
    hunter_pose, hunter_scale, hunter_x, layer_tiles, load_art, outside_pictures, picture_board, unit_halo_t, unit_pose,
    unit_shade_w, view_glyph_sheets, view_plan, view_scenes, Art, BackgroundMeasure, Clip, Draw, Layer, Look, Opaque, Owner,
    Pictures, Pose, Sprite, What, OUTLINE_MOVES, RUN_PX_PER_STEP, STRUCK, UNIT_SCALE, UNIT_SCALE_DEN, UNIT_SCALE_NUM, WARM,
};
use frontline_swap::board::{self, block_size, hit_left, shield_x, Part, Shape, View, BACKGROUND, WHITE};
use frontline_swap::control::{Control, Places, Press, BACK_X, FRONT_X};
use frontline_swap::{fix_line, HandSetUp, Hit, HitSize, Match, Phase, Unit, DEFAULT_SEED, MATCH_STEPS, VIEW_STEPS, WALK_MM};
use glyph_sheet::Layout;

fn loaded_art() -> &'static Art {
    static ART: OnceLock<Art> = OnceLock::new();
    ART.get_or_init(|| {
        let loaded = load_art(&art_dir());
        assert!(loaded.problems.is_empty(), "every file loads: {:?}", loaded.problems);
        loaded.art
    })
}

fn layout() -> &'static Layout {
    static LAYOUT: OnceLock<Layout> = OnceLock::new();
    LAYOUT.get_or_init(|| view_glyph_sheets().layout)
}

fn clip(c: Clip) -> frontline_swap::board::view::ClipData {
    *loaded_art().clip(c).expect("the clips loaded")
}

/// A match in Walking at `clock`, both units standing at full HP, `front` in front.
fn walking(clock: u32, front: Unit, hits: Vec<Hit>) -> Match {
    Match::by_hand(HandSetUp { seed: 1, clock, front, hp: [Unit::Big.full_hp(), Unit::Small.full_hp()], hits })
}

fn pictures_with(m: &Match, places: Places, look: &Look, art: &Art) -> Pictures {
    picture_board(View { m, places, preview_steps: None }, look, art, layout())
}

fn pictures(m: &Match, look: &Look) -> Pictures {
    pictures_with(m, Places::at_rest(m.front()), look, loaded_art())
}

fn unit_sprite(p: &Pictures, unit: Unit) -> Sprite {
    *p.sprite(What::Unit(unit)).expect("a unit sprite")
}

/// The drawn ground point of a unit sprite, at the one scale s_u of G19 2.8 (it was s = 1).
fn ground_point(s: &Sprite) -> (f64, f64) {
    let d = clip(s.clip);
    (s.dest.0 + d.anchor.0 * UNIT_SCALE, s.dest.1 + d.anchor.1 * UNIT_SCALE)
}

// ---- Check 1 ----

#[test]
fn check1_all_12_clips_and_4_layers_load_and_fit_their_sheets() {
    let loaded = load_art(&art_dir());
    assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
    let clips = loaded.art.clips.as_ref().expect("all 12 clips");
    assert_eq!(clips.len(), 12);
    assert_eq!(loaded.clip_images.len(), 12);
    for (c, (data, image)) in Clip::ALL.iter().zip(clips.iter().zip(&loaded.clip_images)) {
        let (w, h) = (u32::from(image.width), u32::from(image.height));
        println!(
            "check 1: {}: N {} COLS {} CELL {} x {} ANCHOR {} {} STEP {}; sheet {w} x {h}; {} rows",
            c.stem(),
            data.n,
            data.cols,
            data.cell.0,
            data.cell.1,
            data.anchor.0,
            data.anchor.1,
            data.step,
            data.rows()
        );
        assert_eq!(data.cell.0 * f64::from(data.cols), f64::from(w), "{}: CELL x COLS is the sheet width", c.stem());
        assert!(f64::from(data.rows()) * data.cell.1 <= f64::from(h), "{}: the N frames fit", c.stem());
        assert!(data.source(u64::from(data.n) - 1).1 + data.cell.1 <= f64::from(h), "{}: the last frame lies on the sheet", c.stem());
    }
    let widths: Vec<f64> = Layer::ALL.iter().map(|&l| loaded.art.tile_width(l).expect("layer loaded")).collect();
    println!("check 1: layers loaded 4, tile widths {widths:?}");
    assert_eq!(widths, vec![960.0, 970.0, 560.0, 970.0]);
    for (l, image) in Layer::ALL.iter().zip(&loaded.layer_images) {
        assert!(image.is_some(), "{} loaded", l.file());
    }
}

// ---- Check 2 ----

#[test]
fn check2_same_input_same_result() {
    for s in view_scenes(DEFAULT_SEED) {
        let a = picture_board(View::of(&s.control), &s.look, loaded_art(), layout());
        let b = picture_board(View::of(&s.control.clone()), &s.look.clone(), loaded_art(), layout());
        assert_eq!(a, b, "{}", s.name);
        assert!(!a.plain, "{}", s.name);
    }
}

#[test]
fn check2_units_half_way_through_a_crossing_are_drawn_at_the_given_places() {
    // The places the G8 view keeps, half way through a crossing.
    let mut c = Control::with_match(walking(100, Unit::Big, vec![]), false);
    c.frame(1.0 / 60.0, &[Press::Pointer]);
    while c.real().crossing() > 9 {
        c.frame(1.0 / 60.0, &[]);
    }
    let m = c.real();
    let places = c.places();
    println!(
        "check 2: crossing {} steps left; BIG drawn at {:.3}, SMALL at {:.3} (targets {FRONT_X} and {BACK_X})",
        m.crossing(),
        places.x(Unit::Big),
        places.x(Unit::Small)
    );
    let look = Look::given(500, [None; 2], [None; 2]);
    for p in [places, Places::given(351.25, 368.5)] {
        let pics = pictures_with(m, p, &look, loaded_art());
        for unit in Unit::BOTH {
            let s = unit_sprite(&pics, unit);
            let (x, y) = ground_point(&s);
            assert!((x - p.x(unit)).abs() < 1e-9 && (y - 440.0).abs() < 1e-9, "{unit:?} drawn at the given place");
            assert!((x - FRONT_X).abs() > 1.0 && (x - BACK_X).abs() > 1.0, "{unit:?} is not put on a target");
            assert_eq!(s.clip, Clip::of(unit, Pose::Stand), "a crossing shows the stand clip");
        }
    }
}

#[test]
fn check2_row1_down_clip_at_l_240_217_216_215_31_30_29_1() {
    let mut m = Match::by_hand(HandSetUp {
        seed: 1,
        clock: 100,
        front: Unit::Big,
        hp: [10, Unit::Small.full_hp()],
        hits: vec![Hit { clock: 100, size: HitSize::Big }],
    });
    m.step();
    assert_eq!(m.down_time(Unit::Big), 240);
    // Struck long ago, blocked long ago: the down row still comes first.
    let look = Look::given(1000, [Some(1000), None], [Some(1000), None]);
    let want = [(240, 0), (217, 23), (216, 24), (215, 24), (31, 24), (30, 24), (29, 25), (1, 53)];
    let mut got = Vec::new();
    for (l, frame) in want {
        while m.down_time(Unit::Big) > l {
            m.step();
        }
        assert_eq!(m.down_time(Unit::Big), l);
        assert_eq!(fall_frame(l), frame, "L = {l}");
        assert_eq!(unit_pose(&m, Unit::Big, &look), (Pose::Fall, frame), "L = {l}");
        let s = unit_sprite(&pictures(&m, &look), Unit::Big);
        assert_eq!((s.clip, s.frame), (Clip::BigFall, frame));
        got.push(format!("L={l}:{frame}"));
    }
    println!("check 2: fall frames {}", got.join(" "));
}

#[test]
fn check2_row2_struck_within_10_ticks_shows_the_hit_clip() {
    let m = walking(200, Unit::Small, vec![]);
    for a in 0..12u64 {
        let look = Look::given(100, [None, Some(100 - a)], [None; 2]);
        let (pose, raw) = unit_pose(&m, Unit::Small, &look);
        if a < 10 {
            assert_eq!((pose, raw), (Pose::Hit, a));
            let s = unit_sprite(&pictures(&m, &look), Unit::Small);
            assert_eq!((s.clip, s.frame), (Clip::SmallHit, a));
        } else {
            assert_eq!(pose, Pose::Walk, "after 10 ticks the next row");
        }
    }
}

#[test]
fn check2_row3_blocked_big_hit_shows_hit_then_the_end_of_brace() {
    let m = walking(200, Unit::Big, vec![]);
    let n = clip(Clip::BigBrace).n;
    let mut line = Vec::new();
    for a in 0..26u64 {
        let look = Look::given(100, [Some(100 - a), None], [Some(100 - a), None]);
        let (pose, raw) = unit_pose(&m, Unit::Big, &look);
        let s = unit_sprite(&pictures(&m, &look), Unit::Big);
        if a < 10 {
            assert_eq!((pose, s.clip, s.frame), (Pose::Hit, Clip::BigHit, a));
        } else if a < 24 {
            assert_eq!((pose, raw), (Pose::Brace, a));
            assert_eq!((s.clip, s.frame), (Clip::BigBrace, a.min(u64::from(n) - 1)), "at most the last frame");
        } else {
            assert_eq!(pose, Pose::Walk);
        }
        line.push(format!("{a}:{:?}{}", s.clip, s.frame));
    }
    println!("check 2: blocked big hit by tick {}", line.join(" "));
}

#[test]
fn check2_row4_walk_frame_is_ground_px_over_step_times_s_u() {
    // G19 2.8 (in place of "distance / 60 mm"): the whole part of the ground px walked over
    // (STEP x s_u).
    let mut m = walking(100, Unit::Big, vec![]);
    let look = Look::given(7, [None; 2], [None; 2]);
    for _ in 0..50 {
        m.step();
    }
    assert_eq!(m.distance(), 50 * WALK_MM);
    let want = (ground_shift(m.distance()) / (clip(Clip::BigWalk).step * UNIT_SCALE) + 1e-9).floor() as u64;
    for unit in Unit::BOTH {
        assert_eq!(unit_pose(&m, unit, &look), (Pose::Walk, want));
        let s = unit_sprite(&pictures(&m, &look), unit);
        let n = u64::from(clip(Clip::of(unit, Pose::Walk)).n);
        assert_eq!((s.clip, s.frame), (Clip::of(unit, Pose::Walk), want % n));
    }
}

#[test]
fn check2_row5_stand_clip_by_the_view_clock_elsewhere() {
    let look = Look::given(1234, [None; 2], [None; 2]);
    let n = |u: Unit| u64::from(clip(Clip::of(u, Pose::Stand)).n);
    // Ready.
    let ready = Match::new(5);
    // A crossing.
    let mut crossing = walking(100, Unit::Big, vec![]);
    crossing.press();
    crossing.step();
    // Over.
    let mut over = walking(2690, Unit::Big, vec![]);
    while over.phase() != Phase::Over {
        over.step();
    }
    // One unit down: the other stands but both do not.
    let mut one_down = Match::by_hand(HandSetUp {
        seed: 1,
        clock: 100,
        front: Unit::Big,
        hp: [10, Unit::Small.full_hp()],
        hits: vec![Hit { clock: 100, size: HitSize::Big }],
    });
    for _ in 0..3 {
        one_down.step();
    }
    for (name, m, units) in [
        ("Ready", &ready, vec![Unit::Big, Unit::Small]),
        ("crossing", &crossing, vec![Unit::Big, Unit::Small]),
        ("Over", &over, vec![Unit::Big, Unit::Small]),
        ("one down", &one_down, vec![Unit::Small]),
    ] {
        for u in units {
            assert_eq!(unit_pose(m, u, &look), (Pose::Stand, 1234), "{name} {u:?}");
            let s = unit_sprite(&pictures(m, &look), u);
            assert_eq!((s.clip, s.frame), (Clip::of(u, Pose::Stand), 1234 % n(u)), "{name} {u:?}");
        }
    }
}

#[test]
fn check2_colours_order_tags_and_rings() {
    let m = walking(200, Unit::Big, vec![Hit { clock: 250, size: HitSize::Big }, Hit { clock: 290, size: HitSize::Small }]);
    // SMALL struck 14 ticks ago: still red; BIG 15 ticks ago: warm again.
    let look = Look::given(100, [Some(85), Some(86)], [Some(80), None]);
    let p = pictures(&m, &look);
    assert_eq!(unit_sprite(&p, Unit::Small).colour, STRUCK);
    assert_eq!(unit_sprite(&p, Unit::Big).colour, WARM);
    // The unit further left (SMALL behind at 300) first; G38 F1: the bars after all units and
    // hunters, the one further left first; G38 F2: the tags with their numbers after the bars.
    let order: Vec<usize> = [
        What::Halo(Owner::Unit(Unit::Small)),
        What::Shade(Owner::Unit(Unit::Small)),
        What::Unit(Unit::Small),
        What::TagPlate(Unit::Small),
        What::Tag(Unit::Small),
        What::Halo(Owner::Unit(Unit::Big)),
        What::Unit(Unit::Big),
        What::Halo(Owner::Hunter(0)),
        What::Shade(Owner::Hunter(0)),
        What::Outline(0),
        What::Hunter(0),
        What::Hunter(1),
        What::G8(Part::Bar(Unit::Small)),
        What::G8(Part::Hp(Unit::Small)),
        What::G8(Part::Bar(Unit::Big)),
        What::G8(Part::Hp(Unit::Big)),
        What::G8(Part::Hit(0)),
        What::G8(Part::Damage(0)),
        What::G8(Part::Hit(1)),
        What::BlockRing(Unit::Big),
        What::G8(Part::Distance),
    ]
    .iter()
    .map(|w| p.position(*w).unwrap_or_else(|| panic!("{w:?} drawn")))
    .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "drawing order {order:?}");
    // The outline: 8 one-colour copies moved as the spec says.
    let hunter = *p.sprite(What::Hunter(0)).unwrap();
    let outlines = p.all(What::Outline(0));
    assert_eq!(outlines.len(), 8);
    for (d, (dx, dy)) in outlines.iter().zip(OUTLINE_MOVES) {
        let Draw::Sprite(o) = d else { panic!("an outline is a sprite") };
        assert!(o.one_colour && o.colour == [255, 196, 130, (0.9f64 * 255.0).round() as u8]);
        assert!((o.dest.0 - hunter.dest.0 - dx).abs() < 1e-9 && (o.dest.1 - hunter.dest.1 - dy).abs() < 1e-9, "moved by ({dx}, {dy})");
        assert_eq!((o.clip, o.frame, o.source), (hunter.clip, hunter.frame, hunter.source));
    }
    // G38 F2: the tag of a hit is opaque and drawn as on the plain board, its number stands on
    // it, and there is no plate behind the number.
    let g8 = board::board(View { m: &m, places: Places::at_rest(m.front()), preview_steps: None });
    let tag: Vec<&Draw> = p.all(What::G8(Part::Hit(0)));
    assert_eq!(tag, g8.all(Part::Hit(0)).into_iter().map(|s| Draw::Shape(s.clone())).collect::<Vec<_>>().iter().collect::<Vec<_>>());
    assert!(tag.iter().all(|d| matches!(d, Draw::Shape(Shape::Rect { colour, .. } | Shape::Triangle { colour, .. }) if colour[3] == 255)));
    assert!(p.find(What::DamagePlate(0)).is_none());
    // The name tags.
    for unit in Unit::BOTH {
        let Some(Draw::Shape(Shape::Rect { x, y, w, h, colour })) = p.find(What::TagPlate(unit)) else { panic!() };
        let width = board::text_width(layout(), unit.name(), 22.0) + 10.0;
        let ux = Places::at_rest(m.front()).x(unit);
        assert_eq!((*x, *y, *w, *h, *colour), (ux - width / 2.0, 464.0, width, 24.0, board::unit_colour(unit)));
        assert_eq!(
            p.find(What::Tag(unit)),
            Some(&Draw::Shape(Shape::Text { text: unit.name().to_string(), size: 22.0, x: ux, baseline: 483.0, centred: true, colour: [0, 0, 0, 255] }))
        );
    }
    // The ring of the blocked big hit 20 ticks after it: radius 20 + 156 x 20/36, fading.
    let Some(Draw::Shape(Shape::Ring { x, y, r, thickness, colour })) = p.find(What::BlockRing(Unit::Big)) else { panic!() };
    assert_eq!((*x, *y, *thickness), (FRONT_X, 380.0, 10.0));
    assert!((r - (20.0 + 156.0 * 20.0 / 36.0)).abs() < 1e-9);
    assert_eq!(*colour, [255, 217, 0, (16.0f64 / 36.0 * 255.0).round() as u8]);
    assert!(Look::given(136, [None; 2], [Some(100), None]).blocked_ago(Unit::Big) == Some(36));
    assert!(pictures(&m, &Look::given(136, [None; 2], [Some(100), None])).find(What::BlockRing(Unit::Big)).is_none(), "gone after 36 ticks");
    // A down unit has no tag; the G8 bars, panels and numbers stay as they are.
    let g8 = board::board(View { m: &m, places: Places::at_rest(m.front()), preview_steps: None });
    for item in &g8.items {
        if matches!(
            item.part,
            Part::Bar(_) | Part::Field(_) | Part::Lost(_) | Part::Fill(_) | Part::Mark(_) | Part::MarkEdge(_) | Part::Hp(_) | Part::Damage(_) | Part::Distance | Part::TimeBar | Part::Time | Part::Button | Part::Arrow
        ) {
            assert!(p.all(What::G8(item.part)).contains(&&Draw::Shape(item.shape.clone())), "{:?} as in G8", item.part);
        }
    }
    for part in [Part::Body(Unit::Big), Part::Head, Part::Ground, Part::Dash] {
        assert!(p.find(What::G8(part)).is_none(), "{part:?} is replaced");
    }
}

#[test]
fn check2_look_marks_the_events_of_the_steps_and_starts_again_with_a_new_match() {
    let mut c = Control::new(DEFAULT_SEED);
    let mut look = Look::new();
    // The preview: its press at clock 71 puts BIG in front, the big hit at 96 is blocked.
    while c.preview().map(|p| p.rules().clock()) != Some(97) {
        c.frame(1.0 / 60.0, &[]);
        look.frame(1.0 / 60.0, &c);
    }
    assert_eq!(look.blocked_ago(Unit::Big), Some(0));
    assert_eq!(look.struck_ago(Unit::Big), Some(0));
    assert_eq!(look.tick(), 67);
    for _ in 0..12 {
        c.frame(1.0 / 60.0, &[]);
        look.frame(1.0 / 60.0, &c);
    }
    assert_eq!(look.blocked_ago(Unit::Big), Some(12));
    // The start press ends the preview: the marks start again.
    c.frame(1.0 / 60.0, &[Press::Pointer]);
    look.frame(1.0 / 60.0, &c);
    assert_eq!((look.blocked_ago(Unit::Big), look.struck_ago(Unit::Big)), (None, None));
    // The view clock runs in every phase, with the real time of the frames.
    let t = look.tick();
    look.frame(0.5, &c);
    assert_eq!(look.tick(), t + 30);
}

// ---- Check 3 ----

#[test]
fn check3_over_200_walking_steps_the_feet_move_with_the_ground() {
    // In the words of G19 2.8: over 200 walking steps (480 px of ground) the walk frame goes up
    // by the whole part of 480 / (STEP x s_u), give or take one, and by at most 1 from one step
    // to the next. The ground moves 2.4 px per step as before.
    let mut m = walking(100, Unit::Big, vec![]);
    let look = Look::new();
    let ground = loaded_art().tile_width(Layer::Ground).unwrap();
    for unit in Unit::BOTH {
        assert_eq!(clip(Clip::of(unit, Pose::Walk)).step, 2.4, "STEP of the {unit:?} walk clip");
    }
    let first = unit_pose(&m, Unit::Big, &look).1;
    let mut last = (first, ground_shift(m.distance()), layer_tiles(Layer::Ground, ground, m.distance())[0]);
    let start_px = last.1;
    for _ in 0..200 {
        m.step();
        let now = (unit_pose(&m, Unit::Big, &look).1, ground_shift(m.distance()), layer_tiles(Layer::Ground, ground, m.distance())[0]);
        assert_eq!(unit_pose(&m, Unit::Small, &look), (Pose::Walk, now.0));
        assert!(now.0 == last.0 || now.0 == last.0 + 1, "at most 1 walk frame per step");
        assert!((now.1 - last.1 - 2.4).abs() < 1e-9, "the ground moves 2.4 px per step");
        let moved = (last.2 - now.2).rem_euclid(ground);
        assert!((moved - 2.4).abs() < 1e-9, "the ground tiles move 2.4 px left");
        last = now;
    }
    let walked = last.1 - start_px;
    assert!((walked - 480.0).abs() < 1e-9, "200 steps are 480 px of ground");
    let want = (480.0 / (2.4 * UNIT_SCALE)).floor() as u64;
    let up = last.0 - first;
    assert!(up + 1 >= want && up <= want + 1, "the walk frame goes up by {up}, the whole part of 480 / (2.4 x {UNIT_SCALE}) is {want}");
    println!("check 3 (G19 2.8): 200 steps, {walked:.1} px of ground: walk frame {first} -> {} (up {up}; whole part of 480 / (2.4 x {UNIT_SCALE}) = {want}), at most 1 a step; STEP of both walk clips 2.4", last.0);
}

// ---- Check 4 ----

#[test]
fn check4_hunter_pace_as_numbers() {
    let run = clip(Clip::HunterRun);
    for (front, over_screen, over_ground) in [(Unit::Big, 4.927, 2.527), (Unit::Small, 5.0625, 2.6625)] {
        let per_step = (940.0 - shield_x(front)) / f64::from(VIEW_STEPS);
        for k in 1..=VIEW_STEPS {
            assert!(((hit_left(front, k) - hit_left(front, k - 1)) - per_step).abs() < 1e-9);
        }
        let ground = ground_shift(WALK_MM);
        let over = per_step - ground;
        println!(
            "check 4: {:?} in front: shield {} -> hit {per_step:.4} px per step over the screen, ground {ground}, over the ground {over:.4}, run clip {RUN_PX_PER_STEP}, difference {:.4}",
            front,
            shield_x(front),
            (over - RUN_PX_PER_STEP).abs()
        );
        assert!((per_step - over_screen).abs() < 0.0005 && (over - over_ground).abs() < 0.0005);
        assert!((over - RUN_PX_PER_STEP).abs() <= 0.2);
        for size in [HitSize::Small, HitSize::Medium, HitSize::Big] {
            let s = hunter_scale(size, &run);
            let foot = run.step * s;
            let mut prev = 0u64;
            for e in 0..=89u32 {
                let (c, frame) = hunter_pose(VIEW_STEPS - e, s, &run);
                assert_eq!(c, Clip::HunterRun);
                // The even pace: the planted foot is never a whole frame off 2.5 px per step.
                let gone = frame as f64 * foot;
                assert!(gone <= f64::from(e) * RUN_PX_PER_STEP + 1e-9 && f64::from(e) * RUN_PX_PER_STEP - gone < foot + 1e-9);
                assert!(frame >= prev && (frame - prev) as f64 <= (RUN_PX_PER_STEP / foot).ceil());
                prev = frame;
            }
            assert_eq!(hunter_pose(REACH, s, &run), (Clip::HunterReach, 0));
            assert_eq!(hunter_pose(REACH + 1, s, &run).0, Clip::HunterRun);
        }
    }
}

const REACH: u32 = 6;

// ---- Check 5 ----

#[test]
fn check5_every_layer_covers_the_width_at_every_distance() {
    let art = loaded_art();
    let mut cases = 0;
    for mm in (0..=161_000u64).step_by(60) {
        for layer in Layer::ALL {
            let w = art.tile_width(layer).unwrap();
            let xs = layer_tiles(layer, w, mm);
            assert!(xs[0] <= 0.0 && xs[0] > -w, "{layer:?} at {mm} mm starts at {}", xs[0]);
            assert!(xs.windows(2).all(|p| (p[1] - p[0] - w).abs() < 1e-9), "no gap");
            assert!(xs.last().unwrap() + w >= 960.0, "{layer:?} at {mm} mm reaches 960");
            if layer.moves() == 0.0 {
                assert_eq!(xs, layer_tiles(layer, w, 0), "{layer:?} does not move");
            }
            cases += 1;
        }
    }
    // The board: the plain colour, then the tiles of each layer at its top and height.
    let m = walking(100, Unit::Big, vec![]);
    let p = pictures(&m, &Look::new());
    assert_eq!(p.items[0].draw, Draw::Shape(Shape::Rect { x: 0.0, y: 0.0, w: 960.0, h: 540.0, colour: BACKGROUND }));
    for layer in Layer::ALL {
        for d in p.all(What::Layer(layer)) {
            let Draw::Tile { y, h, .. } = d else { panic!() };
            assert_eq!((*y, *h), (layer.top(), layer.height()));
        }
    }
    println!("check 5: {cases} cases (distances 0 to 161 m in steps of 60 mm, 4 layers): covered, still layers still");
}

// ---- Check 6 ----

#[test]
fn check6_hunter_sizes() {
    let run = clip(Clip::HunterRun);
    let big_cell = clip(Clip::BigStand).cell.1;
    let heights: Vec<f64> = [HitSize::Big, HitSize::Medium, HitSize::Small].map(hunter_height).to_vec();
    println!("check 6 (G19 2.8): hunter heights {heights:?}; BIG cell {big_cell} x s_u {UNIT_SCALE} = {:.1}", big_cell * UNIT_SCALE);
    assert_eq!(heights, vec![185.0, 96.0, 58.0]);
    assert_eq!(big_cell, 111.0);
    // In the words of G19 2.8: the big one is taller than the BIG cell height x s_u.
    assert!(hunter_height(HitSize::Big) > big_cell * UNIT_SCALE);
    // Drawn: the run cell scaled to T; the reach clip at the same scale.
    let m = walking(200, Unit::Big, vec![Hit { clock: 250, size: HitSize::Big }, Hit { clock: 270, size: HitSize::Medium }, Hit { clock: 290, size: HitSize::Small }]);
    let p = pictures(&m, &Look::new());
    for (i, t) in [185.0, 96.0, 58.0].into_iter().enumerate() {
        let s = p.sprite(What::Hunter(i)).unwrap();
        assert!((s.dest.3 - t).abs() < 1e-9, "hunter {i} is {t} px tall");
        let left = hit_left(Unit::Big, [50, 70, 90][i]);
        let sc = t / run.cell.1;
        assert!((s.dest.0 + run.anchor.0 * sc - hunter_x(left, sc, &run)).abs() < 1e-9);
    }
    let reach = clip(Clip::HunterReach);
    let near = walking(200, Unit::Big, vec![Hit { clock: 203, size: HitSize::Big }]);
    let s = *pictures(&near, &Look::new()).sprite(What::Hunter(0)).unwrap();
    let sc = 185.0 / run.cell.1;
    assert_eq!((s.clip, s.frame), (Clip::HunterReach, 0));
    assert!((s.dest.3 - reach.cell.1 * sc).abs() < 1e-9);
}

// ---- Check 7 ----

/// A temporary duplicate of the picture folder (outside the repository) without `missing`.
fn duplicate(case: &str, missing: &[&str]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("frontline_swap_g9_check7_{}_{case}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for entry in std::fs::read_dir(art_dir()).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !missing.contains(&name.as_str()) {
            std::fs::copy(&path, dir.join(&name)).unwrap();
        }
    }
    dir
}

fn starts(dir: &Path) -> (Art, Vec<Pictures>) {
    let loaded = load_art(dir);
    let boards = view_scenes(DEFAULT_SEED)
        .iter()
        .map(|s| picture_board(View::of(&s.control), &s.look, &loaded.art, layout()))
        .collect();
    (loaded.art, boards)
}

#[test]
fn check7_missing_files_fall_back_as_section_1_says() {
    let scenes = view_scenes(DEFAULT_SEED);

    // One unit sheet gone: the whole board is the G8 one.
    let dir = duplicate("sheet", &["big_walk.png"]);
    let (art, boards) = starts(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(art.clips.is_none());
    for (s, p) in scenes.iter().zip(&boards) {
        let g8 = board::board(View::of(&s.control));
        assert!(p.plain, "{}", s.name);
        assert_eq!(p.items.len(), g8.items.len());
        for (a, b) in p.items.iter().zip(&g8.items) {
            assert_eq!((a.what, &a.draw), (What::G8(b.part), &Draw::Shape(b.shape.clone())), "{}", s.name);
        }
    }

    // One data file gone: the same.
    let dir = duplicate("data", &["hunter_reach.txt"]);
    let (art, boards) = starts(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(art.clips.is_none() && boards.iter().all(|p| p.plain));

    // One layer gone: the other three and all clips.
    let dir = duplicate("layer", &["bg8_glow.png"]);
    let (art, boards) = starts(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(art.clips.is_some() && art.lit());
    for p in &boards {
        assert!(!p.plain);
        assert!(p.find(What::Layer(Layer::Glow)).is_none());
        for layer in [Layer::Wall, Layer::Ground, Layer::Crease] {
            assert!(p.find(What::Layer(layer)).is_some());
        }
        assert!(p.find(What::Unit(Unit::Big)).is_some() && p.find(What::Unit(Unit::Small)).is_some());
        assert!(p.find(What::Halo(Owner::Unit(Unit::Big))).is_some());
        assert!(p.find(What::G8(Part::Ground)).is_none());
        assert_eq!(p.items[0].draw, Draw::Shape(Shape::Rect { x: 0.0, y: 0.0, w: 960.0, h: 540.0, colour: BACKGROUND }));
    }

    // All layers gone: the G8 background and ground with the clips, without the warm colour,
    // halo, ground shade, outline and number plate.
    let dir = duplicate("layers", &["bg8_wall.png", "bg8_glow.png", "bg8_ground_m.png", "bg8_crease.png"]);
    let (art, boards) = starts(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(art.clips.is_some() && !art.lit());
    let mut hunters = 0;
    for (s, p) in scenes.iter().zip(&boards) {
        let g8 = board::board(View::of(&s.control));
        let first: Vec<&Draw> = p.items.iter().take_while(|i| matches!(i.what, What::G8(Part::Background | Part::Ground | Part::Dash))).map(|i| &i.draw).collect();
        let g8_first: Vec<Draw> = g8.items.iter().take_while(|i| matches!(i.part, Part::Background | Part::Ground | Part::Dash)).map(|i| Draw::Shape(i.shape.clone())).collect();
        assert_eq!(first, g8_first.iter().collect::<Vec<_>>(), "{}", s.name);
        for item in &p.items {
            assert!(!matches!(item.what, What::Layer(_) | What::Halo(_) | What::Shade(_) | What::Outline(_) | What::DamagePlate(_)), "{} {:?}", s.name, item.what);
            if let Draw::Sprite(sp) = &item.draw {
                assert!(sp.colour == WHITE || sp.colour == STRUCK, "no warm colour");
            }
            if matches!(item.what, What::Hunter(_)) {
                hunters += 1;
            }
        }
        assert!(p.find(What::Unit(Unit::Big)).is_some());
    }
    assert!(hunters > 0);
    for case in ["sheet", "data", "layer", "layers"] {
        assert!(!std::env::temp_dir().join(format!("frontline_swap_g9_check7_{}_{case}", std::process::id())).exists());
    }
    println!("check 7: sheet gone -> G8 board in {} scenes; data file gone -> G8 board; glow gone -> 3 layers and 12 clips; all layers gone -> G8 ground with clips, no outline or plate ({hunters} hunters drawn)", boards.len());
}

// ---- Check 8 (the parts without a window) ----

#[test]
fn check8_scenes_and_what_must_lie_inside() {
    let scenes = view_scenes(DEFAULT_SEED);
    let names: Vec<&str> = scenes.iter().map(|s| s.name.as_str()).collect();
    println!("check 8: scenes {names:?}");
    for want in ["ready_after_one_match", "preview_clock_35", "preview_clock_71", "preview_clock_100", "walking_clock_60", "walking_clock_1500", "crossing_half_way", "blocked_hit_12_ticks", "unit_down_l_100", "over"] {
        assert!(names.contains(&want), "{want}");
    }
    assert!(names.contains(&"hits_all_sizes") || ["hit_small", "hit_medium", "hit_big"].iter().all(|n| names.contains(n)));
    for s in &scenes {
        let p = picture_board(View::of(&s.control), &s.look, loaded_art(), layout());
        assert!(outside_pictures(layout(), &p).is_empty(), "{}: {:?}", s.name, outside_pictures(layout(), &p));
        let m = View::of(&s.control).m;
        match s.name.as_str() {
            "blocked_hit_12_ticks" => assert!(Unit::BOTH.iter().any(|&u| s.look.blocked_ago(u) == Some(12) && p.find(What::BlockRing(u)).is_some())),
            "unit_down_l_100" => assert!(Unit::BOTH.iter().any(|&u| m.down_time(u) == 100)),
            "crossing_half_way" => assert_eq!(m.crossing(), 9),
            _ => {}
        }
        // Every character drawn is in the one plan.
        for item in &p.items {
            if let Draw::Shape(t @ Shape::Text { .. }) = &item.draw {
                assert!(board::text_quads(layout(), t).unwrap().2.is_empty(), "{}: {t:?}", s.name);
            }
        }
    }
    let plan = view_plan();
    println!("check 8: one plan {:?}", plan.iter().map(|(s, c)| format!("{s}:{}", c.iter().collect::<String>())).collect::<Vec<_>>());
    assert_eq!(plan.iter().map(|(s, _)| *s).collect::<Vec<_>>(), vec![24, 30]);
}

// ---- Check 9 ----

fn reference_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("data").join("frontline_swap_autoplay.txt")
}

/// A match of an autoplayer played as G7 `play` plays it (the start press, then before each
/// step the player's press), with the drawn places, the view clock and the picture board drawn
/// beside it after every step.
fn play_drawn(seed: u64, player: Autoplayer) -> (Match, u64) {
    let mut m = Match::new(seed);
    let mut places = Places::at_rest(m.front());
    let mut look = Look::new();
    let mut drawn = picture_board(View { m: &m, places, preview_steps: None }, &look, loaded_art(), layout()).items.len() as u64;
    m.press();
    while m.phase() != Phase::Over {
        if player.presses(&m) {
            m.press();
        }
        let crossing = m.crossing() > 0;
        m.step();
        places.follow(m.front(), crossing);
        look.watch(1.0 / 60.0, &m, (None, 0));
        drawn += picture_board(View { m: &m, places, preview_steps: None }, &look, loaded_art(), layout()).items.len() as u64;
    }
    assert_eq!(m.clock(), MATCH_STEPS);
    (m, drawn)
}

#[test]
fn check9_the_g7_reference_lines_with_the_drawing_beside_the_autoplayers() {
    let _ = (loaded_art(), layout());
    let lines: Vec<(String, u64)> = std::thread::scope(|scope| {
        let handles: Vec<_> = ALL
            .iter()
            .map(|&player| {
                scope.spawn(move || {
                    let mut out = String::new();
                    let mut drawn = 0;
                    for seed in [DEFAULT_SEED, 4242] {
                        let (m, d) = play_drawn(seed, player);
                        drawn += d;
                        let c = m.counts();
                        out.push_str(&format!(
                            "seed={seed} player={} mm={} swaps={} wasted={} falls={} blocked={} fix={}\n",
                            player.name(),
                            m.distance(),
                            c.swaps,
                            c.wasted,
                            m.falls().len(),
                            c.blocked,
                            fix_line(&m).code()
                        ));
                    }
                    let (mut mm, mut min, mut max) = (0u64, u64::MAX, 0u64);
                    let (mut swaps, mut wasted, mut falls, mut blocked) = (0u64, 0u64, 0u64, 0u64);
                    let mut big = [0u64; 2];
                    for seed in 1..=500u64 {
                        let (m, d) = play_drawn(seed, player);
                        drawn += d;
                        let c = m.counts();
                        mm += m.distance();
                        min = min.min(m.distance());
                        max = max.max(m.distance());
                        swaps += u64::from(c.swaps);
                        wasted += u64::from(c.wasted);
                        falls += m.falls().len() as u64;
                        blocked += u64::from(c.blocked);
                        big[0] += u64::from(c.big_taken[0]);
                        big[1] += u64::from(c.big_taken[1]);
                    }
                    let total = format!(
                        "seeds=1..500 player={} mm={mm} min={min} max={max} swaps={swaps} wasted={wasted} falls={falls} blocked={blocked} bigtaken={}:{}\n",
                        player.name(),
                        big[0],
                        big[1]
                    );
                    ((out, total), drawn)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("a player thread")).map(|((a, b), d)| (a + "\x00" + &b, d)).collect()
    });
    let (mut matches, mut totals, mut drawn) = (String::new(), String::new(), 0u64);
    for (both, d) in &lines {
        let (a, b) = both.split_once('\x00').unwrap();
        matches.push_str(a);
        totals.push_str(b);
        drawn += d;
    }
    // Lines 1 to 10 come seed by seed, each with the five players.
    let mut by_seed = String::new();
    for seed in [DEFAULT_SEED, 4242] {
        for line in matches.lines().filter(|l| l.starts_with(&format!("seed={seed} "))) {
            by_seed.push_str(line);
            by_seed.push('\n');
        }
    }
    let built = by_seed + &totals;
    let file = std::fs::read_to_string(reference_path()).expect("the G7 reference file");
    println!("check 9: {} matches played as G7 play plays them, with the picture board drawn after every step ({drawn} items drawn); the 15 lines equal the G7 reference file: {}", 5 * 502, built == file);
    assert_eq!(built, file);
}

// ---- G19 (docs/spec/G19_frontline_swap_polish.md) 2.7 and 2.8 ----

#[test]
fn g19_2_8_the_height_share_of_each_unit_at_s_u() {
    assert!((UNIT_SCALE - UNIT_SCALE_NUM as f64 / UNIT_SCALE_DEN as f64).abs() < 1e-12);
    let loaded = load_art(&art_dir());
    let opaque = Opaque::of(&loaded).expect("all clips loaded");
    let shares = height_shares(&opaque);
    for s in &shares {
        println!(
            "G19 2.8 with G38 F1: {} at s_u {UNIT_SCALE}: lowest non-transparent height of its walk and stand frames {:.1} px ({:?} frame {}), at least {} px",
            s.unit.name(),
            s.lowest,
            s.clip,
            s.frame,
            s.least
        );
        assert!(s.lowest >= s.least, "{:?}", s);
    }
    assert_eq!(shares.iter().map(|s| s.least).collect::<Vec<_>>(), vec![126.0, 84.0]);
    // The big hunter stays taller than BIG as drawn: taller than the BIG cell height x s_u and
    // than every BIG frame.
    let big_cell = clip(Clip::BigStand).cell.1;
    let tallest_big = [Clip::BigStand, Clip::BigWalk, Clip::BigHit, Clip::BigBrace, Clip::BigFall]
        .iter()
        .flat_map(|c| opaque.frames[c.index()].iter().flatten().map(|b| (b.3 - b.1) * UNIT_SCALE))
        .fold(0.0, f64::max);
    println!("G19 2.8: the big hunter {} px; the BIG cell height x s_u {:.1} px; the tallest BIG frame as drawn {tallest_big:.1} px", hunter_height(HitSize::Big), big_cell * UNIT_SCALE);
    assert!(hunter_height(HitSize::Big) > big_cell * UNIT_SCALE && hunter_height(HitSize::Big) > tallest_big);
}

#[test]
fn g19_2_8_every_unit_clip_at_s_u_with_its_feet_on_the_ground_halo_and_shade() {
    let look = Look::given(1000, [None; 2], [None; 2]);
    let mut seen = Vec::new();
    let mut check = |m: &Match, look: &Look| {
        let p = pictures(m, look);
        for unit in Unit::BOTH {
            let s = unit_sprite(&p, unit);
            let d = clip(s.clip);
            assert!((s.dest.2 - d.cell.0 * UNIT_SCALE).abs() < 1e-9 && (s.dest.3 - d.cell.1 * UNIT_SCALE).abs() < 1e-9, "{:?} at s_u", s.clip);
            let (x, y) = ground_point(&s);
            assert!((x - Places::at_rest(m.front()).x(unit)).abs() < 1e-9 && (y - 440.0).abs() < 1e-9, "{:?}: feet on the ground line", s.clip);
            let stands = m.stands(unit);
            let (bw, bh) = block_size(unit);
            let t = if stands { bh * UNIT_SCALE + 6.0 } else { 0.6 * bw * UNIT_SCALE };
            assert_eq!(unit_halo_t(unit, stands), t);
            let Some(Draw::Halo { rx, ry, y: hy, .. }) = p.find(What::Halo(Owner::Unit(unit))) else { panic!("halo") };
            assert!((rx - (0.42 * t + 4.0)).abs() < 1e-9 && (ry - (0.55 * t + 4.0)).abs() < 1e-9 && (hy - (440.0 - 0.45 * t)).abs() < 1e-9);
            // The ground shade keeps the block width.
            let w = if stands { 0.55 * bw } else { 0.6 * bh };
            assert_eq!(unit_shade_w(unit, stands), w);
            let Some(Draw::Ellipse { rx, .. }) = p.find(What::Shade(Owner::Unit(unit))) else { panic!("shade") };
            assert!((rx - w).abs() < 1e-9);
            if !seen.contains(&s.clip) {
                seen.push(s.clip);
            }
        }
    };
    // Walking, standing (a crossing), struck, braced, down.
    let mut m = walking(200, Unit::Big, vec![]);
    check(&m, &look);
    m.press();
    m.step();
    check(&m, &look);
    let m = walking(200, Unit::Big, vec![]);
    check(&m, &Look::given(100, [Some(95), Some(95)], [None; 2]));
    check(&m, &Look::given(100, [Some(80), Some(80)], [Some(80), Some(80)]));
    let mut down = Match::by_hand(HandSetUp { seed: 1, clock: 100, front: Unit::Big, hp: [10, 10], hits: vec![Hit { clock: 100, size: HitSize::Big }] });
    down.step();
    assert!(!down.stands(Unit::Big));
    check(&down, &look);
    println!("G19 2.8: clips drawn at s_u {UNIT_SCALE} with their feet on the ground line: {seen:?}; halo T = block height x s_u + 6 (down 0.6 x block width x s_u); ground shade with the block width");
    assert!(seen.len() >= 8, "{seen:?}");
}

// ---- G26 (docs/spec/G26_frontline_swap_screen.md) 2.1, in place of the checks of G19 2.7 ----

#[test]
fn g26_2_1_every_layer_is_drawn_with_the_colours_of_its_file_and_the_wall_from_y_0() {
    let loaded = load_art(&art_dir());
    for (layer, image) in Layer::ALL.iter().zip(&loaded.layer_images) {
        let image = image.as_ref().expect("layer loaded");
        let bytes = std::fs::read(art_dir().join(layer.file())).unwrap();
        let file = macroquad::texture::Image::from_file_with_format(&bytes, Some(macroquad::prelude::ImageFormat::Png)).unwrap();
        assert!(image.bytes == file.bytes, "{}: as in the file, no factor", layer.file());
        println!("G26 2.1: {} {} x {}: loaded as in the file; top {}, {} px high", layer.file(), file.width, file.height, layer.top(), layer.height());
    }
    assert_eq!((Layer::Wall.top(), Layer::Wall.height()), (0.0, 440.0), "the wall from y 0, 440 px high");
    // The other three layers keep their places of G9 section 3.
    for (layer, top, height) in [(Layer::Glow, 404.0, 32.0), (Layer::Ground, 440.0, 100.0), (Layer::Crease, 433.0, 14.0)] {
        assert_eq!((layer.top(), layer.height()), (top, height), "{layer:?}");
    }
}

/// The background alone put together without a window, as the window draws it: the items of
/// `background_pictures` at a distance (the plain colour, then the tiles of each layer with the
/// places, sizes, order and offsets of the game), each tile sampled from its picture as loaded
/// with linear filtering (the textures of the window use `FilterMode::Linear`) and laid over
/// with its alpha. RGBA bytes, 960 x 540, top row first.
fn background_put_together(loaded: &frontline_swap::board::view::Loaded, mm: u64) -> Vec<u8> {
    let (w, h) = (960usize, 540usize);
    let mut px = vec![[0.0f64; 3]; w * h];
    for item in background_pictures(&loaded.art, mm).items {
        match item.draw {
            Draw::Shape(Shape::Rect { x, y, w: rw, h: rh, colour }) => {
                for yy in 0..h {
                    for xx in 0..w {
                        let (cx, cy) = (xx as f64 + 0.5, yy as f64 + 0.5);
                        if cx >= x && cx < x + rw && cy >= y && cy < y + rh {
                            px[yy * w + xx] = [f64::from(colour[0]), f64::from(colour[1]), f64::from(colour[2])];
                        }
                    }
                }
            }
            Draw::Tile { layer, x, y, w: tw, h: th } => {
                let image = loaded.layer_images[layer.index()].as_ref().expect("layer loaded");
                let (iw, ih) = (usize::from(image.width), usize::from(image.height));
                let texel = |tx: usize, ty: usize| {
                    let i = (ty * iw + tx) * 4;
                    [0, 1, 2, 3].map(|k| f64::from(image.bytes[i + k]))
                };
                for yy in 0..h {
                    let cy = yy as f64 + 0.5;
                    if cy < y || cy >= y + th {
                        continue;
                    }
                    let v = ((cy - y) / th * ih as f64 - 0.5).clamp(0.0, (ih - 1) as f64);
                    let (v0, fv) = (v.floor() as usize, v - v.floor());
                    let v1 = (v0 + 1).min(ih - 1);
                    for xx in 0..w {
                        let cx = xx as f64 + 0.5;
                        if cx < x || cx >= x + tw {
                            continue;
                        }
                        let u = ((cx - x) / tw * iw as f64 - 0.5).clamp(0.0, (iw - 1) as f64);
                        let (u0, fu) = (u.floor() as usize, u - u.floor());
                        let u1 = (u0 + 1).min(iw - 1);
                        let (a, b, c, d) = (texel(u0, v0), texel(u1, v0), texel(u0, v1), texel(u1, v1));
                        let s: [f64; 4] = std::array::from_fn(|k| (a[k] * (1.0 - fu) + b[k] * fu) * (1.0 - fv) + (c[k] * (1.0 - fu) + d[k] * fu) * fv);
                        let alpha = s[3] / 255.0;
                        let p = &mut px[yy * w + xx];
                        for k in 0..3 {
                            p[k] = s[k] * alpha + p[k] * (1.0 - alpha);
                        }
                    }
                }
            }
            other => panic!("the background alone has only the plain colour and tiles: {other:?}"),
        }
    }
    px.iter().flat_map(|p| [p[0].round() as u8, p[1].round() as u8, p[2].round() as u8, 255]).collect()
}

#[test]
fn g26_2_1_the_background_alone_has_no_join_and_no_row_of_the_plain_colour() {
    let loaded = load_art(&art_dir());
    assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
    let distances = background_check_distances(&loaded.art);
    assert_eq!(distances.len(), 5);
    // The background of the board is the same, item for item.
    let m = walking(100, Unit::Big, vec![]);
    let board = pictures(&m, &Look::new());
    let alone = background_pictures(&loaded.art, m.distance()).items;
    assert_eq!(board.items[..alone.len()], alone[..], "the board starts with the background alone");
    assert!(!matches!(board.items[alone.len()].what, What::Layer(_)));
    let mut worst: Option<(u64, BackgroundMeasure)> = None;
    for &mm in &distances {
        let rgba = background_put_together(&loaded, mm);
        let measure = BackgroundMeasure::of(&rgba, 960);
        println!("G26 2.1 (test, put together without a window) at {mm} mm: {}", measure.line());
        assert!(measure.ok(), "{mm} mm: {}", measure.line());
        if worst.as_ref().is_none_or(|(_, w)| measure.largest_step > w.largest_step) {
            worst = Some((mm, measure));
        }
    }
    let (mm, w) = worst.unwrap();
    println!("G26 2.1 (test): distances {distances:?} mm; the largest difference of two rows {:.2} at {mm} mm (rows {} and {})", w.largest_step, w.step_row, w.step_row + 1);
}

#[test]
fn g26_2_1_the_measurements_see_a_join_a_dark_wall_and_a_row_of_the_plain_colour() {
    // A picture that fails each limit once, so that the checks can fail.
    let (w, h) = (960usize, 540usize);
    let grey = |g: u8| [g, g, g, 255];
    let picture = |row: &dyn Fn(usize) -> [u8; 4]| -> Vec<u8> { (0..h).flat_map(|y| (0..w).flat_map(move |_| row(y))).collect() };
    let good = picture(&|_| grey(80));
    assert!(BackgroundMeasure::of(&good, w).ok());
    let join = picture(&|y| grey(if y < 200 { 80 } else { 84 }));
    assert_eq!((BackgroundMeasure::of(&join, w).largest_step, BackgroundMeasure::of(&join, w).step_row), (4.0, 199));
    assert!(!BackgroundMeasure::of(&join, w).ok());
    let dark = picture(&|_| grey(49));
    assert!(!BackgroundMeasure::of(&dark, w).ok());
    let plain = picture(&|y| if y < 100 { BACKGROUND } else { grey(80) });
    assert_eq!(BackgroundMeasure::of(&plain, w).plain_rows, 100);
}

#[test]
fn check9_the_drawing_leaves_the_rules_state_as_it_was() {
    for s in view_scenes(DEFAULT_SEED) {
        let before = s.control.clone();
        let _ = picture_board(View::of(&s.control), &s.look, loaded_art(), layout());
        assert_eq!(format!("{:?}", before), format!("{:?}", s.control), "{}", s.name);
    }
    let _ = (block_size(Unit::Big), frame_of(Pose::Stand, 0, &clip(Clip::BigStand)));
}
