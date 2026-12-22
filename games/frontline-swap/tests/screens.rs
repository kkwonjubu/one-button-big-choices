//! Checks 6, 8 and the pure part of check 9 of docs/spec/G10a_frontline_swap_words_sound.md
//! (section 8): pop-up words and the sign, the moment `res_again` shows, and the screens of the
//! picture check in both word sets (every text inside 960 x 540, no two result lines touching).
//! Also the places of the start screens and the words of a match (sections 4 and 5).

use std::sync::OnceLock;

use frontline_swap::board::keypad::{on_name_line, NAME_LINE_BOX, NAME_LINE_SIZE};
use frontline_swap::board::screen::{
    band_line_gaps, check_scenes, games_scenes, hidden_on_result, is_hud, labels, name_line_space, page_scenes, page_screen, result_hidden_items,
    result_ring_items, ring_ticks, screen, sign_box, sign_gaps, smallest, start_band_gaps, touching_result_lines, unit_cover_gaps, wasted_gaps,
    word_scenes, Gap, Talk, BAND_LINE_GAP, SIGN_TOP, SIGN_YELLOW, START_BAND, START_BASELINES, YELLOW,
};
use frontline_swap::board::Part;
use frontline_swap::board::view::{art_dir, load_art, outside_pictures, Art, Draw, Look, Opaque, Pictures, What};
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
    // In a match the box is centred with its top at SIGN_TOP (G19 2.3; it was y 118).
    assert_eq!(sign_box(300.0, None), (480.0 - 174.0, SIGN_TOP, 348.0, 104.0));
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
        // The base lines of G19 2.2 (they were 120, 160 and 200).
        let l = label(&p, "start_1").unwrap();
        assert_eq!((l.baseline, l.size), (START_BASELINES[0], size));
        assert_eq!(label(&p, "start_2").unwrap().baseline, START_BASELINES[1]);
        assert_eq!(label(&p, "start_line").unwrap().baseline, START_BASELINES[2]);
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

// ---- G19 (docs/spec/G19_frontline_swap_polish.md) 2.2 to 2.5 and the units of 2.8 ----

fn opaque() -> &'static Opaque {
    static OPAQUE: OnceLock<Opaque> = OnceLock::new();
    OPAQUE.get_or_init(|| Opaque::of(&load_art(&art_dir())).expect("all clips loaded"))
}

fn report(what: &str, lang: Lang, gaps: &[Gap]) {
    assert!(!gaps.is_empty(), "{what} {lang:?}: nothing measured");
    if gaps.iter().any(|g| !g.ok()) {
        for g in gaps {
            println!("{what} {lang:?}: {}", g.line());
        }
    }
    for g in gaps {
        assert!(g.ok(), "{what} {lang:?}: {}", g.line());
    }
    println!("{what} {lang:?}: {} gaps, the smallest {}", gaps.len(), smallest(gaps).unwrap().line());
}

#[test]
fn g19_2_2_the_name_line_clears_every_column_and_number_and_the_band_lines() {
    let scenes = page_scenes(DEFAULT_SEED);
    let band = scenes.iter().find(|s| s.name == "start_band_name_line").unwrap();
    assert_eq!(band.page.name(), Some("WWWWWWWW"));
    let m = band.page.control().real();
    assert_eq!((m.phase(), m.hp(Unit::Big), m.hp(Unit::Small)), (Phase::Ready, Unit::Big.full_hp(), Unit::Small.full_hp()), "Ready after a match, both at full health");
    for lang in Lang::BOTH {
        let (p, _) = page_screen(&band.page, &band.look, &band.talk, art(), layout(), &Words::of(lang));
        for key in ["start_1", "start_2", "start_line", "name_line"] {
            let l = label(&p, key).unwrap();
            println!("G19 2.2 {lang:?}: {key} {} px, base line {}, glyph box {:?}", l.size, l.baseline, l.glyph_box(layout()).unwrap());
        }
        let gaps = start_band_gaps(&p, layout());
        report("G19 2.2", lang, &gaps);
        for want in ["column BIG", "number above the column BIG", "column SMALL", "number above the column SMALL"] {
            assert!(gaps.iter().any(|g| g.a == "name line box" && g.b == want && g.least == 6.0), "{want}");
        }
        let near: Vec<String> = gaps.iter().filter(|g| g.a == "name line box" && g.least == 6.0).map(|g| format!("{} {:.1}", g.b, g.gap)).collect();
        println!("G19 2.2 {lang:?}: name line box {NAME_LINE_BOX:?} to the columns and numbers: {near:?}");
        // The band words of G10a keep their sizes; the name line is drawn at 28 px (G24 2.1; it was 30).
        for (key, size) in [("start_1", if lang == Lang::Korean { 38.0 } else { 34.0 }), ("start_2", 28.0), ("start_line", 26.0), ("name_line", 28.0)] {
            assert_eq!(label(&p, key).unwrap().size, size, "{key}");
        }
    }
    // The tap area of the name line is its box, wherever the box goes.
    let (x, y, w, h) = NAME_LINE_BOX;
    assert!(on_name_line((x + w / 2.0, y + h / 2.0)) && !on_name_line((x + w / 2.0, y + h + 0.5)) && !on_name_line((x + w / 2.0, y - 0.5)));
    assert_eq!(START_BAND.0 + START_BAND.1 >= y + h, true, "the band holds the name line");
}

#[test]
fn g19_2_3_the_sign_ends_8_px_above_will_fall_with_big_in_front() {
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let s = check_scenes(&w, layout()).into_iter().find(|s| s.name == "sign_and_will_fall").unwrap();
        assert_eq!(s.control.real().front(), Unit::Big);
        let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
        assert!(label(&p, "will_fall").is_some() && label(&p, "sign_took").is_some());
        let gaps = sign_gaps(&p, layout());
        report("G19 2.3", lang, &gaps);
        // The sign keeps its size and look.
        let l = label(&p, "sign_took").unwrap();
        assert_eq!((l.size, l.colour), (84.0, SIGN_YELLOW));
        let Some(Draw::Shape(Shape::Rect { y, h, .. })) = p.find(What::WordBox("sign_took")) else { panic!() };
        assert_eq!((*y, *h), (SIGN_TOP, 104.0));
    }
    // Its place in the preview does not change: top at y 34.
    assert_eq!(sign_box(300.0, Some((18.0, 18.0, 300.0, 48.0))).1, 34.0);
}

#[test]
fn g19_2_4_pop_wasted_covers_nothing_with_the_longest_pop_up_words() {
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let s = check_scenes(&w, layout()).into_iter().find(|s| s.name == "pop_wasted_and_longest_words").unwrap();
        let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
        let k = keys(&p);
        for key in ["pop_wasted", "pop_both", "pop_fell", "pop_back", "will_fall", "unit_down", "sign_took", "hud_distance", "hud_wasted"] {
            assert!(k.contains(&key), "{lang:?}: {key} shows");
        }
        let gaps = wasted_gaps(&p, layout());
        report("G19 2.4", lang, &gaps);
        let l = label(&p, "pop_wasted").unwrap();
        assert!(l.size >= 28.0 && l.colour[..3] == [255, 153, 51], "size and colour");
        println!("G19 2.4 {lang:?}: pop_wasted {:?} at {} px, from x {:.1} on base line {}", l.text, l.size, l.x, l.baseline);
    }
    // In every scene of G10a check 9 where it shows, too.
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        for s in word_scenes(DEFAULT_SEED) {
            let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
            if p.items.iter().any(|i| i.what == What::WordBox("result_layer")) {
                continue;
            }
            for g in wasted_gaps(&p, layout()) {
                assert!(g.ok(), "{lang:?} {}: {}", s.name, g.line());
            }
        }
    }
}

#[test]
fn g19_2_5_the_result_screen_has_no_match_hud() {
    let names = ["result_crossing", "result_other", "result_nobody", "result_none"];
    let scenes: Vec<_> = word_scenes(DEFAULT_SEED).into_iter().filter(|s| names.contains(&s.name.as_str())).collect();
    assert_eq!(scenes.len(), 4);
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        for s in &scenes {
            let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
            assert!(!p.items.iter().any(|i| is_hud(i.what)), "{lang:?} {}: no HUD", s.name);
            // The lines of the result screen stay as they are.
            for key in ["res_title", "res_distance", "fall_line", "next_line", "res_counts", "res_again"] {
                assert!(label(&p, key).is_some(), "{key}");
            }
        }
    }
    // In Walking the HUD is there.
    let w = Words::of(Lang::English);
    let s = word_scenes(DEFAULT_SEED).into_iter().find(|s| s.name == "walking_clock_60").unwrap();
    let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
    assert_eq!(p.items.iter().filter(|i| is_hud(i.what)).count(), 5, "distance, track, bar, time, wasted count");
}

// ---- G22 (docs/spec/G22_start_band_result_window_code.md) 2.1 and 2.2 ----

#[test]
fn g22_2_1_the_lines_of_the_start_band_keep_4_px_from_each_other() {
    assert_eq!(BAND_LINE_GAP, 4.0);
    let ready = word_scenes(DEFAULT_SEED).into_iter().find(|s| s.name == "ready_after_one_match").unwrap();
    let band = page_scenes(DEFAULT_SEED).into_iter().find(|s| s.name == "start_band_name_line").unwrap();
    assert_eq!(band.page.name(), Some("WWWWWWWW"));
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let plain = screen(&ready.control, &ready.look, &ready.talk, art(), layout(), &w);
        let (named, _) = page_screen(&band.page, &band.look, &band.talk, art(), layout(), &w);
        for (what, p) in [("without the name line", &plain), ("with the name line WWWWWWWW", &named)] {
            let gaps = band_line_gaps(p, layout());
            assert_eq!(gaps.len(), 3, "{lang:?} {what}: three pairs of lines");
            report(&format!("G22 2.1 {what}"), lang, &gaps);
            assert!(gaps.iter().all(|g| g.least == 4.0 && !g.above));
        }
        // The same gaps are part of the G19 2.2 check of the screen with the name line.
        let all = start_band_gaps(&named, layout());
        for g in band_line_gaps(&named, layout()) {
            assert!(all.contains(&g), "{lang:?}: {}", g.line());
        }
    }
    // The preview has no band lines.
    let mut c = Control::new(DEFAULT_SEED);
    c.frame(1.0 / 60.0, &[]);
    let p = screen(&c, &Look::new(), &Talk::new(), art(), layout(), &Words::of(Lang::English));
    assert!(band_line_gaps(&p, layout()).is_empty());
}

#[test]
fn g22_2_2_the_result_screen_draws_no_word_number_or_button_of_the_match() {
    let names = ["result_crossing", "result_other", "result_nobody", "result_none"];
    let scenes: Vec<_> = word_scenes(DEFAULT_SEED).into_iter().filter(|s| names.contains(&s.name.as_str())).collect();
    assert_eq!(scenes.len(), 4);
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        for s in &scenes {
            let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
            let hidden = result_hidden_items(&s.control, &s.look, &s.talk, art(), layout(), &w);
            let kinds: Vec<What> = hidden.iter().map(|i| i.what).collect();
            // Under the layer the match would show the numbers, the tags and the button.
            for want in [What::G8(Part::Hp(Unit::Big)), What::G8(Part::Button), What::G8(Part::ButtonEdge), What::G8(Part::Arrow), What::Word("btn_swap"), What::Word("btn_hint")] {
                assert!(kinds.contains(&want), "{lang:?} {}: {want:?} in {kinds:?}", s.name);
            }
            assert!(!p.items.iter().any(|i| hidden_on_result(i.what)), "{lang:?} {}: nothing of {kinds:?} drawn", s.name);
            // The board itself stays under the layer, and the layer and the lines stay.
            let layer = p.items.iter().position(|i| i.what == What::WordBox("result_layer")).unwrap();
            let under: Vec<What> = p.items[..layer].iter().map(|i| i.what).collect();
            assert!(under.contains(&What::G8(Part::Background)), "{lang:?} {}: background", s.name);
            for u in Unit::BOTH {
                assert!(under.contains(&What::Unit(u)) && under.contains(&What::G8(Part::Column(u))), "{lang:?} {}: unit and column {u:?}", s.name);
            }
            assert_eq!(
                p.items[layer].draw,
                Draw::Shape(Shape::Rect { x: 0.0, y: 0.0, w: 960.0, h: 540.0, colour: [15, 18, 23, (0.92f64 * 255.0).round() as u8] })
            );
            for key in ["res_title", "res_distance", "fall_line", "next_line", "res_counts", "res_again"] {
                assert!(label(&p, key).is_some(), "{key}");
            }
            println!("G22 2.2 {lang:?} {}: {} items left out: {kinds:?}", s.name, hidden.len());
        }
    }
    // In a match all of them are drawn.
    let w = Words::of(Lang::English);
    let s = word_scenes(DEFAULT_SEED).into_iter().find(|s| s.name == "walking_clock_60").unwrap();
    let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
    for want in [What::G8(Part::Hp(Unit::Big)), What::TagPlate(Unit::Big), What::Tag(Unit::Big), What::G8(Part::Button), What::Word("btn_swap")] {
        assert!(p.items.iter().any(|i| i.what == want), "{want:?} in a match");
    }
}

// ---- G24 (docs/spec/G24_frontline_swap_name_line_ring.md) 2.1 and 2.2 ----

#[test]
fn g24_2_1_the_name_line_box_keeps_4_px_from_the_band_lines_and_6_px_from_the_columns() {
    // The box keeps its left and right edges, is at least 34 px high, and is its tap area; the
    // words are drawn at 26 to 30 px; the lines of the band keep their base lines.
    let (x, y, w, h) = NAME_LINE_BOX;
    assert_eq!((x, x + w), (180.0, 780.0), "left and right edges");
    assert!(h >= 34.0, "at least 34 px high: {h}");
    assert!((26.0..=30.0).contains(&NAME_LINE_SIZE));
    assert_eq!(START_BASELINES, [120.0, 154.0, 188.0]);
    let mid = x + w / 2.0;
    assert!(on_name_line((mid, y)) && on_name_line((mid, y + h - 0.5)) && !on_name_line((mid, y - 0.5)) && !on_name_line((mid, y + h + 0.5)));
    let mut scenes: Vec<_> = page_scenes(DEFAULT_SEED).into_iter().filter(|s| s.name == "start_band_name_line").collect();
    scenes.extend(games_scenes(DEFAULT_SEED).into_iter().filter(|s| s.name == "games_start_band"));
    assert_eq!(scenes.len(), 2);
    // The widest name is in the first scene; the booth set shows a start band with the name line too.
    assert_eq!(scenes[0].page.name(), Some("WWWWWWWW"));
    for s in &scenes {
        let name = s.page.name().unwrap();
        for lang in Lang::BOTH {
            let (p, _) = page_screen(&s.page, &s.look, &s.talk, art(), layout(), &Words::of(lang));
            let l = label(&p, "name_line").unwrap();
            assert!(l.text.contains(name) && l.size == NAME_LINE_SIZE, "{lang:?} {}: {:?} at {}", s.name, l.text, l.size);
            let gaps = start_band_gaps(&p, layout());
            let band: Vec<&Gap> = gaps.iter().filter(|g| g.b == "name line box").collect();
            let columns: Vec<&Gap> = gaps.iter().filter(|g| g.a == "name line box").collect();
            assert_eq!(band.len(), 3, "{lang:?} {}: the three lines of the band", s.name);
            assert_eq!(columns.len(), 4, "{lang:?} {}: two columns and two numbers", s.name);
            for g in &band {
                assert!(g.least == 4.0 && !g.above && g.ok(), "{lang:?} {}: {}", s.name, g.line());
            }
            for g in &columns {
                assert!(g.least == 6.0 && !g.above && g.ok(), "{lang:?} {}: {}", s.name, g.line());
            }
            for g in &gaps {
                assert!(g.ok(), "{lang:?} {}: {}", s.name, g.line());
            }
            let space = name_line_space(&p, layout()).unwrap();
            assert!(space.iter().all(|&d| d > 0.0), "{lang:?} {}: the words do not touch the edge: {space:?}", s.name);
            let least = |v: &[&Gap]| v.iter().map(|g| g.gap).fold(f64::INFINITY, f64::min);
            println!(
                "G24 2.1 {lang:?} {}: box {NAME_LINE_BOX:?}, name_line {} px on base line {}, glyph box {:?}; band line to box at least {:.1} px; box to a column or its number at least {:.1} px; space inside the edge left {:.1}, top {:.1}, right {:.1}, bottom {:.1}",
                s.name,
                l.size,
                l.baseline,
                l.glyph_box(layout()).unwrap(),
                least(&band),
                least(&columns),
                space[0],
                space[1],
                space[2],
                space[3]
            );
        }
    }
}

#[test]
fn g24_2_2_the_result_screen_draws_no_ring_right_after_a_blocked_big_hit() {
    // The new moment of the G22 2.2 check: the match has just ended, less than 36 ticks after a
    // blocked big hit (the picture `13_over`).
    let s = word_scenes(DEFAULT_SEED).into_iter().find(|s| s.name == "over").unwrap();
    assert!(s.control.preview().is_none() && s.control.real().phase() == Phase::Over);
    let ticks = ring_ticks(&s.look).expect("a ring runs at that moment");
    assert!(ticks < 36);
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
        // A screen of the match would draw the ring at this moment, so the check can see one.
        let rings = result_ring_items(&s.control, &s.look, &s.talk, art(), layout(), &w);
        assert!(!rings.is_empty(), "{lang:?}: the match would draw a ring");
        assert!(rings.iter().all(|i| hidden_on_result(i.what)));
        // The result screen draws none.
        assert!(!p.items.iter().any(|i| matches!(i.what, What::BlockRing(_))), "{lang:?}: no ring on the result screen");
        assert!(!p.items.iter().any(|i| hidden_on_result(i.what)));
        // The board stays under the layer, and the layer and the lines stay.
        let layer = p.items.iter().position(|i| i.what == What::WordBox("result_layer")).unwrap();
        let under: Vec<What> = p.items[..layer].iter().map(|i| i.what).collect();
        assert!(under.contains(&What::G8(Part::Background)));
        for u in Unit::BOTH {
            assert!(under.contains(&What::Unit(u)) && under.contains(&What::G8(Part::Column(u))), "{lang:?}: unit and column {u:?}");
        }
        assert_eq!(p.items[layer].draw, Draw::Shape(Shape::Rect { x: 0.0, y: 0.0, w: 960.0, h: 540.0, colour: [15, 18, 23, (0.92f64 * 255.0).round() as u8] }));
        for key in ["res_title", "res_distance", "fall_line", "next_line", "res_counts"] {
            assert!(label(&p, key).is_some(), "{key}");
        }
        println!("G24 2.2 {lang:?} over: {ticks} ticks since the blocked big hit; rings a match would draw {:?}; drawn on the result screen 0", rings.iter().map(|i| i.what).collect::<Vec<_>>());
    }
    // In a match and in the preview the ring stays: every scene before the result screen where a
    // ring runs draws it.
    let mut seen = 0;
    for s in word_scenes(DEFAULT_SEED) {
        let over = s.control.preview().is_none() && s.control.real().phase() == Phase::Over;
        if over || ring_ticks(&s.look).is_none() {
            continue;
        }
        let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &Words::of(Lang::English));
        assert!(p.items.iter().any(|i| matches!(i.what, What::BlockRing(_))), "{}: the ring shows", s.name);
        seen += 1;
    }
    assert!(seen > 0, "a scene with a ring in a match or the preview");
    println!("G24 2.2: the ring shows in {seen} scenes of a match or the preview");
}

#[test]
fn g19_2_8_no_unit_picture_covers_a_number_or_a_word() {
    let w = Words::of(Lang::active());
    let mut measured = 0;
    let mut least: Option<Gap> = None;
    let mut keep = |gaps: Vec<Gap>, what: &str| {
        for g in gaps {
            assert!(g.ok(), "{what}: {}", g.line());
            measured += 1;
            if least.as_ref().is_none_or(|l| g.gap < l.gap) {
                least = Some(g);
            }
        }
    };
    for s in word_scenes(DEFAULT_SEED).into_iter().chain(check_scenes(&w, layout())) {
        let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
        keep(unit_cover_gaps(&p, art(), opaque(), layout()), &s.name);
    }
    for s in page_scenes(DEFAULT_SEED) {
        let (p, _) = page_screen(&s.page, &s.look, &s.talk, art(), layout(), &w);
        keep(unit_cover_gaps(&p, art(), opaque(), layout()), &s.name);
    }
    // Every step of a match of each autoplayer on the default seed, and the preview.
    for player in frontline_swap::autoplay::ALL {
        let mut c = Control::new(DEFAULT_SEED);
        let (mut look, mut talk) = (Look::new(), Talk::new());
        for _ in 0..120 {
            c.frame(1.0 / 60.0, &[]);
            look.frame(1.0 / 60.0, &c);
            talk.frame(&look, &c);
            keep(unit_cover_gaps(&screen(&c, &look, &talk, art(), layout(), &w), art(), opaque(), layout()), "preview");
        }
        while c.real().phase() != Phase::Over {
            autoplay_frame(&mut c, player);
            look.frame(1.0 / 60.0, &c);
            talk.frame(&look, &c);
            let p = screen(&c, &look, &talk, art(), layout(), &w);
            keep(unit_cover_gaps(&p, art(), opaque(), layout()), &format!("{} clock {}", player.name(), c.real().clock()));
        }
    }
    let least = least.expect("measured");
    println!("G19 2.8 ({:?} words): {measured} gaps between a unit and a number or word, the smallest {}", w.lang, least.line());
}
