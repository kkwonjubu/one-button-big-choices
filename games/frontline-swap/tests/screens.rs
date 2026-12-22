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
            for key in ["res_title", "res_distance", "fall_line", "next_line", "res_counts", "res_again"] {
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
