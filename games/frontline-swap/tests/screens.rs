//! Checks 6, 8 and the pure part of check 9 of docs/spec/G10a_frontline_swap_words_sound.md
//! (section 8): pop-up words and the sign, the moment `res_again` shows, and the screens of the
//! picture check in both word sets (every text inside 960 x 540, no two result lines touching).
//! Also the places of the start screens and the words of a match (sections 4 and 5).

use std::sync::OnceLock;

use frontline_swap::board::screen::{labels, screen, sign_box, touching_result_lines, word_scenes, Talk, SIGN_YELLOW, YELLOW};
use frontline_swap::board::view::{art_dir, load_art, outside_pictures, Art, Draw, Look, Pictures, What};
use frontline_swap::board::words::{word_glyph_sheets, Label, Lang, Words};
use frontline_swap::board::{autoplay_frame, Shape};
use frontline_swap::control::{Control, Press};
use frontline_swap::{Autoplayer, HandSetUp, Hit, HitSize, Match, Phase, Unit, DEFAULT_SEED};
use glyph_sheet::Layout;

fn layout() -> &'static Layout {
    static LAYOUT: OnceLock<Layout> = OnceLock::new();
    LAYOUT.get_or_init(|| word_glyph_sheets().layout)
}

fn art() -> &'static Art {
    static ART: OnceLock<Art> = OnceLock::new();
    ART.get_or_init(|| {
        let loaded = load_art(&art_dir());
        assert!(loaded.problems.is_empty(), "every file loads: {:?}", loaded.problems);
        loaded.art
    })
}

fn label<'a>(p: &'a Pictures, key: &str) -> Option<&'a Label> {
    labels(p).into_iter().find(|l| l.key == key)
}

fn keys(p: &Pictures) -> Vec<&'static str> {
    labels(p).iter().map(|l| l.key).collect()
}

/// The pop-up words a match makes when it is pressed (`press` true) and stepped through `steps`.
fn pops_of(set_up: HandSetUp, press: bool, steps: u32) -> Vec<(&'static str, Option<Unit>)> {
    let mut m = Match::by_hand(set_up);
    let mut talk = Talk::new();
    let mut tick = 0;
    talk.watch(tick, &m, (None, 0), true);
    if press {
        m.press();
    }
    for _ in 0..steps {
        m.step();
        tick += 1;
        talk.watch(tick, &m, (None, 0), true);
    }
    talk.shown().iter().map(|(p, _)| (p.key, p.unit)).collect()
}

#[test]
fn check6_one_hit_in_a_crossing_makes_one_pop_both() {
    let hits = vec![Hit { clock: 305, size: HitSize::Medium }];
    let pops = pops_of(HandSetUp { seed: 1, clock: 300, front: Unit::Big, hp: [1200, 800], hits }, true, 8);
    assert_eq!(pops, vec![("pop_both", None)]);
    println!("check 6: one medium hit in a crossing strikes both units and makes {pops:?}");
}

#[test]
fn check6_both_units_falling_to_one_hit_give_both_then_two_falls_big_first() {
    let hits = vec![Hit { clock: 305, size: HitSize::Big }];
    let pops = pops_of(HandSetUp { seed: 1, clock: 300, front: Unit::Small, hp: [300, 300], hits }, true, 8);
    assert_eq!(pops, vec![("pop_both", None), ("pop_fell", Some(Unit::Big)), ("pop_fell", Some(Unit::Small))]);
    println!("check 6: one big hit in a crossing fells both units: {pops:?}");
}

#[test]
fn check6_the_pop_up_words_fade_over_their_last_second() {
    let hits = vec![Hit { clock: 305, size: HitSize::Big }];
    let mut m = Match::by_hand(HandSetUp { seed: 1, clock: 300, front: Unit::Small, hp: [300, 300], hits });
    m.press();
    let mut talk = Talk::new();
    let mut tick = 0;
    while m.clock() < 306 {
        m.step();
        tick += 1;
        talk.watch(tick, &m, (None, 0), true);
    }
    let shown = talk.shown();
    assert_eq!(shown.len(), 3);
    assert!(shown.iter().all(|(_, a)| (*a - 1.0).abs() < 1e-12), "opaque at first");
    // 1.2 s later pop_both is gone; the falls fade over their last second.
    talk.watch(tick + 72, &m, (None, 0), true);
    let later = talk.shown();
    assert_eq!(later.iter().map(|(p, _)| p.key).collect::<Vec<_>>(), ["pop_fell", "pop_fell"]);
    assert!((later[0].1 - 18.0 / 60.0).abs() < 1e-12);
    talk.watch(tick + 90, &m, (None, 0), true);
    assert!(talk.shown().is_empty());
}

#[test]
fn check6_a_mash_match_never_has_a_pop_up_word_outside_the_screen() {
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let mut c = Control::new(DEFAULT_SEED);
        let (mut look, mut talk) = (Look::new(), Talk::new());
        let (mut most, mut frames_with, mut seen, mut board_outside) = (0, 0, std::collections::BTreeSet::new(), 0);
        while c.real().phase() != Phase::Over {
            autoplay_frame(&mut c, Autoplayer::Mash);
            look.frame(1.0 / 60.0, &c);
            talk.frame(&look, &c);
            let shown = talk.shown();
            if shown.is_empty() && talk.wasted_shown().is_none() {
                continue;
            }
            frames_with += 1;
            most = most.max(shown.len());
            let p = screen(&c, &look, &talk, art(), layout(), &w);
            for l in labels(&p).into_iter().filter(|l| l.key.starts_with("pop_")) {
                seen.insert(l.key);
                let b = l.glyph_box(layout()).unwrap();
                assert!(b.0 >= 0.0 && b.1 >= 0.0 && b.0 + b.2 <= 960.0 && b.1 + b.3 <= 540.0, "{lang:?} {}: {b:?}", l.key);
            }
            let outside = outside_pictures(layout(), &p);
            let words_outside: Vec<_> = outside.iter().filter(|(w, _)| matches!(w, What::Word(_) | What::WordBox(_))).collect();
            assert!(words_outside.is_empty(), "{lang:?}: {words_outside:?}");
            // The board of G8 and G9 is not part of this check: the damage number of a hit
            // that has just come into view at the right edge can reach past x 960.
            board_outside += usize::from(!outside.is_empty());
        }
        println!(
            "check 6: {lang:?} Mash match of seed {DEFAULT_SEED}: {frames_with} frames with pop-up words, at most {most} at once, words {seen:?}, all words inside 960x540 (frames in which a damage number of the G8 board reaches past the edge: {board_outside})"
        );
    }
}

#[test]
fn check6_the_sign_shows_for_a_blocked_big_hit_and_moves_beside_the_preview_tag() {
    let w = Words::of(Lang::English);
    // The preview blocks its big hit: the sign shows with its top at y 34, right of the tag.
    let mut c = Control::new(DEFAULT_SEED);
    let (mut look, mut talk) = (Look::new(), Talk::new());
    let mut found = None;
    for _ in 0..300 {
        c.frame(1.0 / 60.0, &[]);
        look.frame(1.0 / 60.0, &c);
        talk.frame(&look, &c);
        if Unit::BOTH.iter().any(|&u| look.blocked_ago(u) == Some(6)) {
            found = Some(screen(&c, &look, &talk, art(), layout(), &w));
            break;
        }
    }
    let p = found.expect("the preview blocks its big hit");
    let boxes: Vec<&Shape> = p
        .items
        .iter()
        .filter(|i| i.what == What::WordBox("sign_took"))
        .filter_map(|i| if let Draw::Shape(s) = &i.draw { Some(s) } else { None })
        .collect();
    let Shape::Rect { x, y, w: bw, h, .. } = *boxes[0] else { panic!() };
    let tag = p.items.iter().find(|i| i.what == What::WordBox("tag_preview")).unwrap();
    let Draw::Shape(Shape::Rect { x: tx, w: tw, .. }) = tag.draw else { panic!() };
    assert_eq!((y, h), (34.0, 104.0));
    assert!(x >= tx + tw + 16.0 - 1e-9 && x + bw <= 960.0);
    let sign = label(&p, "sign_took").unwrap();
    assert_eq!(sign.text, "BIG TOOK IT!");
    assert_eq!(sign.colour, SIGN_YELLOW);
    assert_eq!(sign.baseline, 34.0 + 80.0);
    // In a match the box is centred with its top at y 118.
    assert_eq!(sign_box(300.0, None), (480.0 - 174.0, 118.0, 348.0, 104.0));
    println!("check 6: the sign of the preview's blocked big hit: box x {x:.1}..{:.1}, y 34..138 (the tag ends at {:.1})", x + bw, tx + tw);
}

#[test]
fn check4_the_blocked_big_hit_of_the_preview_is_taken_by_big() {
    // Every loop of the preview, as the game opens: its blocked big hits and who takes them.
    let mut c = Control::new(DEFAULT_SEED);
    let mut takers = Vec::new();
    let mut loops_seen = 0;
    while loops_seen < 3 {
        let p = c.preview().expect("the preview runs until a press");
        let (loop_now, seen) = (p.loops(), p.rules().log().len());
        c.frame(1.0 / 60.0, &[]);
        let p = c.preview().unwrap();
        if p.loops() != loop_now {
            loops_seen += 1;
            continue;
        }
        for (_, e) in &p.rules().log()[seen..] {
            if let frontline_swap::Event::Blocked { unit, .. } = e {
                takers.push(*unit);
            }
        }
    }
    assert_eq!(takers, vec![Unit::Big; 3], "one blocked big hit per loop, taken by BIG");
    println!("check 4: the blocked big hit of the preview is taken by BIG in each of 3 loops: {takers:?}");
}

#[test]
fn check8_res_again_shows_exactly_when_a_press_counts() {
    let w = Words::of(Lang::English);
    let mut c = Control::new(DEFAULT_SEED);
    while c.real().phase() != Phase::Over {
        autoplay_frame(&mut c, Autoplayer::Planner);
    }
    let (look, talk) = (Look::new(), Talk::new());
    let shows = |c: &Control| label(&screen(c, &look, &talk, art(), layout(), &w), "res_again").is_some();
    assert!(!shows(&c), "at the end");
    c.frame(1.4, &[]);
    assert!(!shows(&c), "1.4 s: not shown");
    let mut press = c.clone();
    assert_eq!(press.frame(0.0, &[Press::Space]).ignored, 1, "1.4 s: a press does nothing");
    c.frame(0.1, &[]);
    assert!(shows(&c), "1.5 s: shown");
    let mut press = c.clone();
    assert_eq!(press.frame(0.0, &[Press::Space]).replays, 1, "1.5 s: a press counts");
    let again = label(&screen(&c, &look, &talk, art(), layout(), &w), "res_again").unwrap().text.clone();
    assert_eq!(again, format!("press to go again - same seed {DEFAULT_SEED}"));
    println!("check 8: res_again is not drawn at 1.4 s (a press is ignored) and is drawn at 1.5 s (a press counts): {again:?}");
}

#[test]
fn check9_every_scene_in_both_word_sets_has_its_texts_inside_and_no_result_lines_touch() {
    let scenes = word_scenes(DEFAULT_SEED);
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let mut words = 0;
        for s in &scenes {
            let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
            assert!(outside_pictures(layout(), &p).is_empty(), "{lang:?} {}: {:?}", s.name, outside_pictures(layout(), &p));
            assert!(touching_result_lines(layout(), &p).is_empty(), "{lang:?} {}: {:?}", s.name, touching_result_lines(layout(), &p));
            for l in labels(&p) {
                assert!(l.quads(layout()).1.is_empty(), "{lang:?} {}: {} has glyphs outside the plan", s.name, l.key);
            }
            words += labels(&p).len();
            let k = keys(&p);
            match s.name.as_str() {
                n if n.starts_with("preview_clock_") => {
                    for key in ["tag_preview", "band_start", "btn_swap", "btn_hint"] {
                        assert!(k.contains(&key), "{n}: {key}");
                    }
                    assert!(!k.iter().any(|k| k.starts_with("hud_") || k.starts_with("pop_")), "{n}: no hud_ or pop-up words");
                }
                "ready_after_one_match" => {
                    for key in ["start_1", "start_2", "start_line", "hud_distance"] {
                        assert!(k.contains(&key), "start band: {key}");
                    }
                }
                "blocked_hit_12_ticks" => assert!(k.contains(&"sign_took")),
                "unit_down_l_100" => assert!(k.contains(&"unit_down")),
                n if n.starts_with("walking_pop_") => assert!(k.iter().any(|key| *key == &n["walking_".len()..]), "{n}"),
                n if n.starts_with("result_") => {
                    for key in ["res_title", "res_distance", "fall_line", "next_line", "res_counts", "res_again"] {
                        assert!(k.contains(&key), "{n}: {key}");
                    }
                }
                _ => {}
            }
        }
        println!(
            "check 9 (pure part): {lang:?}: {} scenes, {words} lines of words, every text inside 960x540, no two lines of a result screen touch",
            scenes.len()
        );
    }
    let names: Vec<&str> = scenes.iter().map(|s| s.name.as_str()).collect();
    for n in ["walking_pop_both", "walking_pop_fell", "walking_pop_back", "walking_pop_wasted", "result_crossing", "result_other", "result_nobody", "result_none"] {
        assert!(names.contains(&n), "{n}");
    }
    println!("check 9 (pure part): scenes {names:?}");
}

#[test]
fn section4_the_preview_and_the_start_band_are_placed_as_the_spec_says() {
    let w = Words::of(Lang::English);
    let mut c = Control::new(DEFAULT_SEED);
    let (mut look, mut talk) = (Look::new(), Talk::new());
    for _ in 0..40 {
        c.frame(1.0 / 60.0, &[]);
        look.frame(1.0 / 60.0, &c);
        talk.frame(&look, &c);
    }
    let p = screen(&c, &look, &talk, art(), layout(), &w);
    let tag = label(&p, "tag_preview").unwrap();
    assert_eq!((tag.x, tag.baseline, tag.size, tag.colour), (34.0, 54.0, 30.0, YELLOW));
    let band = label(&p, "band_start").unwrap();
    assert_eq!((band.x, band.baseline, band.size, band.centred), (480.0, 222.0, 44.0, true));
    let frame = p.items.iter().find(|i| i.what == What::WordBox("preview_frame")).unwrap();
    assert_eq!(frame.draw, Draw::Shape(Shape::Edge { x: 6.0, y: 6.0, w: 948.0, h: 528.0, thickness: 4.0, colour: [255, 217, 51, 191] }));

    // The start band from the second match on: a Korean start_1 is 38 px.
    let ready = word_scenes(DEFAULT_SEED).into_iter().find(|s| s.name == "ready_after_one_match").unwrap();
    for (lang, size) in [(Lang::English, 34.0), (Lang::Korean, 38.0)] {
        let p = screen(&ready.control, &ready.look, &ready.talk, art(), layout(), &Words::of(lang));
        let l = label(&p, "start_1").unwrap();
        assert_eq!((l.baseline, l.size), (120.0, size));
        assert_eq!(label(&p, "start_2").unwrap().baseline, 160.0);
        assert_eq!(label(&p, "start_line").unwrap().baseline, 200.0);
        let pen = l.pen_x(layout());
        println!("section 4.2: {lang:?} start_1 at {size} px: {:.1} px wide, from x {pen:.1}", l.width(layout()));
    }
}

#[test]
fn section5_words_of_a_match_name_tags_and_distance_in_each_set() {
    let scenes = word_scenes(DEFAULT_SEED);
    let w60 = scenes.iter().find(|s| s.name == "walking_clock_60").unwrap();
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let p = screen(&w60.control, &w60.look, &w60.talk, art(), layout(), &w);
        let d = label(&p, "hud_distance").unwrap();
        assert_eq!((d.x, d.baseline, d.size), (24.0, 36.0, 30.0));
        assert!(p.find(What::G8(frontline_swap::board::Part::Distance)).is_none(), "the words take the place of the bare number");
        let wasted = label(&p, "hud_wasted").unwrap();
        assert_eq!((wasted.x, wasted.baseline, wasted.size), (24.0, 522.0, 28.0));
        for unit in Unit::BOTH {
            let Some(Draw::Label(tag)) = p.find(What::Tag(unit)) else { panic!("{lang:?}: tag of {unit:?}") };
            assert_eq!(tag.text, w.unit(unit));
            let Some(Draw::Shape(Shape::Rect { w: pw, .. })) = p.find(What::TagPlate(unit)) else { panic!() };
            assert!((pw - (tag.width(layout()) + 10.0)).abs() < 1e-9);
        }
        let swap = label(&p, "btn_swap").unwrap();
        assert_eq!((swap.x, swap.baseline, swap.size), (798.0, 492.0, if lang == Lang::Korean { 38.0 } else { 30.0 }));
        println!("section 5: {lang:?}: {:?} / {:?} / tags {:?}", d.text, wasted.text, Unit::BOTH.map(|u| w.unit(u)));
    }
}
