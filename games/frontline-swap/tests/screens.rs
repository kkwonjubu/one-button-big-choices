//! Checks 6, 8 and the pure part of check 9 of docs/spec/G10a_frontline_swap_words_sound.md
//! (section 8): pop-up words and the sign, the moment `res_again` shows, and the screens of the
//! picture check in both word sets (every text inside 960 x 540, no two result lines touching).
//! Also the places of the start screens and the words of a match (sections 4 and 5).

use std::sync::OnceLock;

use frontline_swap::board::keypad::{on_name_line, NAME_LINE_BOX, NAME_LINE_SIZE};
use frontline_swap::board::screen::{
    band_line_gaps, button_word_boxes, check_scenes, games_scenes, gap, grown, hidden_on_result, hud_items, is_hud, is_tag, labels, name_line_space,
    page_scenes, page_screen, preview_ring_bands, result_hidden_items, result_ring_items, ring_free_boxes, ring_gap, ring_moment, ring_ticks, screen,
    screen_with_all_tags, sign_box, sign_gaps, smallest, start_band_gaps, tag_plates_overlap, touching_result_lines, unit_cover_gaps, wasted_gaps,
    word_scenes, Gap, Talk, BAND_LINE_GAP, RING_BOX_GROW, SIGN_TOP, SIGN_YELLOW, START_BAND, START_BASELINES,
};
use frontline_swap::board::Part;
use frontline_swap::board::view::{art_dir, load_art, outside_pictures, Art, Draw, Look, Opaque, Picture, Pictures, What};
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
fn check6_the_sign_shows_for_a_blocked_big_hit_and_is_smaller_in_the_preview() {
    let w = Words::of(Lang::English);
    // The preview blocks its big hit: the sign shows with its top at y 34, centred and smaller
    // (G26 2.5; it stood right of the tag, which is not drawn any more).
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
    assert!(!p.items.iter().any(|i| matches!(i.what, What::WordBox("tag_preview") | What::Word("tag_preview"))), "no tag (G26 2.5)");
    assert_eq!((y, h), (34.0, 104.0 * 0.75));
    assert!((x + bw / 2.0 - 480.0).abs() < 1e-9 && x >= 0.0 && x + bw <= 960.0);
    let sign = label(&p, "sign_took").unwrap();
    assert_eq!(sign.text, "BIG TOOK IT!");
    assert_eq!(sign.colour, SIGN_YELLOW);
    assert_eq!(sign.baseline, 34.0 + 80.0 * 0.75);
    // In a match the box is centred with its top at SIGN_TOP (G19 2.3; it was y 118).
    assert_eq!(sign_box(300.0, false), (480.0 - 174.0, SIGN_TOP, 348.0, 104.0));
    println!("check 6: the sign of the preview's blocked big hit: box x {x:.1}..{:.1}, y 34..{:.1}, centred on x 480", x + bw, y + h);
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
    assert_eq!(again, "press to go again - same match");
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
                    // G26 2.5: `tag_preview` is not drawn any more.
                    for key in ["band_start", "btn_swap", "btn_hint"] {
                        assert!(k.contains(&key), "{n}: {key}");
                    }
                    assert!(!k.contains(&"tag_preview"), "{n}: no tag_preview");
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
                    for key in ["res_title", "res_distance", "fall_line", "next_line", "res_again"] {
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
    // G26 2.5: no tag (it was 30 px yellow, left edge 34, base line 54); the band says it.
    assert!(label(&p, "tag_preview").is_none());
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
        // G26 2.2: the count is 0 here, so `hud_wasted` is not drawn (its place: the G26 test).
        assert_eq!(w60.control.real().counts().wasted, 0);
        assert!(label(&p, "hud_wasted").is_none());
        for unit in Unit::BOTH {
            let Some(Draw::Label(tag)) = p.find(What::Tag(unit)) else { panic!("{lang:?}: tag of {unit:?}") };
            assert_eq!(tag.text, w.unit(unit));
            let Some(Draw::Shape(Shape::Rect { w: pw, .. })) = p.find(What::TagPlate(unit)) else { panic!() };
            assert!((pw - (tag.width(layout()) + 10.0)).abs() < 1e-9);
        }
        let swap = label(&p, "btn_swap").unwrap();
        assert_eq!((swap.x, swap.baseline, swap.size), (798.0, 492.0, if lang == Lang::Korean { 38.0 } else { 30.0 }));
        println!("section 5: {lang:?}: {:?} / tags {:?}", d.text, Unit::BOTH.map(|u| w.unit(u)));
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
    assert_eq!(sign_box(300.0, true).1, 34.0);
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
            for key in ["res_title", "res_distance", "fall_line", "next_line", "res_again"] {
                assert!(label(&p, key).is_some(), "{key}");
            }
        }
    }
    // In Walking the HUD is there.
    let w = Words::of(Lang::English);
    let s = word_scenes(DEFAULT_SEED).into_iter().find(|s| s.name == "walking_clock_60").unwrap();
    let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
    // G26 2.2: the wasted count is 0 at that moment, so it is not drawn (it was 5 with it).
    assert_eq!(p.items.iter().filter(|i| is_hud(i.what)).count(), 4, "distance, track, bar, time");
    // At a moment with a count above 0 the check sees all five parts, the wasted count too.
    let s = check_scenes(&w, layout()).into_iter().find(|s| s.name == "pop_wasted_and_longest_words").unwrap();
    assert!(s.control.real().counts().wasted > 0);
    let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
    assert_eq!(p.items.iter().filter(|i| is_hud(i.what)).count(), 5, "distance, track, bar, time, wasted count");
    assert!(p.items.iter().any(|i| i.what == What::Word("hud_wasted")));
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
                assert!(under.contains(&What::Unit(u)), "{lang:?} {}: unit {u:?}", s.name);
            }
            assert_eq!(
                p.items[layer].draw,
                Draw::Shape(Shape::Rect { x: 0.0, y: 0.0, w: 960.0, h: 540.0, colour: [15, 18, 23, (0.92f64 * 255.0).round() as u8] })
            );
            for key in ["res_title", "res_distance", "fall_line", "next_line", "res_again"] {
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
    // blocked big hit. G27 2.3: from the smallest seed whose match with Planner has it.
    let (ring_seed, s) = ring_moment().expect("a seed of 1..=1000 has the moment");
    println!("G27 2.3: the moment of G24 2.2 comes from seed {ring_seed}");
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
            assert!(under.contains(&What::Unit(u)), "{lang:?}: unit {u:?}");
        }
        assert_eq!(p.items[layer].draw, Draw::Shape(Shape::Rect { x: 0.0, y: 0.0, w: 960.0, h: 540.0, colour: [15, 18, 23, (0.92f64 * 255.0).round() as u8] }));
        for key in ["res_title", "res_distance", "fall_line", "next_line"] {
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

// ---- G26 (docs/spec/G26_frontline_swap_screen.md) 2.2, 2.3 and 2.5 ----

fn step_frame(c: &mut Control, look: &mut Look, talk: &mut Talk, presses: &[Press]) {
    c.frame(1.0 / 60.0, presses);
    look.frame(1.0 / 60.0, c);
    talk.frame(look, c);
}

#[test]
fn g26_2_2_the_count_of_presses_that_did_nothing_shows_from_the_first_such_press_on() {
    // SMALL in front falls to a small hit; while it is down a press does nothing.
    let mut m = Match::by_hand(HandSetUp {
        seed: DEFAULT_SEED,
        clock: 590,
        front: Unit::Small,
        hp: [Unit::Big.full_hp(), 10],
        hits: vec![Hit { clock: 592, size: HitSize::Small }],
    });
    while m.clock() < 594 {
        m.step();
    }
    assert!(!m.stands(Unit::Small) && m.phase() == Phase::Walking);
    let (look, talk) = (Look::new(), Talk::new());
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let mut m = m.clone();
        let mut seen = Vec::new();
        for count in 0..=2 {
            assert_eq!(m.counts().wasted, count);
            let p = screen(&Control::with_match(m.clone(), false), &look, &talk, art(), layout(), &w);
            match label(&p, "hud_wasted") {
                None => assert_eq!(count, 0, "{lang:?}: shown at a count of {count}"),
                Some(l) => {
                    assert!(count > 0, "{lang:?}: not drawn at a count of 0");
                    // Its place, size, colour and words stay.
                    let text = w.text("hud_wasted", &[("count", frontline_swap::board::words::Value::Whole(i64::from(count)))]);
                    assert_eq!((l.text.as_str(), l.x, l.baseline, l.size, l.colour, l.centred), (text.as_str(), 24.0, 522.0, 28.0, [240, 170, 90, 255], false));
                    seen.push(l.text.clone());
                }
            }
            m.press();
        }
        assert_eq!(seen.len(), 2);
        println!("G26 2.2 {lang:?}: at a count of 0 not drawn; at 1 and 2: {seen:?}");
    }
    // In whole matches: drawn at a tick of Walking exactly when the count is above 0.
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let mut ticks = [0u32; 2];
        for player in frontline_swap::autoplay::ALL {
            let mut c = Control::new(DEFAULT_SEED);
            let (mut look, mut talk) = (Look::new(), Talk::new());
            while c.real().phase() != Phase::Over {
                autoplay_frame(&mut c, player);
                look.frame(1.0 / 60.0, &c);
                talk.frame(&look, &c);
                if c.preview().is_some() || c.real().phase() != Phase::Walking {
                    continue;
                }
                let p = screen(&c, &look, &talk, art(), layout(), &w);
                let count = c.real().counts().wasted;
                assert_eq!(label(&p, "hud_wasted").is_some(), count > 0, "{lang:?} {} clock {}: count {count}", player.name(), c.real().clock());
                ticks[usize::from(count > 0)] += 1;
            }
        }
        assert!(ticks[0] > 0 && ticks[1] > 0, "{lang:?}: ticks at a count of 0 and above 0: {ticks:?}");
        println!("G26 2.2 {lang:?}: the matches of the autoplayers: {} ticks of Walking at a count of 0 without it, {} above 0 with it", ticks[0], ticks[1]);
    }
    // The result screen check of G19 2.5 sees every part of the HUD, the count too, and the
    // result screen draws none of them.
    let names = ["result_crossing", "result_other", "result_nobody", "result_none"];
    for s in word_scenes(DEFAULT_SEED).into_iter().filter(|s| names.contains(&s.name.as_str())) {
        for lang in Lang::BOTH {
            let w = Words::of(lang);
            let hud: Vec<What> = hud_items(&s.control, &w).iter().map(|i| i.what).collect();
            assert!(hud.contains(&What::Word("hud_wasted")) && hud.contains(&What::Word("hud_distance")) && hud.len() == 5, "{lang:?} {}: {hud:?}", s.name);
            let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
            assert!(!p.items.iter().any(|i| is_hud(i.what)), "{lang:?} {}", s.name);
        }
        println!("G26 2.2: {} (count {}): the HUD of the G19 2.5 check has its 5 parts with hud_wasted; none drawn", s.name, s.control.real().counts().wasted);
    }
}

/// G26 2.3 at one moment, in the words `w`: no two plates overlap; a unit that is down has no
/// tag; each unit that stands has its tag unless the two plates would overlap, and then neither
/// is there; everything else, the rings among it, is as with the tags always drawn. Returns
/// whether the two tags of two standing units are left out (on a screen of a match).
fn tags_checked(c: &Control, look: &Look, talk: &Talk, w: &Words, what: &str) -> bool {
    let p = screen(c, look, talk, art(), layout(), w);
    let all = screen_with_all_tags(c, look, talk, art(), layout(), w);
    assert!(!tag_plates_overlap(&p), "{what}: plates overlap");
    let m = frontline_swap::board::View::of(c).m;
    let result = c.preview().is_none() && m.phase() == Phase::Over;
    let would_overlap = tag_plates_overlap(&all);
    for u in Unit::BOTH {
        let has = p.find(What::TagPlate(u)).is_some() || p.find(What::Tag(u)).is_some();
        if result {
            assert!(!has, "{what}: no tag on the result screen");
        } else if !m.stands(u) {
            assert!(!has && all.find(What::TagPlate(u)).is_none(), "{what}: {u:?} is down and has a tag");
        } else {
            assert_eq!(has, !would_overlap, "{what}: {u:?} stands; plates would overlap: {would_overlap}");
        }
    }
    let rest = |q: &Pictures| q.items.iter().filter(|i| !is_tag(i.what)).cloned().collect::<Vec<_>>();
    assert_eq!(rest(&p), rest(&all), "{what}: only the tags differ");
    let rings = |q: &Pictures| q.items.iter().filter(|i| matches!(i.what, What::BlockRing(_) | What::G8(Part::Ring))).cloned().collect::<Vec<_>>();
    assert_eq!(rings(&p), rings(&all), "{what}: the rings");
    !result && Unit::BOTH.iter().all(|&u| m.stands(u)) && would_overlap
}

/// The longest run of ticks in a row that `left_out` marks.
fn longest_run(left_out: &[bool]) -> usize {
    left_out.split(|&x| !x).map(<[bool]>::len).max().unwrap_or(0)
}

/// Both units at rest: each within 0.5 px of its place.
fn at_rest(c: &Control) -> bool {
    let rest = frontline_swap::control::Places::at_rest(c.real().front());
    Unit::BOTH.iter().all(|&u| (c.places().x(u) - rest.x(u)).abs() < 0.5)
}

#[test]
fn g26_2_3_the_two_name_tags_never_overlap_and_the_rings_stay() {
    let rest = Match::by_hand(HandSetUp { seed: DEFAULT_SEED, clock: 300, front: Unit::Big, hp: [Unit::Big.full_hp(), Unit::Small.full_hp()], hits: vec![] });
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        // One press from rest: the run until both are at rest again.
        let one = |second: Option<usize>| {
            let mut c = Control::with_match(rest.clone(), false);
            let (mut look, mut talk) = (Look::new(), Talk::new());
            step_frame(&mut c, &mut look, &mut talk, &[]);
            assert!(at_rest(&c) && !tags_checked(&c, &look, &talk, &w, "at rest"), "{lang:?}: both tags at rest");
            assert!(screen(&c, &look, &talk, art(), layout(), &w).find(What::TagPlate(Unit::Big)).is_some());
            let mut left_out = Vec::new();
            let mut changing = 0;
            for t in 0..150 {
                let press = t == 0 || Some(t) == second;
                step_frame(&mut c, &mut look, &mut talk, if press { &[Press::Space] } else { &[] });
                left_out.push(tags_checked(&c, &look, &talk, &w, &format!("{lang:?} press, second {second:?}, tick {t}")));
                if !at_rest(&c) {
                    changing = t + 1;
                }
            }
            assert!(at_rest(&c) && !left_out[left_out.len() - 1], "{lang:?}: at rest again with both tags");
            (longest_run(&left_out), changing)
        };
        let (run_one, changing) = one(None);
        assert!(run_one > 0, "{lang:?}: the plates overlap while the units pass each other");
        // A second press at each tick of the change of places.
        let mut run_two = 0;
        for k in 1..changing {
            run_two = run_two.max(one(Some(k)).0);
        }
        println!(
            "G26 2.3 {lang:?}: one press from rest: {changing} ticks of the change of places, the longest run without tags {run_one} ticks; a second press at each tick 1 to {}: the longest run without tags {run_two} ticks",
            changing - 1
        );
        // The matches of the autoplayers, with a unit that falls and stands up again.
        let mut fell_and_stood = 0;
        for player in frontline_swap::autoplay::ALL {
            let mut c = Control::new(DEFAULT_SEED);
            let (mut look, mut talk) = (Look::new(), Talk::new());
            let mut left = 0;
            while c.real().phase() != Phase::Over {
                autoplay_frame(&mut c, player);
                look.frame(1.0 / 60.0, &c);
                talk.frame(&look, &c);
                left += usize::from(tags_checked(&c, &look, &talk, &w, &format!("{lang:?} {} clock {}", player.name(), c.real().clock())));
            }
            let log = c.real().log();
            let fell = log.iter().any(|(_, e)| matches!(e, frontline_swap::Event::Fell { .. }));
            let stood = log.iter().any(|(_, e)| matches!(e, frontline_swap::Event::StoodUp { .. }));
            fell_and_stood += usize::from(fell && stood);
            println!("G26 2.3 {lang:?}: {} match: a unit fell {fell}, stood up {stood}; ticks without tags {left}", player.name());
        }
        assert!(fell_and_stood > 0, "{lang:?}: a match in which a unit falls and stands up again");
        // The whole preview loop.
        let mut c = Control::new(DEFAULT_SEED);
        let (mut look, mut talk) = (Look::new(), Talk::new());
        let mut left_out = Vec::new();
        while c.preview().is_some_and(|p| p.loops() == 0) {
            step_frame(&mut c, &mut look, &mut talk, &[]);
            left_out.push(tags_checked(&c, &look, &talk, &w, &format!("{lang:?} preview")));
        }
        println!("G26 2.3 {lang:?}: the preview loop of {} ticks: {} ticks without tags, the longest run {}", left_out.len(), left_out.iter().filter(|&&x| x).count(), longest_run(&left_out));
    }
}

#[test]
fn g26_2_5_the_preview_draws_no_tag_and_a_smaller_sign_inside_its_limits() {
    use frontline_swap::control::booth::BUTTON;
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let mut c = Control::new(DEFAULT_SEED);
        let (mut look, mut talk) = (Look::new(), Talk::new());
        let (mut ticks, mut with_sign, mut band, mut frame) = (0, 0, 0, 0);
        let mut sign_seen = None;
        while c.preview().is_some_and(|p| p.loops() == 0) {
            step_frame(&mut c, &mut look, &mut talk, &[]);
            ticks += 1;
            let p = screen(&c, &look, &talk, art(), layout(), &w);
            assert!(!p.items.iter().any(|i| matches!(i.what, What::Word("tag_preview") | What::WordBox("tag_preview"))), "{lang:?} tick {ticks}: tag_preview");
            band += usize::from(label(&p, "band_start").is_some() && p.find(What::WordBox("band_start")).is_some());
            frame += usize::from(p.find(What::WordBox("preview_frame")).is_some());
            let Some(l) = label(&p, "sign_took") else { continue };
            with_sign += 1;
            let Some(Draw::Shape(Shape::Rect { y: band_top, .. })) = p.find(What::WordBox("band_start")) else { panic!() };
            let shapes: Vec<&Shape> = p.items.iter().filter(|i| i.what == What::WordBox("sign_took")).filter_map(|i| if let Draw::Shape(s) = &i.draw { Some(s) } else { None }).collect();
            let (Shape::Rect { x, y, w: bw, h, .. }, Shape::Edge { thickness, .. }) = (shapes[0], shapes[1]) else { panic!("{shapes:?}") };
            let f = l.size / 84.0;
            assert!((56.0..=64.0).contains(&l.size), "{lang:?}: the sign at {} px", l.size);
            assert!((x + bw / 2.0 - 480.0).abs() < 1e-9 && (l.x - 480.0).abs() < 1e-9, "{lang:?}: centred on x 480");
            assert!(*y >= 34.0, "{lang:?}: top {y}");
            assert!(band_top - (y + h) >= 16.0, "{lang:?}: {} px above the band", band_top - (y + h));
            assert!(gap((*x, *y, *bw, *h), BUTTON) > 0.0, "{lang:?}: the sign box touches the GAMES button");
            assert!((bw - (l.width(layout()) + 48.0 * f)).abs() < 1e-9 && (h - 104.0 * f).abs() < 1e-9, "box smaller by {f}");
            assert!((thickness - 6.0 * f).abs() < 1e-9 && (l.baseline - (y + 80.0 * f)).abs() < 1e-9, "edge and inner space smaller by {f}");
            // English letters from the step of the ladder, Korean letters from their step of 84.
            assert_eq!(l.step, if lang == Lang::Korean { 84 } else { 60 }, "{lang:?}: step");
            assert_eq!(l.colour[..3], SIGN_YELLOW[..3]);
            sign_seen = Some((l.size, l.step, (*x, *y, *bw, *h), band_top - (y + h), gap((*x, *y, *bw, *h), BUTTON), *thickness, l.baseline));
        }
        assert_eq!((band, frame), (ticks, ticks), "{lang:?}: band_start and the frame at every tick");
        assert!(with_sign > 0, "{lang:?}: the sign shows in the loop");
        let (size, step, (x, y, bw, h), to_band, to_button, edge, baseline) = sign_seen.unwrap();
        println!(
            "G26 2.5 {lang:?}: one preview loop of {ticks} ticks: tag_preview drawn 0 times, band_start and the frame {band} and {frame} times, the sign {with_sign} times; sign {size} px from step {step}, box x {x:.1}..{:.1}, y {y:.1}..{:.1} (left, top, right, bottom), edge {edge:.2}, base line {baseline:.1}; {to_band:.1} px above the band, {to_button:.1} px from the GAMES button",
            x + bw,
            y + h
        );
    }
}

#[test]
fn g26_2_5_the_sign_of_a_match_keeps_its_size_place_and_look() {
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let s = check_scenes(&w, layout()).into_iter().find(|s| s.name == "sign_and_will_fall").unwrap();
        let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
        let l = label(&p, "sign_took").unwrap();
        let tw = l.width(layout());
        let shapes: Vec<&Draw> = p.items.iter().filter(|i| i.what == What::WordBox("sign_took")).map(|i| &i.draw).collect();
        let (x, bw) = (480.0 - (tw + 48.0) / 2.0, tw + 48.0);
        let Draw::Shape(Shape::Rect { colour: box_colour, .. }) = shapes[0] else { panic!() };
        assert_eq!(*shapes[0], Draw::Shape(Shape::Rect { x, y: SIGN_TOP, w: bw, h: 104.0, colour: *box_colour }));
        let Draw::Shape(Shape::Edge { colour: edge_colour, .. }) = shapes[1] else { panic!() };
        assert_eq!(*shapes[1], Draw::Shape(Shape::Edge { x, y: SIGN_TOP, w: bw, h: 104.0, thickness: 6.0, colour: *edge_colour }));
        assert_eq!((l.size, l.x, l.baseline, l.centred, l.colour[..3] == SIGN_YELLOW[..3]), (84.0, 480.0, SIGN_TOP + 80.0, true, true));
        assert_eq!((box_colour[..3] == [0, 0, 0], edge_colour[..3] == SIGN_YELLOW[..3]), (true, true));
        assert_eq!(sign_box(tw, false), (x, SIGN_TOP, bw, 104.0));
        println!("G26 2.5 {lang:?}: the sign of a match: {:?} at 84 px, box x {x:.1}..{:.1}, y {SIGN_TOP}..{}, edge 6, base line {}", l.text, x + bw, SIGN_TOP + 104.0, SIGN_TOP + 80.0);
    }
}

// ---- G27 (docs/spec/G27_frontline_swap_down_time_and_seed.md) 2.3 ----

#[test]
fn g27_2_3_the_seconds_over_a_unit_that_is_down_start_at_4() {
    // BIG falls at clock 100; the words over its column count the seconds left, the next whole
    // number up: 4 from L = 240 to 181, 3 at 180, 1 at L = 1.
    let mut m = Match::by_hand(HandSetUp { seed: 1, clock: 90, front: Unit::Big, hp: [10, 800], hits: vec![Hit { clock: 100, size: HitSize::Big }] });
    while m.clock() <= 100 {
        m.step();
    }
    let (look, talk) = (Look::new(), Talk::new());
    let mut seen = Vec::new();
    for (l, secs) in [(240, 4), (181, 4), (180, 3), (61, 2), (60, 1), (1, 1)] {
        while m.down_time(Unit::Big) > l {
            m.step();
        }
        assert_eq!(m.down_time(Unit::Big), l);
        let c = Control::with_match(m.clone(), false);
        for lang in Lang::BOTH {
            let w = Words::of(lang);
            let p = screen(&c, &look, &talk, art(), layout(), &w);
            let down = label(&p, "unit_down").expect("the words over a unit that is down");
            assert_eq!(down.text, w.text("unit_down", &[("secs", frontline_swap::board::words::Value::Whole(secs))]), "{lang:?} L = {l}");
            // Their place and size stay those of G10a.
            assert_eq!(down.size, 22.0);
        }
        seen.push(format!("L={l}:{secs}"));
    }
    println!("G27 2.3: the seconds over BIG while it is down: {}", seen.join(" "));
}

#[test]
fn g27_2_3_the_unit_down_pictures_come_from_earlyfall_when_the_planner_never_falls() {
    use frontline_swap::board::view::view_scenes;
    assert!(frontline_swap::play(DEFAULT_SEED, Autoplayer::Planner).falls().is_empty(), "Planner never falls on the default seed");
    // The match a scene shows, played again by EarlyFall alone up to the same clock.
    let early_fall_to = |m: &Match| {
        let mut alone = Match::new(DEFAULT_SEED);
        alone.press();
        while alone.clock() < m.clock() {
            if Autoplayer::EarlyFall.presses(&alone) {
                alone.press();
            }
            alone.step();
        }
        format!("{:?}", alone.log()) == format!("{:?}", m.log())
    };
    // G9 check 8: a unit down at L = 100.
    let s = view_scenes(DEFAULT_SEED).into_iter().find(|s| s.name == "unit_down_l_100").expect("the scene");
    let m = s.control.real();
    assert!(Unit::BOTH.iter().any(|&u| m.down_time(u) == 100));
    assert!(early_fall_to(m), "the scene is the match of EarlyFall");
    // G8 check 10: the step after the first fall.
    let (_, c) = frontline_swap::board::picture_scenes(DEFAULT_SEED).into_iter().find(|(n, _)| *n == "unit_down").expect("the scene");
    assert!(!c.real().both_stand() && c.real().falls().len() == 1);
    assert!(early_fall_to(c.real()), "the scene is the match of EarlyFall");
    println!(
        "G27 2.3: the default seed {DEFAULT_SEED}: Planner never falls; unit_down_l_100 at clock {} and unit_down at clock {} come from EarlyFall",
        m.clock(),
        c.real().clock()
    );
}

#[test]
fn g27_2_3_the_default_match_ends_without_a_ring_and_the_preview_has_no_fall() {
    // No hit lands in the last 36 steps of the default match, so its end shows no ring.
    let hits = frontline_swap::hits_for_seed(DEFAULT_SEED);
    let last = hits.last().unwrap().clock;
    assert!(last < frontline_swap::MATCH_STEPS - 36, "the last hit lands at {last}");
    let over = word_scenes(DEFAULT_SEED).into_iter().find(|s| s.name == "over").unwrap();
    assert_eq!(over.control.real().phase(), Phase::Over);
    assert_eq!(over.control.real().seed(), DEFAULT_SEED);
    assert_eq!(ring_ticks(&over.look), None, "13_over shows no ring");
    // The preview has no fall in it: over three whole loops nobody falls.
    let mut c = Control::new(DEFAULT_SEED);
    for _ in 0..3 * 111 {
        c.frame(1.0 / 60.0, &[]);
        let p = c.preview().expect("the preview runs");
        assert!(p.rules().falls().is_empty() && p.rules().both_stand());
    }
    println!("G27 2.3: the last hit of seed {DEFAULT_SEED} lands at clock {last}; the end of the match shows no ring; no fall in three loops of the preview");
}

// ---- G34 (docs/spec/G34_preview_rings_and_clean_result_screens.md) 2.1, 2.2 and 2.4 ----

/// The kind of a box of `ring_free_boxes`, for the smallest gap of each kind.
fn kind_of(name: &str) -> &'static str {
    ["unit", "column", "number above the column", "name tag", "word", "number"].into_iter().filter(|k| name.starts_with(k)).max_by_key(|k| k.len()).unwrap_or("other")
}

/// G34 2.1: what is wrong with the preview rings of a screen, by the places, sizes and
/// opacities the game draws with: a ring in a grown box of the words or arrows of the button,
/// or a ring that touches a unit as drawn, a column, the number above it, a name tag or a word
/// outside the button. With the smallest gap of each kind and the smallest gap to the grown
/// boxes.
fn ring_problems(p: &Pictures) -> (Vec<String>, Vec<(&'static str, f64, String)>) {
    let mut problems = Vec::new();
    let mut least: Vec<(&'static str, f64, String)> = Vec::new();
    let mut keep = |kind: &'static str, g: f64, name: &str| match least.iter_mut().find(|(k, ..)| *k == kind) {
        Some(l) if g < l.1 => *l = (kind, g, name.to_string()),
        Some(_) => {}
        None => least.push((kind, g, name.to_string())),
    };
    let boxes = button_word_boxes(p, layout());
    let free = ring_free_boxes(p, art(), opaque(), layout());
    for (k, ring) in preview_ring_bands(p).iter().enumerate() {
        for (name, b) in &boxes {
            let g = ring_gap(ring, grown(*b, RING_BOX_GROW));
            keep("grown box", g, name);
            if g <= 0.0 {
                problems.push(format!("ring {k} lies in the grown box of {name} ({g:.2})"));
            }
        }
        for (name, b) in &free {
            let g = ring_gap(ring, *b);
            keep(kind_of(name), g, name);
            if g <= 0.0 {
                problems.push(format!("ring {k} touches {name} ({g:.2})"));
            }
        }
    }
    (problems, least)
}

#[test]
fn g34_2_1_the_preview_rings_leave_the_button_words_free_and_touch_nothing() {
    use frontline_swap::board::screen::button_box;
    use frontline_swap::board::view::preview_loop;
    let steps = preview_loop();
    assert_eq!(steps.len() as u64, frontline_swap::board::PREVIEW_LOOP_STEPS);
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let mut least: Vec<(&'static str, f64, String, String)> = Vec::new();
        for s in &steps {
            let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
            let rings = preview_ring_bands(&p);
            assert_eq!(rings.len(), 2, "{lang:?} {}: two rings", s.name);
            // At least one ring is there outside the button's box with an opacity above 0.
            let button = button_box(&p).expect("the button");
            assert!(rings.iter().any(|r| r.alpha > 0 && r.leaves(button)), "{lang:?} {}: a ring shows outside the button: {rings:?}", s.name);
            let (problems, gaps) = ring_problems(&p);
            assert!(problems.is_empty(), "{lang:?} {}: {problems:?}", s.name);
            for (kind, g, name) in gaps {
                match least.iter_mut().find(|l| l.0 == kind) {
                    Some(l) if g < l.1 => *l = (kind, g, name, s.name.clone()),
                    Some(_) => {}
                    None => least.push((kind, g, name, s.name.clone())),
                }
            }
        }
        let first = screen(&steps[0].control, &steps[0].look, &steps[0].talk, art(), layout(), &w);
        for (name, b) in button_word_boxes(&first, layout()) {
            let g = grown(b, RING_BOX_GROW);
            println!("G34 2.1 {lang:?}: {name} box x {:.1}, y {:.1}, {:.1} x {:.1}; grown x {:.1}..{:.1}, y {:.1}..{:.1}", b.0, b.1, b.2, b.3, g.0, g.0 + g.2, g.1, g.1 + g.3);
        }
        for kind in ["grown box", "unit", "column", "number above the column", "name tag", "word", "number"] {
            match least.iter().find(|l| l.0 == kind) {
                Some((_, g, name, step)) => println!("G34 2.1 {lang:?}: the smallest gap of a ring to a {kind}: {g:.2} px ({name}, {step})"),
                None => println!("G34 2.1 {lang:?}: no {kind} on the preview screens"),
            }
        }
        for kind in ["grown box", "unit", "column", "number above the column", "name tag", "word"] {
            assert!(least.iter().any(|l| l.0 == kind), "{lang:?}: a {kind} was measured");
        }
    }
    // Two rings made for the test only, on the first step: one put through a name tag, one put
    // through a unit. The same check finds each.
    let w = Words::of(Lang::English);
    let p = screen(&steps[0].control, &steps[0].look, &steps[0].talk, art(), layout(), &w);
    let free = ring_free_boxes(&p, art(), opaque(), layout());
    for kind in ["name tag", "unit"] {
        let (name, b) = free.iter().find(|(n, _)| n.starts_with(kind)).expect("the box");
        let (cx, cy) = (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0);
        let mut q = p.clone();
        q.items.push(Picture { what: What::G8(Part::Ring), draw: Draw::Shape(Shape::Ring { x: cx + 20.0, y: cy, r: 20.0, thickness: 5.0, colour: [110, 200, 255, 255] }) });
        let (problems, _) = ring_problems(&q);
        assert!(problems.iter().any(|m| m.contains(name.as_str())), "a ring through {name}: {problems:?}");
        println!("G34 2.1: a ring made for the test through {name} (centre x {:.1}, y {cy:.1}, radius 20): found: {problems:?}", cx + 20.0);
    }
}

#[test]
fn g34_2_2_the_result_screen_draws_no_column() {
    use frontline_swap::board::screen::{is_column, match_items, result_column_items};
    let names = ["result_crossing", "result_other", "result_nobody", "result_none"];
    let mut scenes: Vec<_> = word_scenes(DEFAULT_SEED).into_iter().filter(|s| names.contains(&s.name.as_str())).collect();
    scenes.push(ring_moment().expect("the moment of G24 2.2").1);
    assert_eq!(scenes.len(), 5);
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        for s in &scenes {
            let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
            // A screen of the match would draw both columns here, so the check can see them.
            let columns = result_column_items(&s.control, &s.look, &s.talk, art(), layout(), &w);
            for u in Unit::BOTH {
                for part in [Part::Column(u), Part::Fill(u), Part::ColumnEdge(u)] {
                    assert!(columns.iter().any(|i| i.what == What::G8(part)), "{lang:?} {}: {part:?} in a screen of the match", s.name);
                }
            }
            // The result screen draws none of them, nor any other part of a column.
            assert!(!p.items.iter().any(|i| is_column(i.what)), "{lang:?} {}: no column drawn", s.name);
            // The background, the units and the hunters stay under the layer.
            let layer = p.items.iter().position(|i| i.what == What::WordBox("result_layer")).unwrap();
            let under: Vec<What> = p.items[..layer].iter().map(|i| i.what).collect();
            assert!(under.contains(&What::G8(Part::Background)));
            let hunters: Vec<What> = match_items(&s.control, &s.look, &s.talk, art(), layout(), &w).items.iter().map(|i| i.what).filter(|w| matches!(w, What::Hunter(_))).collect();
            for want in Unit::BOTH.iter().map(|&u| What::Unit(u)).chain(hunters.iter().copied()) {
                assert!(under.contains(&want), "{lang:?} {}: {want:?} under the layer", s.name);
            }
            println!(
                "G34 2.2 {lang:?} {}: a screen of the match would draw {} parts of the columns ({} columns); drawn on the result screen 0; hunters under the layer {}",
                s.name,
                columns.len(),
                columns.iter().filter(|i| matches!(i.what, What::G8(Part::Column(_)))).count(),
                hunters.len()
            );
        }
    }
    // In a match, in the preview and on the start band the columns stay.
    let w = Words::of(Lang::English);
    let mut seen = 0;
    for s in word_scenes(DEFAULT_SEED).into_iter().filter(|s| s.control.preview().is_some() || s.control.real().phase() != Phase::Over) {
        let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
        for u in Unit::BOTH {
            assert!(p.items.iter().any(|i| i.what == What::G8(Part::Column(u))), "{}: column {u:?}", s.name);
        }
        seen += 1;
    }
    println!("G34 2.2: both columns drawn in {seen} scenes of the preview, the start band and a match");
}

/// A box of a screen that `unit_down` of SMALL may not overlap, by its name.
fn down_others(p: &Pictures, drawn: &Label) -> Vec<(String, (f64, f64, f64, f64))> {
    p.items
        .iter()
        .filter(|i| i.draw != Draw::Label(drawn.clone()))
        .filter_map(|i| {
            let name = match (i.what, &i.draw) {
                (What::G8(Part::Column(Unit::Big)), _) => "the column of BIG".to_string(),
                (What::G8(Part::Hp(u)), _) => format!("the number above the column of {}", u.name()),
                (What::TagPlate(u) | What::Tag(u), _) => format!("name tag {}", u.name()),
                (What::WordBox("sign_took"), _) => "sign".to_string(),
                (_, Draw::Label(l)) => format!("word {}", l.key),
                (w, Draw::Shape(Shape::Text { text, .. })) => format!("number {w:?} {text:?}"),
                _ => return None,
            };
            frontline_swap::board::view::picture_bounds(layout(), &i.draw).map(|b| (name, b))
        })
        .collect()
}

/// G34 2.4: what is wrong with words of `unit_down` of SMALL on a screen: an overlap with the
/// column of BIG, the number above it, or any other word, number, name tag or sign (boxes that
/// only share an edge, to within 0.01 px, do not overlap); a box not whole on the screen; a box
/// that neither overlaps the column of SMALL from left to right nor shares an edge with it.
/// `drawn` is the label of the screen that `words` stands in for. Also the gap to BIG's column.
fn down_problems(p: &Pictures, words: &Label, drawn: &Label) -> (Vec<String>, f64) {
    let b = words.glyph_box(layout()).expect("the box of the words");
    let mut problems = Vec::new();
    let mut big_gap = f64::INFINITY;
    for (name, o) in down_others(p, drawn) {
        let g = gap(b, o);
        if name == "the column of BIG" {
            big_gap = g;
        }
        if g < -0.01 {
            problems.push(format!("overlaps {name} by {:.2} px", -g));
        }
    }
    if b.0 < 0.0 || b.1 < 0.0 || b.0 + b.2 > 960.0 || b.1 + b.3 > 540.0 {
        problems.push(format!("not whole on the screen: {b:?}"));
    }
    let small = p.items.iter().find_map(|i| match (i.what, &i.draw) {
        (What::G8(Part::Column(Unit::Small)), Draw::Shape(Shape::Rect { x, w, .. })) => Some((*x, *x + *w)),
        _ => None,
    });
    let (s0, s1) = small.expect("the column of SMALL");
    let across = (s0 - (b.0 + b.2)).max(b.0 - s1);
    if across > 0.01 {
        problems.push(format!("{across:.2} px away from the column of SMALL from left to right"));
    }
    (problems, big_gap)
}

#[test]
fn g34_2_4_the_words_over_small_while_it_is_down_stay_clear() {
    use frontline_swap::board::screen::down_label;
    use frontline_swap::board::{column_box, down_size, View};
    let started = std::time::Instant::now();
    let sets = Lang::BOTH.map(Words::of);
    #[derive(Default)]
    struct Seen {
        steps: usize,
        moving: usize,
        both_down: usize,
        least_still: Option<(f64, String)>,
        farthest: (f64, String),
        farthest_still: (f64, String),
        g10a_found: usize,
    }
    let mut seen: [Seen; 2] = Default::default();
    let mut matches = 0;
    for seed in std::iter::once(DEFAULT_SEED).chain(1..=60) {
        for player in frontline_swap::autoplay::ALL {
            matches += 1;
            let mut c = Control::new(seed);
            let (mut look, mut talk) = (Look::new(), Talk::new());
            // The box of the words and the two columns at the step before, in each word set.
            let mut before: [Option<((f64, f64, f64, f64), (f64, f64, f64, f64), (f64, f64, f64, f64))>; 2] = [None, None];
            while c.real().phase() != Phase::Over {
                autoplay_frame(&mut c, player);
                look.frame(1.0 / 60.0, &c);
                talk.frame(&look, &c);
                let m = c.real();
                if m.phase() == Phase::Over || m.down_time(Unit::Small) == 0 {
                    before = [None, None];
                    continue;
                }
                let v = View::of(&c);
                let (s_col, b_col) = (column_box(m, v.places, Unit::Small), column_box(m, v.places, Unit::Big));
                for (k, w) in sets.iter().enumerate() {
                    let at = format!("{:?} seed {seed} {} clock {}", w.lang, player.name(), m.clock());
                    let p = screen(&c, &look, &talk, art(), layout(), w);
                    let words = down_label(&v, layout(), w, Unit::Small).expect("SMALL is down");
                    assert!(p.items.iter().any(|i| i.draw == Draw::Label(words.clone())), "{at}: the screen draws the words");
                    let (problems, big_gap) = down_problems(&p, &words, &words);
                    assert!(problems.is_empty(), "{at}: {problems:?}");
                    let b = words.glyph_box(layout()).unwrap();
                    let s = &mut seen[k];
                    s.steps += 1;
                    if m.down_time(Unit::Big) > 0 {
                        s.both_down += 1;
                    }
                    if let Some((pb, ps, pg)) = before[k] {
                        let moved = (b.0 - pb.0).abs().max((b.0 + b.2 - pb.0 - pb.2).abs()).max((b.1 - pb.1).abs());
                        let still = (s_col.0 - ps.0).abs() < 0.1 && (b_col.0 - pg.0).abs() < 0.1;
                        if moved > s.farthest.0 {
                            s.farthest = (moved, at.clone());
                        }
                        if still {
                            assert!(moved < 2.0, "{at}: the words move {moved:.2} px while both columns stand still");
                            if moved > s.farthest_still.0 {
                                s.farthest_still = (moved, at.clone());
                            }
                            if s.least_still.as_ref().is_none_or(|(l, _)| big_gap < *l) {
                                s.least_still = Some((big_gap, at.clone()));
                            }
                        } else {
                            s.moving += 1;
                        }
                    }
                    before[k] = Some((b, s_col, b_col));
                    // The same check with the words put back at the place of G10a.
                    let g10a = Label::left("unit_down", words.text.clone(), words.size, v.places.x(Unit::Small) - down_size(Unit::Small).0 / 2.0 - 26.0, words.baseline, words.colour);
                    if !down_problems(&p, &g10a, &words).0.is_empty() {
                        s.g10a_found += 1;
                    }
                }
            }
        }
    }
    for (k, s) in seen.iter().enumerate() {
        let lang = sets[k].lang;
        assert!(s.steps > 0 && s.moving > 0 && s.both_down > 0, "{lang:?}: steps {}, in a change of places {}, both down {}", s.steps, s.moving, s.both_down);
        assert!(s.g10a_found > 0, "{lang:?}: the check finds the words at the place of G10a");
        let (least, at) = s.least_still.clone().expect("a step with both columns still");
        println!(
            "G34 2.4 {lang:?}: {matches} matches; {} steps with SMALL down looked at, {} of them in a change of places, {} with both units down; the smallest gap to the column of BIG while both columns stand still {least:.2} px ({at}); the farthest the words move in one step {:.2} px ({}), while both columns stand still {:.2} px ({}); with the words at the place of G10a the check fails at {} steps",
            s.steps,
            s.moving,
            s.both_down,
            s.farthest.0,
            s.farthest.1,
            s.farthest_still.0,
            s.farthest_still.1,
            s.g10a_found
        );
    }
    println!("G34 2.4: the test took {:.1} s", started.elapsed().as_secs_f64());
}

#[test]
fn g34_2_4_the_new_pictures_show_small_falling_in_front_and_both_down() {
    use frontline_swap::board::screen::{down_scenes, DOWN_SCENE_STEPS};
    let scenes = down_scenes(DEFAULT_SEED);
    assert_eq!(scenes.len(), DOWN_SCENE_STEPS + 2);
    let first = scenes[0].control.real();
    assert!(first.front() == Unit::Small && first.stands(Unit::Small), "the step before SMALL falls in front");
    for (k, s) in scenes[1..=DOWN_SCENE_STEPS].iter().enumerate() {
        assert_eq!(s.name, format!("small_falls_in_front_{:02}", k + 1));
        assert_eq!(s.control.real().clock(), first.clock() + k as u32 + 1, "one step after the other");
    }
    assert!(!scenes[1].control.real().stands(Unit::Small), "SMALL falls");
    let last = scenes.last().unwrap();
    assert_eq!(last.name, "both_down_slowmash");
    assert!(last.control.real().down_time(Unit::Big) > 0 && last.control.real().down_time(Unit::Small) > 0);
    println!(
        "G34 2.4 new pictures: {} at clock {} to {} (Idle), {} at clock {} (SlowMash)",
        scenes[0].name,
        first.clock(),
        scenes[DOWN_SCENE_STEPS].control.real().clock(),
        last.name,
        last.control.real().clock()
    );
}

// ---- G35 (docs/spec/G35_frontline_swap_result_lines.md) ----

/// The values of a fall line as the screen shows them, in the units of `shown_fall`.
fn g35_values(fix: &frontline_swap::FixLine) -> [i64; 4] {
    use frontline_swap::FixLine;
    match fix {
        FixLine::Crossing(f) | FixLine::Other(f) | FixLine::Nobody(f) => {
            [i64::from(f.clock / 6), i64::from(f.damage), i64::from(f.hp_before / 10), i64::from(f.other_hp.unwrap_or(0) / 10)]
        }
        FixLine::NoFall => panic!("no values without a fall"),
    }
}

/// The lines of `fix_lines` of a fix line as the result screen draws them.
fn g35_lines(fix: &frontline_swap::FixLine, w: &Words, l: &Layout) -> Vec<Label> {
    use frontline_swap::board::screen::{result_labels, FIX_LINE_KEYS};
    result_labels(fix, 0, false, w, l).into_iter().filter(|x| FIX_LINE_KEYS.contains(&x.key)).collect()
}

/// G35 check 1 for one language with a layout: the four cases, each with both units where it
/// names one; every value through its whole range, one value at a time, the others at their
/// longest (by the layout of the game). Every line has all its letters, is drawn at 32 px and
/// is at most 900 px wide; the first line that is not ends the check with its key, its letter
/// and its text. Gives the number of lines looked at and the widest line with its width.
fn g35_check1(w: &Words, l: &Layout) -> Result<(usize, f64, String), String> {
    use frontline_swap::board::screen::{fall_ranges, longest_fall, shown_fall, FALL_CASES};
    use frontline_swap::board::words::{FIT_WIDTH, FIX_SIZE};
    use frontline_swap::FixLine;
    let mut texts = 0;
    let mut widest = (0.0, String::new());
    let mut look = |fix: &FixLine, what: &str| -> Result<(), String> {
        for x in g35_lines(fix, w, l) {
            let (_, missing) = x.quads(l);
            if let Some(c) = missing.first() {
                return Err(format!("{:?} {} of {what}: the letter {c:?} (U+{:04X}) is missing in {:?}", w.lang, x.key, *c as u32, x.text));
            }
            let width = x.width(l);
            if x.size != FIX_SIZE || width > FIT_WIDTH {
                return Err(format!("{:?} {} of {what}: size {} width {width:.1} in {:?}", w.lang, x.key, x.size, x.text));
            }
            texts += 1;
            if width > widest.0 {
                widest = (width, format!("{} of {what}", x.key));
            }
        }
        Ok(())
    };
    for case in FALL_CASES {
        for unit in Unit::BOTH {
            let base = g35_values(&longest_fall(case, unit, w, layout()));
            let ranges = fall_ranges(unit);
            for (k, range) in ranges.iter().enumerate() {
                for &v in range {
                    let mut t = base;
                    t[k] = v;
                    look(&shown_fall(case, unit, t[0], t[1] as i32, t[2], t[3]), &format!("{case} with {}", unit.name()))?;
                }
            }
        }
    }
    look(&FixLine::NoFall, "none")?;
    Ok((texts, widest.0, widest.1))
}

#[test]
fn g35_check1_every_text_of_the_lines_has_its_letters_at_32_px_within_900_px() {
    use frontline_swap::board::screen::longest_fall;
    use frontline_swap::board::words::{is_hangul, word_plan};
    let started = std::time::Instant::now();
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let (texts, width, which) = g35_check1(&w, layout()).unwrap_or_else(|e| panic!("{e}"));
        let longest: Vec<String> = ["crossing", "other", "nobody"]
            .iter()
            .flat_map(|case| Unit::BOTH.map(|u| format!("{case} {}: {:?}", u.name(), g35_values(&longest_fall(case, u, &w, layout())))))
            .collect();
        println!("G35 check 1: {lang:?}: {texts} lines at 32 px, none missing a letter; the widest {which} at {width:.1} px (at most 900); longest values (tenths of a second, damage in tenths, HP, other HP): {}", longest.join("; "));
        // The same check with one letter of these lines taken out of a copy of the plan.
        let first = g35_lines(&longest_fall("other", Unit::Big, &w, layout()), &w, layout()).remove(0);
        let c = first.text.chars().find(|&c| if lang == Lang::Korean { is_hangul(c) } else { c.is_ascii_alphabetic() }).expect("a letter");
        let mut plan = word_plan();
        let entry = plan.iter_mut().find(|(s, _)| *s == first.step).expect("the step of the line");
        assert!(entry.1.contains(&c));
        entry.1.retain(|&x| x != c);
        let stripped = glyph_sheet::build(frontline_swap::board::FONT_BYTES, &plan).expect("sheets").layout;
        let e = g35_check1(&w, &stripped).expect_err("the check fails without the letter");
        assert!(e.contains(&format!("U+{:04X}", c as u32)), "{e}");
        println!("G35 check 1: {lang:?}: with U+{:04X} taken out of step {} of a copy of the plan the check fails: {}", c as u32, first.step, if lang == Lang::English { e } else { format!("... the letter U+{:04X} is missing", c as u32) });
    }
    println!("G35 check 1: the test took {:.1} s", started.elapsed().as_secs_f64());
}

/// Every picture of the picture program in a language: its scenes in its order, then the new
/// pictures of G35 (j). For the checks that do not open a window.
fn g35_all_pictures(w: &Words) -> Vec<(String, Pictures)> {
    use frontline_swap::board::screen::{down_scenes, g35_scenes, longest_cases, with_fix_lines};
    let mut out: Vec<(String, Pictures)> = Vec::new();
    for s in word_scenes(DEFAULT_SEED) {
        out.push((s.name, screen(&s.control, &s.look, &s.talk, art(), layout(), w)));
    }
    for s in page_scenes(DEFAULT_SEED).into_iter().chain(games_scenes(DEFAULT_SEED)) {
        out.push((s.name, page_screen(&s.page, &s.look, &s.talk, art(), layout(), w).0));
    }
    for s in check_scenes(w, layout()) {
        out.push((s.name, screen(&s.control, &s.look, &s.talk, art(), layout(), w)));
    }
    if let Some((_, s)) = ring_moment() {
        out.push((s.name, screen(&s.control, &s.look, &s.talk, art(), layout(), w)));
    }
    for s in down_scenes(DEFAULT_SEED) {
        out.push((s.name, screen(&s.control, &s.look, &s.talk, art(), layout(), w)));
    }
    let rank_12 = g35_scenes(DEFAULT_SEED).into_iter().find(|s| s.name == "g35_rank_12_after_ok_90").expect("the scene");
    let base = page_screen(&rank_12.page, &rank_12.look, &rank_12.talk, art(), layout(), w).0;
    for (case, fix) in longest_cases(w, layout()) {
        out.push((format!("result_longest_{case}"), with_fix_lines(&base, &fix, w, layout())));
    }
    out
}

#[test]
fn g35_check2_no_letter_is_missing_in_any_word_or_number_of_any_picture() {
    use frontline_swap::board::text_quads;
    let started = std::time::Instant::now();
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let pictures = g35_all_pictures(&w);
        let (mut words, mut numbers) = (0, 0);
        for (name, p) in &pictures {
            for i in &p.items {
                match &i.draw {
                    Draw::Label(l) => {
                        let (_, missing) = l.quads(layout());
                        assert!(missing.is_empty(), "{lang:?} {name} {}: missing {missing:?}", l.key);
                        words += 1;
                    }
                    Draw::Shape(s @ Shape::Text { .. }) => {
                        let (_, _, missing) = text_quads(layout(), s).expect("a text");
                        assert!(missing.is_empty(), "{lang:?} {name} {:?}: missing {missing:?}", i.what);
                        numbers += 1;
                    }
                    _ => {}
                }
            }
        }
        println!("G35 check 2: {lang:?}: {} pictures, {words} words and {numbers} numbers, no letter missing", pictures.len());
    }
    println!("G35 check 2: the test took {:.1} s", started.elapsed().as_secs_f64());
}

/// A screen with the lines of `fix_lines` and the last line at the given places.
fn g35_at_places(p: &Pictures, fix: &frontline_swap::FixLine, w: &Words, places: &frontline_swap::board::screen::ResultPlaces) -> Pictures {
    use frontline_swap::board::screen::{result_labels_at, FIX_LINE_KEYS};
    let moved = |k: &str| FIX_LINE_KEYS.contains(&k) || k == "res_again" || k == "res_enter_name";
    let mut q = p.clone();
    q.items.retain(|i| !matches!(i.what, What::Word(k) if moved(k)));
    for l in result_labels_at(fix, 0, true, w, layout(), places).into_iter().filter(|l| moved(l.key)) {
        q.items.push(Picture { what: What::Word(l.key), draw: Draw::Label(l) });
    }
    q
}

#[test]
fn g35_check3_the_lines_keep_their_gaps_and_the_keypad_hides_them() {
    use frontline_swap::board::screen::{
        fall_lines, fix_lines, g35_scenes, g35_scenes_named, longest_cases, longest_fall, lowest_keypad_letter, result_gaps, result_line_boxes, result_places,
        with_fix_lines, FALL_CASES, LAST_LINE_ABOVE, LAST_LINE_BELOW, MINE_LINE_BELOW, RESULT_LINE_GAP, UNDER_KEYPAD_HIDDEN,
    };
    use frontline_swap::board::scores::NAME_MAX;
    // The gaps with a limit of their own, by their names (MINE_LINE_BELOW and LAST_LINE_BELOW
    // are both 16 px).
    let kind = |g: &Gap| -> &'static str {
        if g.a == "board_mine (lowest letters)" {
            "mine"
        } else if g.a == "next_line (lowest letters)" {
            "above"
        } else if g.b == "the bottom of the screen" {
            "below"
        } else if g.a.starts_with("board row ") && g.b.starts_with("board row ") {
            "rows"
        } else {
            "lines"
        }
    };
    use frontline_swap::FixLine;
    let started = std::time::Instant::now();
    let scenes: Vec<_> = page_scenes(DEFAULT_SEED).into_iter().chain(g35_scenes(DEFAULT_SEED)).collect();
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let shown = |name: &str| {
            let s = scenes.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("scene {name}"));
            page_screen(&s.page, &s.look, &s.talk, art(), layout(), &w).0
        };
        // The name that reaches lowest: its letter from a measurement of every letter of the
        // keypad, drawn as board_mine is and as the name of a row of the BEST 3 box is.
        let wide = shown("g35_rank_12_after_ok_90");
        let (low, reach) = lowest_keypad_letter(label(&wide, "board_mine").expect("board_mine"), layout());
        let (row_low, row_reach) = lowest_keypad_letter(label(&wide, "board_name").expect("a row"), layout());
        assert_eq!(row_low, low, "{lang:?}: the same letter reaches lowest in board_mine and in a row");
        let low_name: String = std::iter::repeat_n(low, NAME_MAX).collect();
        println!(
            "G35 check 3: {lang:?}: the letter of the keypad that reaches lowest: {low}, {reach:.1} px under the base line in board_mine and {row_reach:.1} px in a row of the BEST 3 box; the name {low_name}"
        );
        let low_scenes = g35_scenes_named(DEFAULT_SEED, &low_name, Some(&low_name));
        let shown_low = |name: &str| {
            let s = low_scenes.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("scene {name}"));
            page_screen(&s.page, &s.look, &s.talk, art(), layout(), &w).0
        };
        let mut fixes: Vec<(String, FixLine)> = Vec::new();
        for case in FALL_CASES {
            for u in Unit::BOTH {
                fixes.push((format!("{case} with {}", u.name()), longest_fall(case, u, &w, layout())));
            }
        }
        fixes.push(("none".to_string(), FixLine::NoFall));
        // The kinds of screen: without board_mine, with it (rank 12, the name of eight W, the
        // widest), each with res_again and with res_enter_name; and with it under the name that
        // reaches lowest, that name also in every row of the BEST 3 box over it.
        let kinds = [
            ("result_with_name", false, "res_again", false),
            ("result_0_other_rows", false, "res_enter_name", false),
            ("g35_rank_12_after_ok_90", true, "res_again", false),
            ("g35_rank_12_enter_name", true, "res_enter_name", false),
            ("g35_rank_12_after_ok_90", true, "res_again", true),
            ("g35_rank_12_enter_name", true, "res_enter_name", true),
        ];
        // The lines of the screen with three lines and with two (rank 12, board_mine, res_again),
        // the cases at their longest: base line and box of the letters of each.
        for (case, fix) in longest_cases(&w, layout()) {
            let q = with_fix_lines(&shown("g35_rank_12_after_ok_90"), &fix, &w, layout());
            let lines: Vec<String> = labels(&q)
                .iter()
                .filter(|l| !l.key.starts_with("board_") || l.key == "board_mine" || l.key == "board_title")
                .filter_map(|l| l.glyph_box(layout()).map(|b| format!("{} base {} size {:.0} step {} box y {:.1}..{:.1} x {:.1}..{:.1}", l.key, l.baseline, l.size, l.step, b.1, b.1 + b.3, b.0, b.0 + b.2)))
                .collect();
            println!("G35 lines: {lang:?} {case}: {}", lines.join("; "));
        }
        let mut least: Option<(Gap, String)> = None;
        let (mut above, mut below) = (f64::MAX, f64::MAX);
        // The least space under board_mine by name (false: eight W, true: the lowest) and number
        // of lines; over board_mine to the row of the BEST 3 box over it, by name; between two
        // rows of the box with the lowest name.
        let mut mine_free: Vec<(f64, bool, usize)> = Vec::new();
        let mut over_mine: Vec<(f64, bool)> = Vec::new();
        let mut rows = f64::MAX;
        let mut measured = 0;
        for (name, mine, last, lowest) in kinds {
            let p = if lowest { shown_low(name) } else { shown(name) };
            assert_eq!(label(&p, "board_mine").is_some(), mine, "{lang:?} {name}: board_mine");
            if mine {
                let text = &label(&p, "board_mine").unwrap().text;
                assert!(text.contains("12"), "{lang:?} {name}: rank 12 in {text:?}");
                if last == "res_again" {
                    let typed = if lowest { low_name.as_str() } else { "WWWWWWWW" };
                    assert!(text.contains(typed), "{lang:?} {name}: the name {typed} in {text:?}");
                }
            }
            if lowest {
                let names: Vec<&str> = labels(&p).iter().filter(|l| l.key == "board_name").map(|l| l.text.as_str()).collect();
                assert!(names.len() == 3 && names.iter().all(|n| *n == low_name), "{lang:?} {name}: {low_name} in each row: {names:?}");
            }
            assert!(label(&p, last).is_some(), "{lang:?} {name}: {last}");
            for (what, fix) in &fixes {
                let q = with_fix_lines(&p, fix, &w, layout());
                let gaps = result_gaps(&q, layout());
                assert_eq!(gaps.iter().any(|g| kind(g) == "mine"), mine, "{lang:?} {name} {what}: the gap under board_mine is counted when it shows");
                for g in gaps {
                    measured += 1;
                    if lowest && kind(&g) == "rows" {
                        // Not claimed with the name that reaches lowest: the rows of the BEST 3
                        // box do not move in this part (a known difference of part 42).
                        rows = rows.min(g.gap);
                        continue;
                    }
                    assert!(g.ok(), "{lang:?} {name} {what}: {}", g.line());
                    if g.a == "board row 3" && g.b == "board_mine" {
                        match over_mine.iter_mut().find(|(_, l)| *l == lowest) {
                            Some(m) => m.0 = m.0.min(g.gap),
                            None => over_mine.push((g.gap, lowest)),
                        }
                    }
                    match kind(&g) {
                        "above" => above = above.min(g.gap),
                        "below" => below = below.min(g.gap),
                        "mine" => {
                            let n = fix_lines(fix, &w).len();
                            match mine_free.iter_mut().find(|(_, l, k)| *l == lowest && *k == n) {
                                Some(m) => m.0 = m.0.min(g.gap),
                                None => mine_free.push((g.gap, lowest, n)),
                            }
                        }
                        _ => {
                            if least.as_ref().is_none_or(|(l, _)| g.gap < l.gap) {
                                least = Some((g.clone(), format!("{name}, {what}")));
                            }
                        }
                    }
                }
            }
        }
        let (g, at) = least.expect("gaps");
        mine_free.sort_by_key(|m| (m.1, std::cmp::Reverse(m.2)));
        assert_eq!(mine_free.len(), 4, "{lang:?}: the space under board_mine with three lines and with two, with each name");
        assert_eq!(over_mine.len(), 2, "{lang:?}: the space over board_mine with each name");
        assert!(rows < f64::MAX, "{lang:?}: the space between two rows with the lowest name");
        // Less than 4 px may stay there, as before this part, but the letters never touch.
        assert!(rows > 0.0, "{lang:?}: two rows with {low_name} touch: {rows:.1} px");
        let named = |lowest: bool| if lowest { low_name.clone() } else { "WWWWWWWW".to_string() };
        println!(
            "G35 check 3: {lang:?}: {measured} gaps, all pass but those between two rows of the BEST 3 box with {low_name} (not claimed); the smallest of 4 px: {} in {at}; under board_mine at least {} ({MINE_LINE_BELOW}); over the last line at least {above:.1} px ({LAST_LINE_ABOVE}), under it at least {below:.1} px ({LAST_LINE_BELOW})",
            g.line(),
            mine_free.iter().map(|(f, l, n)| format!("{f:.1} px with {n} lines and {}", named(*l))).collect::<Vec<_>>().join(", ")
        );
        // For the printed line only: the name in the row of the BEST 3 box right over board_mine,
        // as the scenes of each name have it.
        let over_row = |lowest: bool| {
            let p = if lowest { shown_low("g35_rank_12_after_ok_90") } else { shown("g35_rank_12_after_ok_90") };
            labels(&p).iter().filter(|l| l.key == "board_name").max_by(|a, b| a.baseline.total_cmp(&b.baseline)).map(|l| l.text.clone()).unwrap_or_default()
        };
        println!(
            "G35 check 3: {lang:?}: over board_mine to the row of the BEST 3 box over it at least {} ({RESULT_LINE_GAP}); between two rows of the box with {low_name} in the upper one at least {rows:.1} px (not claimed)",
            over_mine
                .iter()
                .map(|(f, l)| format!("{f:.1} px with {} or no name yet in board_mine and {} in the row over it", named(*l), over_row(*l)))
                .collect::<Vec<_>>()
                .join("; ")
        );
        // fall_none: two lines that stand together, where the middle of the three is.
        let top_bottom = |ls: &[Label]| {
            let boxes: Vec<_> = ls.iter().map(|l| l.glyph_box(layout()).unwrap()).collect();
            (boxes[0].1, boxes.last().map(|b| b.1 + b.3).unwrap())
        };
        let two = g35_lines(&FixLine::NoFall, &w, layout());
        assert_eq!(two.len(), 2);
        let (t2, b2) = top_bottom(&two);
        let d2 = two[1].baseline - two[0].baseline;
        for (what, fix) in fixes.iter().filter(|(_, f)| *f != FixLine::NoFall) {
            let three = g35_lines(fix, &w, layout());
            assert_eq!(three.len(), 3);
            let d3 = three[2].baseline - three[1].baseline;
            let (t3, b3) = top_bottom(&three);
            let (m2, m3) = ((t2 + b2) / 2.0, (t3 + b3) / 2.0);
            assert!((d2 - d3).abs() <= 1.0, "{lang:?} {what}: {d2} and {d3}");
            assert!((m2 - m3).abs() <= 2.0, "{lang:?} {what}: middle {m2:.2} and {m3:.2}");
            if what.starts_with("other with BIG") {
                println!("G35 check 3: {lang:?}: fall_none on two lines {d2} px apart from base line to base line, the last two after a fall {d3} px; middle of the two {m2:.2}, of the three ({what}) {m3:.2}, {:.2} px apart", (m2 - m3).abs());
            }
        }
        // The keypad over the result screen draws none of these lines; after OK they are back
        // at once, and res_again 1.5 s after OK as before.
        for name in ["keypad_empty", "keypad_refused_ok", "keypad_8_letters_w", "g35_rank_12_keypad"] {
            let p = shown(name);
            assert!(p.items.iter().any(|i| i.what == What::WordBox("result_layer")), "{name}: over the result screen");
            let left: Vec<&str> = keys(&p).into_iter().filter(|k| UNDER_KEYPAD_HIDDEN.contains(k)).collect();
            assert!(left.is_empty(), "{lang:?} {name}: {left:?}");
        }
        let after = |n: u32| shown(&format!("g35_rank_12_after_ok_{n}"));
        for k in ["fall_line", "next_line"] {
            assert!(label(&after(1), k).is_some(), "{lang:?} {k} back at once");
        }
        assert!(label(&after(1), "res_again").is_none() && label(&after(80), "res_again").is_none(), "{lang:?}: no res_again before 1.5 s");
        assert!(label(&after(90), "res_again").is_some(), "{lang:?}: res_again at 1.5 s");
        // The same check on four copies of the places, each failing only at its limit, with the
        // name that reaches lowest in board_mine and in the rows over it (the gaps between two
        // rows are not claimed).
        let p = shown_low("g35_rank_12_after_ok_90");
        let cases = longest_cases(&w, layout());
        let fix = &cases.iter().find(|(c, _)| *c == "other").unwrap().1;
        let base = result_places(lang, 3);
        let gaps_at = |places: &frontline_swap::board::screen::ResultPlaces| -> Vec<Gap> {
            result_gaps(&g35_at_places(&p, fix, &w, places), layout()).into_iter().filter(|g| kind(g) != "rows").collect()
        };
        assert!(gaps_at(&base).iter().all(Gap::ok), "{lang:?}: the copy at the places of the game passes");
        let boxes = result_line_boxes(&g35_at_places(&p, fix, &w, &base), layout());
        let b = |k: &str| boxes.iter().find(|(n, _)| n == k).unwrap().1;
        let (mine, fall, rest, next, again) = (b("board_mine"), b("fall_line"), b("fall_rest"), b("next_line"), b("res_again"));
        let mut copies = Vec::new();
        let mut moved = base.clone();
        moved.fix[1] -= rest.1 - (fall.1 + fall.3) - 3.0;
        copies.push(("fall_rest moved up to 3 px under fall_line", moved, RESULT_LINE_GAP, "lines"));
        let mut moved = base.clone();
        moved.again -= again.1 - (next.1 + next.3) - 23.0;
        copies.push(("res_again moved up to 23 px under next_line", moved, LAST_LINE_ABOVE, "above"));
        let mut moved = base.clone();
        moved.again += 540.0 - (again.1 + again.3) - 15.0;
        copies.push(("res_again moved down to 15 px over the bottom", moved, LAST_LINE_BELOW, "below"));
        let mut moved = base.clone();
        let up = fall.1 - (mine.1 + mine.3) - 15.0;
        for y in &mut moved.fix {
            *y -= up;
        }
        copies.push(("the three lines moved up together to 15 px under board_mine, the last line in its place", moved, MINE_LINE_BELOW, "mine"));
        for (what, places, limit, which) in copies {
            let failed: Vec<Gap> = gaps_at(&places).into_iter().filter(|g| !g.ok()).collect();
            assert!(!failed.is_empty(), "{lang:?} {what}: the check fails");
            assert!(failed.iter().all(|g| g.least == limit && kind(g) == which), "{lang:?} {what}: only at {limit} ({which}): {failed:?}");
            println!("G35 check 3: {lang:?}: {what}: fails only at {limit} px: {}", failed.iter().map(Gap::line).collect::<Vec<_>>().join("; "));
        }
        // The break of a fall text: at the first colon, the space after it on neither line.
        assert_eq!(fall_lines("Fall to fix, at 1.0 s: a 6 hit"), ("Fall to fix, at 1.0 s:".to_string(), "a 6 hit".to_string()));
    }
    println!("G35 check 3: the test took {:.1} s", started.elapsed().as_secs_f64());
}

// ---- G37 (docs/spec/G37_frontline_swap_next_hit_words.md): the health numbers, the numbers of
// the hits and `will_fall`, taken from the screens as the game draws them ----

mod g37 {
    use super::{art, layout, opaque};

    use frontline_swap::board::screen::{check_scenes, down_label, gap, screen, union, Talk};
    use frontline_swap::board::view::{picture_bounds, picture_hit_coming_in, preview_loop, Draw, Look, Pictures, What};
    use frontline_swap::board::words::{word_plan, Label, Lang, Words};
    use frontline_swap::board::{autoplay_frame, bounds, column_box, hp_text, mark_kind, step_for, text_quads, MarkKind, Part, Rgba, Shape, View, FONT_BYTES, SCREEN_H, SCREEN_W};
    use frontline_swap::control::{Control, Places, Press};
    use frontline_swap::{Autoplayer, HandSetUp, Hit, HitSize, Match, Phase, Unit, DEFAULT_SEED};
    use glyph_sheet::Layout;

    type Area = (f64, f64, f64, f64);

    // The values of section 2 of the spec.
    const HP_SIZE: f64 = 30.0;
    const DAMAGE_SIZE: f64 = 30.0;
    const FALL_PLATE: Rgba = [205, 28, 28, 255];
    const FALL_PLATE_H: f64 = 40.0;
    const FALL_SIDE: f64 = 6.0;
    const SIGN_ABOVE: f64 = 8.0;
    // As before this step, in the preview and on the start band (G8 5.2 and 5.3, G9 section 5).
    const EARLIER_HP_SIZE: f64 = 18.0;
    const EARLIER_DAMAGE_SIZE: f64 = 22.0;
    const HP_COLOUR: Rgba = [200, 200, 208, 255];
    const WHITE: Rgba = [255, 255, 255, 255];
    const DAMAGE_PLATE: Rgba = [0, 0, 0, 153];
    /// Boxes that share only an edge, to within this, do not overlap.
    const EDGE: f64 = 0.01;

    /// The size of `will_fall`: 38 px, Korean 40.
    fn fall_size(lang: Lang) -> f64 {
        if lang == Lang::Korean {
            40.0
        } else {
            38.0
        }
    }

    /// One of the things of section 2.3 on a screen.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Kind {
        Hp(Unit),
        Damage(usize),
        Fall,
        Down(Unit),
        Sign,
        Tag(Unit),
        /// A pop-up word, by its place in the drawing order of the pop-up words.
        Pop(usize),
    }

    fn name(k: Kind) -> String {
        match k {
            Kind::Hp(u) => format!("the health number of {}", u.name()),
            Kind::Damage(i) => format!("the number of hit {i}"),
            Kind::Fall => "will_fall".to_string(),
            Kind::Down(u) => format!("unit_down of {}", u.name()),
            Kind::Sign => "the sign".to_string(),
            Kind::Tag(u) => format!("the name tag of {}", u.name()),
            Kind::Pop(k) => format!("pop-up word {k}"),
        }
    }

    /// The three things of this step.
    fn ours(k: Kind) -> bool {
        matches!(k, Kind::Hp(_) | Kind::Damage(_) | Kind::Fall)
    }

    /// The things that never overlap each other (section 2.3, first line).
    fn never(k: Kind) -> bool {
        !matches!(k, Kind::Pop(_))
    }

    fn overlaps(a: Area, b: Area) -> bool {
        gap(a, b) < -EDGE
    }

    /// A thing with its box (the box of its letters as drawn, with its plate if it has one) and
    /// the place of its last item in the drawing order.
    #[derive(Clone, Copy, Debug)]
    struct Thing {
        kind: Kind,
        area: Area,
        last: usize,
    }

    /// The kind of an item of a screen, but the pop-up words.
    fn kind_of(what: What, draw: &Draw, downs: &[(Unit, Label)]) -> Option<Kind> {
        Some(match (what, draw) {
            (What::G8(Part::Hp(u)), _) => Kind::Hp(u),
            (What::G8(Part::Damage(i)) | What::DamagePlate(i), _) => Kind::Damage(i),
            (What::Word("will_fall") | What::WordBox("will_fall"), _) => Kind::Fall,
            (What::Word("unit_down"), Draw::Label(l)) => Kind::Down(downs.iter().find(|(_, d)| d == l).map(|(u, _)| *u).expect("unit_down of a unit that is down")),
            (What::Word("sign_took") | What::WordBox("sign_took"), _) => Kind::Sign,
            (What::TagPlate(u) | What::Tag(u), _) => Kind::Tag(u),
            _ => return None,
        })
    }

    fn downs(c: &Control, w: &Words) -> Vec<(Unit, Label)> {
        let v = View::of(c);
        Unit::BOTH.iter().filter_map(|&u| down_label(&v, layout(), w, u).map(|l| (u, l))).collect()
    }

    /// The things of a screen, each once, in the order of their first item.
    fn things(p: &Pictures, c: &Control, w: &Words) -> Vec<Thing> {
        let downs = downs(c, w);
        let mut out: Vec<Thing> = Vec::new();
        let mut pops = 0;
        for (k, i) in p.items.iter().enumerate() {
            let kind = match i.what {
                What::Word("pop_both" | "pop_fell" | "pop_back") => {
                    pops += 1;
                    Kind::Pop(pops)
                }
                _ => match kind_of(i.what, &i.draw, &downs) {
                    Some(kind) => kind,
                    None => continue,
                },
            };
            let Some(b) = picture_bounds(layout(), &i.draw) else { continue };
            match out.iter_mut().find(|t| t.kind == kind) {
                Some(t) => {
                    t.area = union(t.area, b);
                    t.last = k;
                }
                None => out.push(Thing { kind, area: b, last: k }),
            }
        }
        out
    }

    /// The columns of a screen (their backs, which hold the fill, marks and edge).
    fn columns(p: &Pictures) -> Vec<(Unit, Area)> {
        p.items
            .iter()
            .filter_map(|i| match (i.what, &i.draw) {
                (What::G8(Part::Column(u)), Draw::Shape(Shape::Rect { x, y, w, h, .. })) => Some((u, (*x, *y, *w, *h))),
                _ => None,
            })
            .collect()
    }

    /// The pictures of the units and the hunters (the non-transparent part of the frame as drawn)
    /// and the blocks of the hits, with their place in the drawing order.
    fn pictures_drawn(p: &Pictures) -> Vec<(usize, String, Area)> {
        p.items
            .iter()
            .enumerate()
            .filter_map(|(k, i)| {
                let sprite = |s: &frontline_swap::board::view::Sprite| art().clip(s.clip).and_then(|d| opaque().on_screen(s, d));
                let (n, b) = match (i.what, &i.draw) {
                    (What::Unit(u), Draw::Sprite(s)) => (format!("the picture of {}", u.name()), sprite(s)?),
                    (What::Hunter(n), Draw::Sprite(s)) => (format!("hunter {n}"), sprite(s)?),
                    (What::Outline(n), Draw::Sprite(s)) => (format!("the outline of hunter {n}"), sprite(s)?),
                    (What::G8(Part::Hit(n)), Draw::Shape(Shape::Rect { x, y, w, h, .. })) => (format!("the block of hit {n}"), (*x, *y, *w, *h)),
                    _ => return None,
                };
                Some((k, n, b))
            })
            .collect()
    }

    /// The letters of a text that the glyph sheets do not hold, and a text drawn from the letters
    /// of a smaller size.
    fn letters_of_text(s: &Shape, bad: &mut Vec<String>) {
        let Shape::Text { text, size, .. } = s else { return };
        let Some((step, _, missing)) = text_quads(layout(), s) else { return };
        if f64::from(step) < *size {
            bad.push(format!("letters: {text:?} at {size} px is drawn from the letters of {step} px"));
        }
        for ch in missing {
            bad.push(format!("letters: {ch:?} of {text:?} at {step} px was not made while loading"));
        }
    }

    /// The right edge of "38" at 30 px with its plate, from its pen: the widest number of a hit.
    fn widest_damage() -> f64 {
        let s = Shape::Text { text: "38".to_string(), size: DAMAGE_SIZE, x: 0.0, baseline: 0.0, centred: false, colour: WHITE };
        let b = bounds(layout(), &s).expect("the box of 38");
        b.0 + b.2 + 3.0
    }

    /// What one step shows, for the counts of check 1.
    #[derive(Default)]
    struct Facts {
        changing: bool,
        small_over_big: bool,
        hits: usize,
        down: bool,
        fall: Option<Unit>,
        pop_depth: Option<f64>,
        /// F3: the plate of `will_fall` over the picture of a big hunter or its outline: the unit
        /// in front, the most steps before the hit of such a hunter, and how far the plate reaches
        /// down into the box of that hunter, in px.
        covers_big_hunter: Option<(Unit, u32, f64)>,
        /// For each of the three: the smallest gap of that step and between what.
        least: Vec<(&'static str, f64, String)>,
    }

    /// Check 1 on one screen: the size, colour, place and letters of the three things (the
    /// first list), and the limits of section 2.3 and of the sign (the second list).
    fn check_screen(p: &Pictures, c: &Control, w: &Words) -> (Vec<String>, Vec<String>, Facts) {
        let v = View::of(c);
        let m = v.m;
        let mut look = Vec::new();
        let mut bad = Vec::new();
        let mut f = Facts::default();
        let in_match = c.preview().is_none() && m.phase() == Phase::Walking;
        let cols = columns(p);

        // The health numbers: 30 px for a unit that stands in a match, else as before; colour and
        // place as before.
        for u in Unit::BOTH {
            let want = if in_match && m.stands(u) { HP_SIZE } else { EARLIER_HP_SIZE };
            let Some(&(_, (cx, cy, _, _))) = cols.iter().find(|(c, _)| *c == u) else {
                look.push(format!("no column of {}", u.name()));
                continue;
            };
            let mut seen = 0;
            for i in p.items.iter().filter(|i| i.what == What::G8(Part::Hp(u))) {
                let Draw::Shape(s @ Shape::Text { text, size, x, baseline, centred, colour }) = &i.draw else { continue };
                seen += 1;
                let got = (text.clone(), *size, *x, *baseline, *centred, *colour);
                let exp = (hp_text(m.hp(u)), want, cx + 15.0, cy - 6.0, true, HP_COLOUR);
                if got != exp {
                    look.push(format!("health number of {}: {got:?}, not {exp:?}", u.name()));
                }
                letters_of_text(s, &mut look);
            }
            if seen == 0 {
                look.push(format!("no health number of {}", u.name()));
            }
        }

        // The numbers of the hits: 30 px in a match, 22 px before it; colour, base line and
        // plate as before; 1 px right of the left edge of the block, or farther left near the
        // right edge only.
        let hits = m.hits_in_view();
        let room = widest_damage();
        for (i, hit) in hits.iter().enumerate() {
            let Some(Draw::Shape(Shape::Rect { x: left, y: top, .. })) = p.find(What::G8(Part::Hit(i))) else {
                look.push(format!("no block of hit {i}"));
                continue;
            };
            let Some(Draw::Shape(s @ Shape::Text { text, size, x, baseline, centred, colour })) = p.find(What::G8(Part::Damage(i))) else {
                look.push(format!("no number of hit {i}"));
                continue;
            };
            let want = if in_match { DAMAGE_SIZE } else { EARLIER_DAMAGE_SIZE };
            let got = (text.clone(), *size, *baseline, *centred, *colour);
            let exp = ((hit.size.damage() / 10).to_string(), want, top - 6.0, false, WHITE);
            if got != exp {
                look.push(format!("number of hit {i}: {got:?}, not {exp:?}"));
            }
            let at = left + 1.0;
            let shifted_ok = in_match && *x < at && at + room > SCREEN_W && *x >= SCREEN_W - room - 1.0 && *x + room <= SCREEN_W;
            if *x != at && !shifted_ok {
                look.push(format!("number of hit {i}: pen at x {x}, the block at {left}"));
            }
            letters_of_text(s, &mut look);
            if let Some(b) = bounds(layout(), s) {
                let want = Shape::Rect { x: b.0 - 3.0, y: b.1 - 2.0, w: b.2 + 6.0, h: b.3 + 4.0, colour: DAMAGE_PLATE };
                match p.find(What::DamagePlate(i)) {
                    Some(Draw::Shape(plate)) if *plate == want => {}
                    other => look.push(format!("plate of hit {i}: {other:?}, not {want:?}")),
                }
            }
        }

        // `will_fall`: only in a match, at the same steps as before; white at 38 px (Korean 40)
        // on the red plate, 40 px high, 6 px free left and right of the letters; the left edge 40
        // px right of the left edge of the column of the unit in front at the front place, the
        // lower edge 6 px above the top of that column.
        let front = m.front();
        let falls = in_match && m.stands(front) && hits.first().is_some_and(|h| mark_kind(m.hp(front), h.size.damage()) == MarkKind::Falls);
        let plate = p.find(What::WordBox("will_fall"));
        let word = p.items.iter().find_map(|i| match (i.what, &i.draw) {
            (What::Word("will_fall"), Draw::Label(l)) => Some(l),
            _ => None,
        });
        match (falls, plate, word) {
            (false, None, None) => {}
            (true, Some(Draw::Shape(Shape::Rect { x, y, w: pw, h, colour })), Some(l)) => {
                let (col_x, col_y, _, _) = column_box(m, Places::at_rest(front), front);
                let exp = (col_x + 40.0, col_y - 6.0 - FALL_PLATE_H, FALL_PLATE_H, FALL_PLATE);
                if (*x, *y, *h, *colour) != exp {
                    look.push(format!("plate of will_fall: {:?}, not {exp:?}", (*x, *y, *h, *colour)));
                }
                let size = fall_size(w.lang);
                let got = (l.text.clone(), l.size, l.colour);
                let exp = (w.text("will_fall", &[]), size, WHITE);
                if got != exp {
                    look.push(format!("will_fall: {got:?}, not {exp:?}"));
                }
                if f64::from(l.step) < l.size {
                    look.push(format!("letters: will_fall at {} px is drawn from the letters of {} px", l.size, l.step));
                }
                for ch in l.quads(layout()).1 {
                    look.push(format!("letters: {ch:?} of will_fall at {} px was not made while loading", l.step));
                }
                match l.glyph_box(layout()) {
                    Some(g) => {
                        let (free_left, free_right) = (g.0 - x, (x + pw) - (g.0 + g.2));
                        if (free_left - FALL_SIDE).abs() > EDGE || (free_right - FALL_SIDE).abs() > EDGE || g.1 < *y || g.1 + g.3 > y + h {
                            look.push(format!("will_fall: letters {g:?} on the plate {:?}", (*x, *y, *pw, *h)));
                        }
                    }
                    None => look.push("will_fall: no letters".to_string()),
                }
            }
            (falls, plate, word) => look.push(format!("will_fall: should show {falls}, plate {plate:?}, words {word:?}")),
        }
        if !in_match {
            return (look, bad, f);
        }

        // Section 2.3, in a match.
        let ts = things(p, c, w);
        let at_rest = Places::at_rest(front);
        f.changing = Unit::BOTH.iter().any(|&u| (v.places.x(u) - at_rest.x(u)).abs() > EDGE);
        f.hits = hits.len();
        f.down = !m.both_stand();
        f.fall = falls.then_some(front);
        for (k, a) in ts.iter().enumerate() {
            for b in &ts[k + 1..] {
                if never(a.kind) && never(b.kind) && overlaps(a.area, b.area) {
                    bad.push(format!("{} overlaps {} by {:.2} px", name(a.kind), name(b.kind), -gap(a.area, b.area)));
                }
            }
        }
        if let (Some(Draw::Shape(Shape::Rect { y: sy, h: sh, .. })), Some(Draw::Shape(Shape::Rect { y: fy, .. }))) = (p.find(What::WordBox("sign_took")), p.find(What::WordBox("will_fall"))) {
            let g = fy - (sy + sh);
            f.least.push(("will_fall", g, "the plate of will_fall to the sign above it".to_string()));
            if g < SIGN_ABOVE {
                bad.push(format!("the sign ends {g:.2} px above the plate of will_fall (at least {SIGN_ABOVE})"));
            }
        }
        for t in ts.iter().filter(|t| ours(t.kind)) {
            let mut least: Option<(f64, String)> = None;
            for (u, col) in &cols {
                let allowed = t.kind == Kind::Hp(Unit::Small) && *u == Unit::Big && f.changing;
                if overlaps(t.area, *col) {
                    if allowed {
                        f.small_over_big = true;
                        continue;
                    }
                    bad.push(format!("{} over the column of {}", name(t.kind), u.name()));
                }
                if !allowed && least.as_ref().is_none_or(|(l, _)| gap(t.area, *col) < *l) {
                    least = Some((gap(t.area, *col), format!("the column of {}", u.name())));
                }
            }
            for o in ts.iter().filter(|o| never(o.kind) && o.kind != t.kind) {
                if least.as_ref().is_none_or(|(l, _)| gap(t.area, o.area) < *l) {
                    least = Some((gap(t.area, o.area), name(o.kind)));
                }
            }
            let group = match t.kind {
                Kind::Hp(_) => "health number",
                Kind::Damage(_) => "number of a hit",
                _ => "will_fall",
            };
            if let Some((g, other)) = least {
                f.least.push((group, g, format!("{} to {other}", name(t.kind))));
            }
        }
        for t in ts.iter().filter(|t| never(t.kind)) {
            if matches!(t.kind, Kind::Damage(i) if picture_hit_coming_in(p, i)) {
                continue;
            }
            let b = t.area;
            if b.0 < 0.0 || b.1 < 0.0 || b.0 + b.2 > SCREEN_W || b.1 + b.3 > SCREEN_H {
                bad.push(format!("{} not whole on the screen: {b:?}", name(t.kind)));
            }
        }
        for pop in ts.iter().filter(|t| matches!(t.kind, Kind::Pop(_))) {
            for t in ts.iter().filter(|t| ours(t.kind) || matches!(t.kind, Kind::Down(_))) {
                if !overlaps(pop.area, t.area) {
                    continue;
                }
                if t.kind == Kind::Down(Unit::Small) {
                    bad.push(format!("{} over unit_down of SMALL", name(pop.kind)));
                    continue;
                }
                let depth = -gap(pop.area, t.area);
                f.pop_depth = Some(f.pop_depth.map_or(depth, |d: f64| d.max(depth)));
                if pop.last < t.last {
                    bad.push(format!("{} drawn under {}", name(pop.kind), name(t.kind)));
                }
            }
        }
        for (k, n, b) in pictures_drawn(p) {
            for t in ts.iter().filter(|t| ours(t.kind)) {
                if k > t.last && overlaps(b, t.area) {
                    bad.push(format!("{n} drawn over {}", name(t.kind)));
                }
            }
        }
        // F3: the plate over a big hunter (its picture or its outline, as drawn), and how many
        // steps before its hit.
        if let Some(fall) = ts.iter().find(|t| t.kind == Kind::Fall) {
            let hits = m.hits_in_view();
            for i in &p.items {
                let (What::Hunter(n) | What::Outline(n), Draw::Sprite(s)) = (i.what, &i.draw) else { continue };
                let Some(b) = art().clip(s.clip).and_then(|d| opaque().on_screen(s, d)) else { continue };
                if let Some(hit) = hits.get(n).filter(|h| h.size == HitSize::Big && overlaps(fall.area, b)) {
                    let steps = hit.clock - m.clock();
                    let depth = fall.area.1 + fall.area.3 - b.1;
                    f.covers_big_hunter = Some(f.covers_big_hunter.map_or((m.front(), steps, depth), |(u, s, d)| (u, s.max(steps), d.max(depth))));
                }
            }
        }
        (look, bad, f)
    }

    /// The counts of check 1 in one word set.
    #[derive(Default)]
    struct Seen {
        steps: usize,
        before: usize,
        changing: usize,
        small_over_big: usize,
        two_hits: usize,
        down: usize,
        fall_big: usize,
        fall_small: usize,
        pop_steps: usize,
        pop_deepest: Option<(f64, String)>,
        /// F3, for BIG and for SMALL in front: the steps at which the plate of `will_fall` covers
        /// a big hunter, and the most steps before the hit at which it does (where it begins).
        cover_steps: [usize; 2],
        cover_most: [Option<(u32, String)>; 2],
        /// And the farthest the plate reaches down into the box of such a hunter, in px.
        cover_deepest: [Option<(f64, String)>; 2],
        least: Vec<(&'static str, f64, String)>,
        /// The first problem of each kind (the words before its first colon or number), and
        /// how many there were.
        first: Vec<String>,
        problems: usize,
    }

    impl Seen {
        fn add(&mut self, at: &str, problems: Vec<String>, f: Facts, in_match: bool) {
            for s in problems {
                self.problems += 1;
                let kind: String = s.chars().take_while(|c| *c != ':' && !c.is_ascii_digit()).collect();
                if self.first.len() < 40 && !self.first.iter().any(|p| p.starts_with(&kind)) {
                    self.first.push(format!("{kind}{} ({at})", &s[kind.len()..]));
                }
            }
            if !in_match {
                self.before += 1;
                return;
            }
            self.steps += 1;
            self.changing += usize::from(f.changing);
            self.small_over_big += usize::from(f.small_over_big);
            self.two_hits += usize::from(f.hits >= 2);
            self.down += usize::from(f.down);
            self.fall_big += usize::from(f.fall == Some(Unit::Big));
            self.fall_small += usize::from(f.fall == Some(Unit::Small));
            if let Some(d) = f.pop_depth {
                self.pop_steps += 1;
                if self.pop_deepest.as_ref().is_none_or(|(l, _)| d > *l) {
                    self.pop_deepest = Some((d, at.to_string()));
                }
            }
            if let Some((front, steps, depth)) = f.covers_big_hunter {
                let k = usize::from(front == Unit::Small);
                self.cover_steps[k] += 1;
                if self.cover_most[k].as_ref().is_none_or(|(s, _)| steps > *s) {
                    self.cover_most[k] = Some((steps, at.to_string()));
                }
                if self.cover_deepest[k].as_ref().is_none_or(|(d, _)| depth > *d) {
                    self.cover_deepest[k] = Some((depth, at.to_string()));
                }
            }
            for (group, g, what) in f.least {
                match self.least.iter_mut().find(|(k, ..)| *k == group) {
                    Some(l) if g < l.1 => *l = (group, g, format!("{what} ({at})")),
                    Some(_) => {}
                    None => self.least.push((group, g, format!("{what} ({at})"))),
                }
            }
        }

        fn merge(&mut self, o: Seen) {
            self.steps += o.steps;
            self.before += o.before;
            self.changing += o.changing;
            self.small_over_big += o.small_over_big;
            self.two_hits += o.two_hits;
            self.down += o.down;
            self.fall_big += o.fall_big;
            self.fall_small += o.fall_small;
            self.pop_steps += o.pop_steps;
            if let Some((d, at)) = o.pop_deepest {
                if self.pop_deepest.as_ref().is_none_or(|(l, _)| d > *l) {
                    self.pop_deepest = Some((d, at));
                }
            }
            for k in 0..2 {
                self.cover_steps[k] += o.cover_steps[k];
                if let Some((s, at)) = o.cover_most[k].clone() {
                    if self.cover_most[k].as_ref().is_none_or(|(l, _)| s > *l) {
                        self.cover_most[k] = Some((s, at));
                    }
                }
                if let Some((d, at)) = o.cover_deepest[k].clone() {
                    if self.cover_deepest[k].as_ref().is_none_or(|(l, _)| d > *l) {
                        self.cover_deepest[k] = Some((d, at));
                    }
                }
            }
            for (group, g, what) in o.least {
                match self.least.iter_mut().find(|(k, ..)| *k == group) {
                    Some(l) if g < l.1 => *l = (group, g, what),
                    Some(_) => {}
                    None => self.least.push((group, g, what)),
                }
            }
            self.problems += o.problems;
            for s in o.first {
                let kind: String = s.chars().take_while(|c| *c != ':' && !c.is_ascii_digit()).collect();
                if self.first.len() < 40 && !self.first.iter().any(|p| p.starts_with(&kind)) {
                    self.first.push(s);
                }
            }
        }
    }

    /// One step of check 1 in one word set.
    fn look_at(seen: &mut Seen, c: &Control, look: &Look, talk: &Talk, w: &Words, at: String) {
        let p = screen(c, look, talk, art(), layout(), w);
        let (mut problems, bad, f) = check_screen(&p, c, w);
        problems.extend(bad);
        let in_match = c.preview().is_none() && c.real().phase() == Phase::Walking;
        seen.add(&at, problems, f, in_match);
    }

    /// One whole match of `player` on `seed`, then the start band after it, in both word sets.
    fn one_match(seed: u64, player: Autoplayer, sets: &[Words; 2]) -> [Seen; 2] {
        let mut seen: [Seen; 2] = Default::default();
        let mut c = Control::new(seed);
        let (mut look, mut talk) = (Look::new(), Talk::new());
        while c.real().phase() != Phase::Over {
            autoplay_frame(&mut c, player);
            look.frame(1.0 / 60.0, &c);
            talk.frame(&look, &c);
            if c.preview().is_some() || c.real().phase() != Phase::Walking {
                continue;
            }
            for (k, w) in sets.iter().enumerate() {
                look_at(&mut seen[k], &c, &look, &talk, w, format!("seed {seed} {} clock {}", player.name(), c.real().clock()));
            }
        }
        c.frame(1.5, &[]);
        look.frame(1.5, &c);
        talk.frame(&look, &c);
        c.frame(1.0 / 60.0, &[Press::Pointer]);
        look.frame(1.0 / 60.0, &c);
        talk.frame(&look, &c);
        assert_eq!((c.preview().is_none(), c.real().phase()), (true, Phase::Ready), "seed {seed} {}: the start band after the match", player.name());
        for (k, w) in sets.iter().enumerate() {
            look_at(&mut seen[k], &c, &look, &talk, w, format!("seed {seed} {} start band after the match", player.name()));
        }
        seen
    }

    /// A state set up by hand at match clock 600 (view clock 1000), BIG in front with 30 HP and
    /// SMALL behind at full health, two big hits 30 and 69 steps away, and the sign of a big
    /// hit that BIG blocked 12 ticks before: `will_fall` over BIG under the sign.
    fn two_hits_and_the_sign() -> (Control, Look, Talk) {
        let m = Match::by_hand(HandSetUp {
            seed: DEFAULT_SEED,
            clock: 600,
            front: Unit::Big,
            hp: [300, Unit::Small.full_hp()],
            hits: vec![Hit { clock: 630, size: HitSize::Big }, Hit { clock: 669, size: HitSize::Big }],
        });
        (Control::with_match(m, false), Look::given(1000, [Some(988), None], [Some(988), None]), Talk::given(1000, &[], false))
    }

    /// The screen with every item of one thing moved by (dx, dy), for the checks that the check
    /// can fail.
    fn moved(p: &Pictures, c: &Control, w: &Words, kind: Kind, dx: f64, dy: f64) -> Pictures {
        let downs = downs(c, w);
        let mut q = p.clone();
        for i in &mut q.items {
            if kind_of(i.what, &i.draw, &downs) != Some(kind) {
                continue;
            }
            match &mut i.draw {
                Draw::Shape(Shape::Text { x, baseline, .. }) => {
                    *x += dx;
                    *baseline += dy;
                }
                Draw::Shape(Shape::Rect { x, y, .. } | Shape::Edge { x, y, .. }) => {
                    *x += dx;
                    *y += dy;
                }
                Draw::Label(l) => {
                    l.x += dx;
                    l.baseline += dy;
                }
                _ => {}
            }
        }
        q
    }

    fn area_of(p: &Pictures, c: &Control, w: &Words, kind: Kind) -> Area {
        things(p, c, w).into_iter().find(|t| t.kind == kind).unwrap_or_else(|| panic!("{} shows", name(kind))).area
    }

    #[test]
    fn g37_check1_the_three_things_in_whole_matches_the_preview_and_the_start_band() {
        let started = std::time::Instant::now();
        let sets = Lang::BOTH.map(Words::of);
        let jobs: Vec<(u64, Autoplayer)> = std::iter::once(DEFAULT_SEED).chain(1..=60).flat_map(|s| frontline_swap::autoplay::ALL.map(|p| (s, p))).collect();
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 4);
        let chunk = jobs.len().div_ceil(threads);
        let words = &sets;
        let results: Vec<Vec<[Seen; 2]>> = std::thread::scope(|scope| {
            let handles: Vec<_> = jobs.chunks(chunk).map(|part| scope.spawn(move || part.iter().map(|&(s, p)| one_match(s, p, words)).collect::<Vec<_>>())).collect();
            handles.into_iter().map(|h| h.join().expect("a thread of check 1")).collect()
        });
        let mut seen: [Seen; 2] = Default::default();
        for job in results.into_iter().flatten() {
            for (k, s) in job.into_iter().enumerate() {
                seen[k].merge(s);
            }
        }
        // One loop of the preview, every step.
        for s in preview_loop() {
            for (k, w) in sets.iter().enumerate() {
                look_at(&mut seen[k], &s.control, &s.look, &s.talk, w, format!("preview {}", s.name));
            }
        }
        let secs = started.elapsed().as_secs_f64();
        for (k, s) in seen.iter().enumerate() {
            let lang = sets[k].lang;
            for line in &s.first {
                println!("G37 check 1 {lang:?}: {line}");
            }
            assert_eq!(s.problems, 0, "{lang:?}: {} problems, the first of each kind above: {:?}", s.problems, s.first);
            let mut least = s.least.clone();
            least.sort_by_key(|(g, ..)| *g);
            for (group, g, what) in &least {
                println!("G37 check 1 {lang:?}: the smallest gap of the {group}: {g:.2} px, {what}");
            }
            let (deep, deep_at) = s.pop_deepest.clone().unwrap_or((0.0, "-".to_string()));
            println!(
                "G37 check 1 {lang:?}: {} matches; {} steps of a match looked at, {} of them in a change of places, at {} of those the health number of SMALL over the column of BIG; {} with two hits or more, {} with a unit down, {} with will_fall and BIG in front, {} with will_fall and SMALL in front; {} steps of the preview and the start band; a pop-up word over one of the three or unit_down of BIG at {} steps, the deepest {deep:.2} px ({deep_at})",
                jobs.len(),
                s.steps,
                s.changing,
                s.small_over_big,
                s.two_hits,
                s.down,
                s.fall_big,
                s.fall_small,
                s.before,
                s.pop_steps
            );
            for (k, front) in ["BIG", "SMALL"].iter().enumerate() {
                let most = s.cover_most[k].as_ref().map_or("never".to_string(), |(steps, at)| format!("from {steps} steps before the hit on ({at})"));
                let deepest = s.cover_deepest[k].as_ref().map_or(String::new(), |(d, at)| format!("; the plate reaches at most {d:.2} px down into the box of the hunter ({at})"));
                println!("G37 check 1 {lang:?}: the plate of will_fall over a big hunter with {front} in front: at {} steps, {most}{deepest}", s.cover_steps[k]);
            }
            for (what, n) in [("in a change of places", s.changing), ("SMALL over the column of BIG", s.small_over_big), ("two hits", s.two_hits), ("a unit down", s.down), ("will_fall over BIG", s.fall_big), ("will_fall over SMALL", s.fall_small)] {
                assert!(n > 0, "{lang:?}: no step {what}");
            }
        }

        // The check can fail: each of the three moved onto its neighbour, and the plate 7 px
        // below the sign, for this test only.
        let (c, look, talk) = two_hits_and_the_sign();
        for w in &sets {
            let p = screen(&c, &look, &talk, art(), layout(), w);
            let (problems, bad, _) = check_screen(&p, &c, w);
            assert!(problems.is_empty() && bad.is_empty(), "{:?}: {problems:?} {bad:?}", w.lang);
            for (what, onto) in [(Kind::Hp(Unit::Big), Kind::Fall), (Kind::Fall, Kind::Hp(Unit::Big)), (Kind::Damage(0), Kind::Damage(1))] {
                let (a, b) = (area_of(&p, &c, w, what), area_of(&p, &c, w, onto));
                let q = moved(&p, &c, w, what, b.0 - a.0, b.1 - a.1);
                let (_, bad, _) = check_screen(&q, &c, w);
                let found: Vec<&String> = bad.iter().filter(|s| s.contains(" overlaps ") && s.contains(&name(what)) && s.contains(&name(onto))).collect();
                assert!(!found.is_empty(), "{:?}: {} moved onto {} is not found: {bad:?}", w.lang, name(what), name(onto));
                println!("G37 check 1 {:?}: {} moved onto {}: found: {}", w.lang, name(what), name(onto), found[0]);
            }
            let Some(Draw::Shape(Shape::Rect { y: sy, h: sh, .. })) = p.find(What::WordBox("sign_took")) else { panic!("the sign shows") };
            let fall = area_of(&p, &c, w, Kind::Fall);
            let q = moved(&p, &c, w, Kind::Fall, 0.0, sy + sh + 7.0 - fall.1);
            let (_, bad, _) = check_screen(&q, &c, w);
            assert_eq!(bad, vec![format!("the sign ends 7.00 px above the plate of will_fall (at least {SIGN_ABOVE})")], "{:?}", w.lang);
            println!("G37 check 1 {:?}: the plate of will_fall 7 px below the sign (moved up by {:.2} px): found by that limit alone: {}", w.lang, fall.1 - (sy + sh + 7.0), bad[0]);
        }
        println!("G37 check 1: the test took {secs:.1} s ({threads} threads) for the matches, the start bands and the preview");
    }

    /// The hardest cases of check 2, set up by hand at match clock 600 and stepped one frame of
    /// 1/60 s at a time until the match has gone on for `steps` steps: (name, match, look).
    fn hardest_cases() -> Vec<(&'static str, Match, Look, u32)> {
        let set_up = |front: Unit, hp: [i32; 2], hits: Vec<Hit>| Match::by_hand(HandSetUp { seed: DEFAULT_SEED, clock: 600, front, hp, hits });
        let big = |clock: u32| Hit { clock, size: HitSize::Big };
        // The rules put the hits of a match at least 39 steps apart: after a hit at t the next
        // comes 100 - f x 62 / 1000 + (0 to 29) steps later, f = t x 1000 / 2700 is at most 999.
        let close = vec![big(700), big(739)];
        let none = Look::given(1000, [None, None], [None, None]);
        let sign = Look::given(1000, [Some(988), None], [Some(988), None]);
        vec![
            ("BIG 120 in front, SMALL 1, two hits of 38 39 steps apart", set_up(Unit::Big, [1200, 10], close.clone()), none.clone(), 150),
            ("SMALL 80 in front, BIG 1, two hits of 38 39 steps apart", set_up(Unit::Small, [10, 800], close), none.clone(), 150),
            ("will_fall over BIG at 38 with the sign, then BIG down with the sign", set_up(Unit::Big, [380, 800], vec![big(630)]), sign, 300),
            ("will_fall over SMALL at 38, then SMALL down beside BIG at 120", set_up(Unit::Small, [1200, 380], vec![big(630)]), none, 300),
        ]
    }

    /// What one step of a hardest case shows, for the moments that the name of the case promises.
    struct Moment {
        hp: [i32; 2],
        hits: usize,
        fall: Option<Unit>,
        sign: bool,
        down: [bool; 2],
    }

    /// One hardest case stepped `steps` steps (or until the match is no longer walking), each step
    /// checked against the limits: its moments and the line of check 2 that it prints.
    fn run_case(w: &Words, case: &str, m: Match, look: &Look, steps: u32) -> (Vec<Moment>, String) {
        let mut c = Control::with_match(m, false);
        let talk = Talk::given(1000, &[], false);
        let mut least: Vec<(&'static str, f64, String)> = Vec::new();
        let (mut fall, mut down, mut sign, mut two) = (0, 0, 0, 0);
        let mut moments = Vec::new();
        for k in 0..=steps {
            let p = screen(&c, look, &talk, art(), layout(), w);
            let (problems, bad, f) = check_screen(&p, &c, w);
            assert!(problems.is_empty() && bad.is_empty(), "{:?} {case}, step {k}: {problems:?} {bad:?}", w.lang);
            fall += usize::from(f.fall.is_some());
            down += usize::from(f.down);
            two += usize::from(f.hits >= 2);
            let shows_sign = p.find(What::WordBox("sign_took")).is_some();
            sign += usize::from(shows_sign);
            let m = c.real();
            moments.push(Moment {
                hp: [m.hp(Unit::Big), m.hp(Unit::Small)],
                hits: f.hits,
                fall: f.fall,
                sign: shows_sign,
                down: [!m.stands(Unit::Big), !m.stands(Unit::Small)],
            });
            for (group, g, what) in f.least {
                match least.iter_mut().find(|(n, ..)| *n == group) {
                    Some(l) if g < l.1 => *l = (group, g, format!("{what} at step {k}")),
                    Some(_) => {}
                    None => least.push((group, g, format!("{what} at step {k}"))),
                }
            }
            if c.real().phase() != Phase::Walking {
                break;
            }
            c.frame(1.0 / 60.0, &[]);
        }
        let gaps: Vec<String> = least.iter().map(|(g, d, what)| format!("{g} {d:.2} px ({what})")).collect();
        let line = format!("G37 check 2 {:?}: {case}: steps with will_fall {fall}, with a unit down {down}, with the sign {sign}, with two hits {two}; the smallest gaps: {}", w.lang, gaps.join("; "));
        (moments, line)
    }

    /// The moments that the name of hardest case `case` (its place in `hardest_cases`) promises
    /// and that did not come: each at least once, two things named together at the same step, and
    /// "later" after the step of the first moment.
    fn moments_missing(case: usize, steps: &[Moment]) -> Vec<&'static str> {
        let first = |ok: &dyn Fn(&Moment) -> bool| steps.iter().position(ok);
        let later = |after: Option<usize>, ok: &dyn Fn(&Moment) -> bool| after.is_some_and(|a| steps[a + 1..].iter().any(ok));
        let mut out = Vec::new();
        let mut need = |came: bool, what: &'static str| {
            if !came {
                out.push(what);
            }
        };
        match case {
            0 => {
                need(first(&|s| s.hp == [1200, 10]).is_some(), "the numbers 120 of BIG and 1 of SMALL at one step");
                need(first(&|s| s.hits >= 2 && s.hp[0] == 1200).is_some(), "two hits in view while BIG is at 120");
            }
            1 => {
                need(first(&|s| s.hp == [10, 800]).is_some(), "the numbers 80 of SMALL and 1 of BIG at one step");
                need(first(&|s| s.hits >= 2 && s.hp[1] == 800).is_some(), "two hits in view while SMALL is at 80");
            }
            2 => {
                let at = first(&|s| s.fall == Some(Unit::Big) && s.hp[0] == 380 && s.sign);
                need(at.is_some(), "will_fall over BIG at 38 with the sign");
                need(later(at, &|s| s.down[0] && s.sign), "later BIG down with the sign");
            }
            _ => {
                let at = first(&|s| s.fall == Some(Unit::Small) && s.hp[1] == 380);
                need(at.is_some(), "will_fall over SMALL at 38");
                need(later(at, &|s| s.down[1] && s.hp[0] == 1200), "later SMALL down beside the number 120 of BIG");
            }
        }
        out
    }

    #[test]
    fn g37_check2_the_hardest_cases_keep_the_limits() {
        for w in Lang::BOTH.map(Words::of) {
            for (k, (case, m, look, steps)) in hardest_cases().into_iter().enumerate() {
                let (moments, line) = run_case(&w, case, m, &look, steps);
                println!("{line}");
                let missing = moments_missing(k, &moments);
                assert!(missing.is_empty(), "{:?} {case}: these moments did not come: {missing:?}", w.lang);
            }
            // The check can fail: a copy of the last case cut off after 20 steps, before its hit
            // (30 steps away) fells SMALL, for this test only.
            let (case, m, look, _) = hardest_cases().pop().expect("the last case");
            let (moments, _) = run_case(&w, case, m, &look, 20);
            assert_eq!(moments_missing(3, &moments), vec!["later SMALL down beside the number 120 of BIG"], "{:?}", w.lang);
            println!("G37 check 2 {:?}: {case}, cut off after 20 steps: found: the moment \"later SMALL down beside the number 120 of BIG\" did not come", w.lang);
            // `will_fall` beside every health number at which it can show (1 to 38: a big hit of
            // 38 fells a unit with 38 or less), with each unit in front: the gap between the two.
            for front in Unit::BOTH {
                let mut least: Option<(f64, String)> = None;
                for hp in 1..=380 {
                    let mut hps = [Unit::Big.full_hp(), Unit::Small.full_hp()];
                    hps[if front == Unit::Big { 0 } else { 1 }] = hp;
                    let m = Match::by_hand(HandSetUp { seed: DEFAULT_SEED, clock: 600, front, hp: hps, hits: vec![Hit { clock: 630, size: HitSize::Big }] });
                    let c = Control::with_match(m, false);
                    let (look, talk) = (Look::given(1000, [None, None], [None, None]), Talk::given(1000, &[], false));
                    let p = screen(&c, &look, &talk, art(), layout(), &w);
                    let (problems, bad, f) = check_screen(&p, &c, &w);
                    assert!(problems.is_empty() && bad.is_empty() && f.fall == Some(front), "{:?} {} at {hp}: {problems:?} {bad:?}", w.lang, front.name());
                    let g = gap(area_of(&p, &c, &w, Kind::Fall), area_of(&p, &c, &w, Kind::Hp(front)));
                    if least.as_ref().is_none_or(|(l, _)| g < *l) {
                        least = Some((g, hp_text(hp)));
                    }
                }
                let (g, text) = least.expect("measured");
                println!("G37 check 2 {:?}: will_fall over {} beside each health number from 1 to 38: the smallest gap {g:.2} px, at {text:?}", w.lang, front.name());
            }
        }
    }

    /// The texts of the three things as the game draws them: `will_fall` from a screen of a
    /// match, the health numbers 0 to 120 and the numbers of the hits 6, 16 and 38 at 30 px.
    fn g37_texts(w: &Words) -> Vec<(String, u16)> {
        let s = check_scenes(w, layout()).into_iter().find(|s| s.name == "sign_and_will_fall").expect("the scene of the sign and will_fall");
        let p = screen(&s.control, &s.look, &s.talk, art(), layout(), w);
        let fall = p
            .items
            .iter()
            .find_map(|i| match (i.what, &i.draw) {
                (What::Word("will_fall"), Draw::Label(l)) => Some((l.text.clone(), l.step)),
                _ => None,
            })
            .expect("will_fall shows");
        let mut out = vec![fall];
        out.extend((0..=120).chain([6, 16, 38]).map(|n: i32| (n.to_string(), step_for(HP_SIZE))));
        out
    }

    /// The letters of those texts that a layout does not hold, each with its text and step.
    fn missing_letters(l: &Layout, texts: &[(String, u16)]) -> Vec<String> {
        let mut out = Vec::new();
        for (text, step) in texts {
            for ch in text.chars().filter(|c| !c.is_whitespace()) {
                if !l.glyph(*step, ch).is_some_and(|g| g.place.is_some()) {
                    out.push(format!("{ch:?} of {text:?} at {step} px"));
                }
            }
        }
        out
    }

    #[test]
    fn g37_check3_no_letter_is_missing_and_none_comes_from_a_smaller_size() {
        let l = layout();
        // What the letters cost (check 8), and the numbers of the hits at 30 px from their pen:
        // 38 reaches farthest to the right.
        let right: Vec<(&str, f64, f64)> = ["6", "16", "38"]
            .iter()
            .map(|t| {
                let s = Shape::Text { text: t.to_string(), size: DAMAGE_SIZE, x: 0.0, baseline: 0.0, centred: false, colour: WHITE };
                let b = bounds(l, &s).expect("a box");
                (*t, b.0, b.0 + b.2)
            })
            .collect();
        println!(
            "G37 check 3: {} letters of the plan, with those that have no pixels, on {} sheet(s) of {:?}; at 30 px from the pen: {}; the widest with its plate {:.2} px",
            l.glyphs().len(),
            l.sheets().len(),
            l.sheets(),
            right.iter().map(|(t, a, b)| format!("{t}: x {a:.2} to {b:.2}")).collect::<Vec<_>>().join(", "),
            widest_damage()
        );
        assert!(right.iter().all(|(_, _, r)| *r <= right[2].2), "38 reaches farthest: {right:?}");
        // The room the game keeps at the right edge for a number of a hit is that of 38 with its
        // plate, to the next whole px.
        let room = frontline_swap::board::DAMAGE_ROOM;
        assert!(room >= widest_damage() && room < widest_damage() + 1.0 && room.fract() == 0.0, "room {room}, 38 with its plate {}", widest_damage());
        // Section 2.4: no sheet wider or higher than 2048 px.
        for &(sw, sh) in l.sheets() {
            assert!(sw <= 2048 && sh <= 2048, "a sheet of {sw} x {sh}");
        }
        for w in Lang::BOTH.map(Words::of) {
            let texts = g37_texts(&w);
            let missing = missing_letters(l, &texts);
            assert!(missing.is_empty(), "{:?}: {missing:?}", w.lang);
            let (fall, step) = &texts[0];
            assert!(f64::from(*step) >= fall_size(w.lang), "{:?}: will_fall from the letters of {step} px", w.lang);
            println!("G37 check 3 {:?}: will_fall {fall:?} from the letters of {step} px, the numbers from {} px; {} texts, no letter missing", w.lang, step_for(HP_SIZE), texts.len());
            // For this test only: one letter of will_fall, and the digit 8 at 30 px, taken out.
            let gone = fall.chars().find(|c| !c.is_whitespace()).expect("a letter");
            for (out_step, out_ch) in [(*step, gone), (step_for(HP_SIZE), '8')] {
                let plan: Vec<(u16, Vec<char>)> = word_plan().into_iter().map(|(s, chars)| (s, chars.into_iter().filter(|c| (s, *c) != (out_step, out_ch)).collect())).collect();
                let less = glyph_sheet::build(FONT_BYTES, &plan).expect("the sheets without it").layout;
                let found = missing_letters(&less, &texts);
                assert!(!found.is_empty() && found.iter().all(|s| s.starts_with(&format!("{out_ch:?} of "))), "{:?}: {out_ch:?} at {out_step} px taken out: {found:?}", w.lang);
                println!("G37 check 3 {:?}: {out_ch:?} at {out_step} px taken out: {} found, the first {}", w.lang, found.len(), found[0]);
            }
        }
    }
}
