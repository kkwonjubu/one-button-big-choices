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
        // G38 F4: the bars (with the HP in them) in place of the columns and their numbers.
        for want in ["bar BIG", "bar SMALL"] {
            assert!(gaps.iter().any(|g| g.a == "name line box" && g.b == want && g.least == 6.0), "{want}");
        }
        let near: Vec<String> = gaps.iter().filter(|g| g.a == "name line box" && g.least == 6.0).map(|g| format!("{} {:.1}", g.b, g.gap)).collect();
        println!("G19 2.2 {lang:?}: name line box {NAME_LINE_BOX:?} to the bars: {near:?}");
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
            // Under the layer the match would show the bars, the tags and the button (G38 F4: a
            // unit that is down has no number, so its empty bar and field are looked at).
            let has_hp = s.control.real().stands(Unit::Big);
            let bar_want = if has_hp { What::G8(Part::Hp(Unit::Big)) } else { What::G8(Part::Field(Unit::Big)) };
            for want in [bar_want, What::G8(Part::Bar(Unit::Big)), What::G8(Part::Button), What::G8(Part::ButtonEdge), What::G8(Part::Arrow), What::Word("btn_swap"), What::Word("btn_hint")] {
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
            assert_eq!(columns.len(), 2, "{lang:?} {}: two bars (G38 F4)", s.name);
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
                "G24 2.1 {lang:?} {}: box {NAME_LINE_BOX:?}, name_line {} px on base line {}, glyph box {:?}; band line to box at least {:.1} px; box to a bar at least {:.1} px; space inside the edge left {:.1}, top {:.1}, right {:.1}, bottom {:.1}",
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
    ["unit", "bar", "name tag", "word", "number"].into_iter().filter(|k| name.starts_with(k)).max_by_key(|k| k.len()).unwrap_or("other")
}

/// G34 2.1: what is wrong with the preview rings of a screen, by the places, sizes and
/// opacities the game draws with: a ring in a grown box of the words or arrows of the button,
/// or a ring that touches a unit as drawn, a bar with the HP in it (G38 F4), a name tag or a
/// word outside the button. With the smallest gap of each kind and the smallest gap to the grown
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
        for kind in ["grown box", "unit", "bar", "name tag", "word", "number"] {
            match least.iter().find(|l| l.0 == kind) {
                Some((_, g, name, step)) => println!("G34 2.1 {lang:?}: the smallest gap of a ring to a {kind}: {g:.2} px ({name}, {step})"),
                None => println!("G34 2.1 {lang:?}: no {kind} on the preview screens"),
            }
        }
        for kind in ["grown box", "unit", "bar", "name tag", "word"] {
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
    use frontline_swap::board::screen::{is_bar, match_items, result_bar_items};
    let names = ["result_crossing", "result_other", "result_nobody", "result_none"];
    let mut scenes: Vec<_> = word_scenes(DEFAULT_SEED).into_iter().filter(|s| names.contains(&s.name.as_str())).collect();
    scenes.push(ring_moment().expect("the moment of G24 2.2").1);
    assert_eq!(scenes.len(), 5);
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        for s in &scenes {
            let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
            // A screen of the match would draw both bars here, so the check can see them: of a
            // unit that stands its bar, field and fill, of a unit that is down its empty bar and
            // field (G38 F4).
            let columns = result_bar_items(&s.control, &s.look, &s.talk, art(), layout(), &w);
            let stand: Vec<Unit> = Unit::BOTH.into_iter().filter(|&u| s.control.real().stands(u)).collect();
            for u in Unit::BOTH {
                let parts: &[Part] = if stand.contains(&u) { &[Part::Bar(u), Part::Field(u), Part::Fill(u)] } else { &[Part::Bar(u), Part::Field(u)] };
                for &part in parts {
                    assert!(columns.iter().any(|i| i.what == What::G8(part)), "{lang:?} {}: {part:?} in a screen of the match", s.name);
                }
            }
            // The result screen draws none of them, nor any other part of a bar.
            assert!(!p.items.iter().any(|i| is_bar(i.what)), "{lang:?} {}: no bar drawn", s.name);
            // The background, the units and the hunters stay under the layer.
            let layer = p.items.iter().position(|i| i.what == What::WordBox("result_layer")).unwrap();
            let under: Vec<What> = p.items[..layer].iter().map(|i| i.what).collect();
            assert!(under.contains(&What::G8(Part::Background)));
            let hunters: Vec<What> = match_items(&s.control, &s.look, &s.talk, art(), layout(), &w).items.iter().map(|i| i.what).filter(|w| matches!(w, What::Hunter(_))).collect();
            for want in Unit::BOTH.iter().map(|&u| What::Unit(u)).chain(hunters.iter().copied()) {
                assert!(under.contains(&want), "{lang:?} {}: {want:?} under the layer", s.name);
            }
            println!(
                "G34 2.2 {lang:?} {}: standing {:?}; a screen of the match would draw {} parts of the bars ({} bars); drawn on the result screen 0; hunters under the layer {}",
                s.name,
                stand.iter().map(|u| u.name()).collect::<Vec<_>>(),
                columns.len(),
                columns.iter().filter(|i| matches!(i.what, What::G8(Part::Bar(_)))).count(),
                hunters.len()
            );
        }
    }
    // In a match, in the preview and on the start band the bars stay.
    let w = Words::of(Lang::English);
    let mut seen = 0;
    for s in word_scenes(DEFAULT_SEED).into_iter().filter(|s| s.control.preview().is_some() || s.control.real().phase() != Phase::Over) {
        let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
        for u in Unit::BOTH {
            assert!(p.items.iter().any(|i| i.what == What::G8(Part::Bar(u))), "{}: bar {u:?}", s.name);
        }
        seen += 1;
    }
    println!("G34 2.2: both bars drawn in {seen} scenes of the preview, the start band and a match");
}

/// A box of a screen that `unit_down` of SMALL may not overlap, by its name.
fn down_others(p: &Pictures, drawn: &Label) -> Vec<(String, (f64, f64, f64, f64))> {
    p.items
        .iter()
        .filter(|i| i.draw != Draw::Label(drawn.clone()))
        .filter_map(|i| {
            let name = match (i.what, &i.draw) {
                (What::G8(Part::Bar(Unit::Big)), _) => "the bar of BIG".to_string(),
                (What::G8(Part::Hp(u)), _) => format!("the number in the bar of {}", u.name()),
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
/// bar of BIG, the number in it, or any other word, number, name tag or sign (boxes that only
/// share an edge, to within 0.01 px, do not overlap); a box not whole on the screen; with G38 F3,
/// in place of the place by the column of SMALL, a box not whole in the bar of SMALL. `drawn` is
/// the label of the screen that `words` stands in for. Also the gap to BIG's bar.
fn down_problems(p: &Pictures, words: &Label, drawn: &Label) -> (Vec<String>, f64) {
    let b = words.glyph_box(layout()).expect("the box of the words");
    let mut problems = Vec::new();
    let mut big_gap = f64::INFINITY;
    for (name, o) in down_others(p, drawn) {
        let g = gap(b, o);
        if name == "the bar of BIG" {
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
        (What::G8(Part::Bar(Unit::Small)), Draw::Shape(Shape::Rect { x, y, w, h, .. })) => Some((*x, *y, *w, *h)),
        _ => None,
    });
    let (sx, sy, sw, sh) = small.expect("the bar of SMALL");
    if b.0 < sx - 0.01 || b.0 + b.2 > sx + sw + 0.01 || b.1 < sy - 0.01 || b.1 + b.3 > sy + sh + 0.01 {
        problems.push(format!("not whole in the bar of SMALL {:?}: {b:?}", (sx, sy, sw, sh)));
    }
    (problems, big_gap)
}

#[test]
fn g34_2_4_the_words_over_small_while_it_is_down_stay_clear() {
    use frontline_swap::board::screen::down_label;
    use frontline_swap::board::{bar_box, down_size, View};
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
            // The box of the words and the two bars at the step before, in each word set.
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
                let (s_col, b_col) = (bar_box(v.places, Unit::Small), bar_box(v.places, Unit::Big));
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
                            assert!(moved < 2.0, "{at}: the words move {moved:.2} px while both bars stand still");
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
                    // The same check with the words put back at the place of G10a: their pen
                    // at the unit's x - half its block width - 26, their base line 28 px above
                    // the top of the column of SMALL of G8 5.2 (120 px high on the ground at 440).
                    let g10a = Label::left("unit_down", words.text.clone(), words.size, v.places.x(Unit::Small) - down_size(Unit::Small).0 / 2.0 - 26.0, 440.0 - 120.0 - 28.0, words.colour);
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
        let (least, at) = s.least_still.clone().expect("a step with both bars still");
        println!(
            "G34 2.4 {lang:?}: {matches} matches; {} steps with SMALL down looked at, {} of them in a change of places, {} with both units down; the smallest gap to the bar of BIG while both bars stand still {least:.2} px ({at}); the farthest the words move in one step {:.2} px ({}), while both bars stand still {:.2} px ({}); with the words at the place of G10a the check fails at {} steps",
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
    use frontline_swap::board::view::{picture_bounds, preview_loop, Draw, Look, Pictures, What};
    use frontline_swap::board::words::{word_plan, Label, Lang, Words};
    use frontline_swap::board::{
        autoplay_frame, bar_box, bounds, hit_ink, hp_text, mark_kind, step_for, text_quads, MarkKind, Part, Rgba, Shape, View, FONT_BYTES, SCREEN_H, SCREEN_W, TAG_BODY,
        TAG_POINT,
    };
    use frontline_swap::control::{Control, Places, Press};
    use frontline_swap::{Autoplayer, HandSetUp, Hit, HitSize, Match, Phase, Unit, DEFAULT_SEED};
    use glyph_sheet::Layout;

    type Area = (f64, f64, f64, f64);

    // The values of section 2 of the spec, with the places of G38 (F1 to F4) where G38 holds
    // instead: the health number in the field of its bar, the number of a hit on its tag, both
    // at 30 px in a match, in the preview and on the start band, and the plate of `will_fall`
    // from y 213 to 253 by BIG's bar.
    const HP_SIZE: f64 = 30.0;
    const DAMAGE_SIZE: f64 = 30.0;
    const FALL_PLATE: Rgba = [205, 28, 28, 255];
    const FALL_PLATE_H: f64 = 40.0;
    const FALL_SIDE: f64 = 6.0;
    const FALL_TOP: f64 = 213.0;
    const SIGN_ABOVE: f64 = 8.0;
    const WHITE: Rgba = [255, 255, 255, 255];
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

    /// G38 F1: the black fields of the bars of a screen, in which the health numbers stand.
    fn fields(p: &Pictures) -> Vec<(Unit, Area)> {
        p.items
            .iter()
            .filter_map(|i| match (i.what, &i.draw) {
                (What::G8(Part::Field(u)), Draw::Shape(Shape::Rect { x, y, w, h, .. })) => Some((u, (*x, *y, *w, *h))),
                _ => None,
            })
            .collect()
    }

    /// G38 F2: the box of the tag of hit `i` on a screen (all its shapes).
    fn tag_box(p: &Pictures, i: usize) -> Option<Area> {
        p.all(What::G8(Part::Hit(i))).into_iter().filter_map(|d| picture_bounds(layout(), d)).reduce(union)
    }

    /// The pictures of the units and the hunters (the non-transparent part of the frame as drawn),
    /// with their place in the drawing order. (G38 F2: the tags of the hits, in place of their
    /// blocks, are not pictures.)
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

    /// What one step shows, for the counts of check 1.
    #[derive(Default)]
    struct Facts {
        changing: bool,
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
        let fields = fields(p);

        // The health numbers (G38 F1 in place of the place and colour of G37 F1): white at 30
        // px, centred in the field of the bar, its base line 23 px below the top of the field
        // (24 below the top of the bar); none for a unit that is down (G38 F3).
        for u in Unit::BOTH {
            let Some(&(_, (fx, fy, fw, _))) = fields.iter().find(|(c, _)| *c == u) else {
                look.push(format!("no field of the bar of {}", u.name()));
                continue;
            };
            let mut seen = 0;
            for i in p.items.iter().filter(|i| i.what == What::G8(Part::Hp(u))) {
                let Draw::Shape(s @ Shape::Text { text, size, x, baseline, centred, colour }) = &i.draw else { continue };
                seen += 1;
                let got = (text.clone(), *size, *x, *baseline, *centred, *colour);
                let exp = (hp_text(m.hp(u)), HP_SIZE, fx + fw / 2.0, fy + 23.0, true, WHITE);
                if got != exp {
                    look.push(format!("health number of {}: {got:?}, not {exp:?}", u.name()));
                }
                letters_of_text(s, &mut look);
            }
            if seen != usize::from(m.stands(u)) {
                look.push(format!("{seen} health numbers of {}, which stands: {}", u.name(), m.stands(u)));
            }
        }

        // The numbers of the hits (G38 F2 in place of the place, colour and plate of G37 F2):
        // a minus and the number at 30 px, centred on the body of the tag, its base line 28 px
        // below the top of the tag, black on the small and medium tags and white on the big
        // one, with no plate.
        let hits = m.hits_in_view();
        for (i, hit) in hits.iter().enumerate() {
            let Some(tag) = tag_box(p, i) else {
                look.push(format!("no tag of hit {i}"));
                continue;
            };
            let Some(Draw::Shape(s @ Shape::Text { text, size, x, baseline, centred, colour })) = p.find(What::G8(Part::Damage(i))) else {
                look.push(format!("no number of hit {i}"));
                continue;
            };
            let got = (text.clone(), *size, *x, *baseline, *centred, *colour);
            let exp = (format!("-{}", hit.size.damage() / 10), DAMAGE_SIZE, tag.0 + TAG_POINT + TAG_BODY / 2.0, tag.1 + 28.0, true, hit_ink(hit.size));
            if got != exp {
                look.push(format!("number of hit {i}: {got:?}, not {exp:?}"));
            }
            letters_of_text(s, &mut look);
            if p.find(What::DamagePlate(i)).is_some() {
                look.push(format!("a plate behind the number of hit {i}"));
            }
        }

        // `will_fall`: only in a match, at the same steps as before; white at 38 px (Korean 40)
        // on the red plate, 40 px high, 6 px free left and right of the letters; G38 F3 in place
        // of the place of G37 F3: from y 213 to 253, the left edge at the left end of BIG's bar at
        // rest with BIG in front, 8 px right of its right end with SMALL in front.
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
                let big = bar_box(Places::at_rest(front), Unit::Big);
                let left = if front == Unit::Big { big.0 } else { big.0 + big.2 + 8.0 };
                let exp = (left, FALL_TOP, FALL_PLATE_H, FALL_PLATE);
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
        // (G38: the rule of G37 2.3 for the things over the columns goes with the columns; what
        // may lie over a bar is checked by G38 check 1.)
        for t in ts.iter().filter(|t| ours(t.kind)) {
            let mut least: Option<(f64, String)> = None;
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
        // G38 F2: a tag and its number are whole on the screen from the first step.
        for t in ts.iter().filter(|t| never(t.kind)) {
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
                "G37 check 1 {lang:?}: {} matches; {} steps of a match looked at, {} of them in a change of places; {} with two hits or more, {} with a unit down, {} with will_fall and BIG in front, {} with will_fall and SMALL in front; {} steps of the preview and the start band; a pop-up word over one of the three or unit_down of BIG at {} steps, the deepest {deep:.2} px ({deep_at})",
                jobs.len(),
                s.steps,
                s.changing,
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
            for (what, n) in [("in a change of places", s.changing), ("two hits", s.two_hits), ("a unit down", s.down), ("will_fall over BIG", s.fall_big), ("will_fall over SMALL", s.fall_small)] {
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
    /// match, the health numbers 0 to 120 and the numbers of the hits -6, -16 and -38 (G38 F2)
    /// at 30 px.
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
        out.extend((0..=120).map(|n: i32| (n.to_string(), step_for(HP_SIZE))));
        out.extend([6, 16, 38].map(|n| (format!("-{n}"), step_for(DAMAGE_SIZE))));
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
        // What the letters cost (check 8), and the numbers of the hits at 30 px centred on the
        // middle of the body of a tag (G38 F2): each lies inside the body, inside its edge.
        use frontline_swap::board::{TAG_BODY, TAG_EDGE, TAG_POINT};
        let middle = TAG_POINT + TAG_BODY / 2.0;
        let right: Vec<(&str, f64, f64)> = ["-6", "-16", "-38"]
            .iter()
            .map(|t| {
                let s = Shape::Text { text: t.to_string(), size: DAMAGE_SIZE, x: middle, baseline: 0.0, centred: true, colour: WHITE };
                let b = bounds(l, &s).expect("a box");
                (*t, b.0, b.0 + b.2)
            })
            .collect();
        println!(
            "G37 check 3 with G38 F2: {} letters of the plan, with those that have no pixels, on {} sheet(s) of {:?}; at 30 px on a tag from its tip: {}; the body inside its edge from {:.2} to {:.2}",
            l.glyphs().len(),
            l.sheets().len(),
            l.sheets(),
            right.iter().map(|(t, a, b)| format!("{t}: x {a:.2} to {b:.2}")).collect::<Vec<_>>().join(", "),
            TAG_POINT,
            TAG_POINT + TAG_BODY - TAG_EDGE
        );
        assert!(right.iter().all(|(_, a, b)| *a >= TAG_POINT && *b <= TAG_POINT + TAG_BODY - TAG_EDGE), "the numbers on the body: {right:?}");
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

// ---- G38 (docs/spec/G38_frontline_swap_health_bars.md): a bar over each head ----

mod g38 {
    use super::{art, layout};

    use frontline_swap::board::screen::screen;
    use frontline_swap::board::view::{Look, What};
    use frontline_swap::board::screen::Talk;
    use frontline_swap::board::words::{Lang, Words};
    use frontline_swap::board::{board, bounds, hp_text, unit_colour, Board, Part, Rgba, Shape, View};
    use frontline_swap::control::{Control, Places};
    use frontline_swap::{HandSetUp, Hit, HitSize, Match, Unit, DEFAULT_SEED};

    type Area = (f64, f64, f64, f64);

    // The values of section 2 of the spec.
    /// F1: 1.2 px for each HP, so 0.12 px for each tenth.
    const PER_TENTH: f64 = 0.12;
    const BAR_H: f64 = 26.0;
    const NUMBER_SIZE: f64 = 30.0;
    /// F1: the letters of the number are at least this far from both ends of the field.
    const FIELD_GAP: f64 = 4.0;
    const RED: Rgba = [235, 60, 60, 255];
    const WHITE: Rgba = [255, 255, 255, 255];
    /// Check 2: the length of the fill to within this.
    const WITHIN: f64 = 0.01;
    const SIZES: [HitSize; 3] = [HitSize::Small, HitSize::Medium, HitSize::Big];

    fn rect_of(s: &Shape) -> Option<(Area, Rgba)> {
        match *s {
            Shape::Rect { x, y, w, h, colour } => Some(((x, y, w, h), colour)),
            _ => None,
        }
    }

    /// The one rectangle of a part on a board, if the board draws it once.
    fn one_rect(b: &Board, part: Part) -> Result<(Area, Rgba), String> {
        match b.all(part).as_slice() {
            [s] => rect_of(s).ok_or_else(|| format!("{part:?} is not a rectangle: {s:?}")),
            other => Err(format!("{part:?} drawn {} times", other.len())),
        }
    }

    /// A match set up by hand at clock 600 with `front` in front, `hp` (BIG first) and a hit of
    /// `size` 30 steps away, if any.
    fn set_up(front: Unit, hp: [i32; 2], size: Option<HitSize>) -> Match {
        let hits = size.map_or(Vec::new(), |size| vec![Hit { clock: 630, size }]);
        Match::by_hand(HandSetUp { seed: DEFAULT_SEED, clock: 600, front, hp, hits })
    }

    fn board_at_rest(m: &Match) -> Board {
        board(View { m, places: Places::at_rest(m.front()), preview_steps: None })
    }

    /// Whether `will_fall` shows on a screen of a match set up by hand, in a word set.
    fn will_fall_shows(m: &Match, w: &Words) -> bool {
        let c = Control::with_match(m.clone(), false);
        let p = screen(&c, &Look::given(1000, [None, None], [None, None]), &Talk::given(1000, &[], false), art(), layout(), w);
        p.items.iter().any(|i| i.what == What::Word("will_fall") || i.what == What::WordBox("will_fall"))
    }

    /// Check 2 on one board for `unit` with `hp`: the fill, the number and its gaps to the
    /// ends of the field, and the red part of the nearest hit. The gaps (left, right) of a unit
    /// that stands, and whether the red part is the whole fill.
    fn bar_truth(b: &Board, m: &Match, unit: Unit) -> Result<(Option<(f64, f64)>, bool), String> {
        let hp = m.hp(unit);
        let ((bx, by, bw, bh), _) = one_rect(b, Part::Bar(unit))?;
        if (bh - BAR_H).abs() > WITHIN {
            return Err(format!("the bar is {bh} px high"));
        }
        let ((fx, _, fw, _), field_colour) = one_rect(b, Part::Field(unit))?;
        if field_colour != [0, 0, 0, 255] || fx < bx || fx + fw > bx + bw {
            return Err(format!("the field {:?} in the bar {:?}", (fx, fw, field_colour), (bx, bw)));
        }
        let start = fx + fw;
        let ((lx, _, lw, _), _) = one_rect(b, Part::Lost(unit))?;
        let full = f64::from(unit.full_hp()) * PER_TENTH;
        if (lx - start).abs() > WITHIN || (lw - full).abs() > WITHIN {
            return Err(format!("the dark part from x {lx:.2}, {lw:.2} px long, not from {start:.2}, {full:.2} px"));
        }
        if !m.stands(unit) {
            let left: Vec<Part> = [Part::Fill(unit), Part::Hp(unit), Part::Mark(unit), Part::MarkEdge(unit)].into_iter().filter(|p| b.find(*p).is_some()).collect();
            return if left.is_empty() { Ok((None, false)) } else { Err(format!("a unit that is down has {left:?}")) };
        }
        let ((x, y, len, h), colour) = one_rect(b, Part::Fill(unit))?;
        let want = f64::from(hp) * PER_TENTH;
        if (len - want).abs() > WITHIN || (x - start).abs() > WITHIN || colour != unit_colour(unit) || y < by || y + h > by + bh {
            return Err(format!("the fill {:?}, not {want:.2} px from x {start:.2} in {:?}", (x, y, len, h, colour), unit_colour(unit)));
        }
        let number = match b.all(Part::Hp(unit)).as_slice() {
            [s @ Shape::Text { text, size, colour, .. }] if *text == hp_text(hp) && *size == NUMBER_SIZE && *colour == WHITE => *s,
            other => return Err(format!("the number {other:?}, not {:?} at {NUMBER_SIZE} px in white", hp_text(hp))),
        };
        let g = bounds(layout(), number).ok_or("the number has no letters")?;
        let gaps = (g.0 - fx, start - (g.0 + g.2));
        if gaps.0 < FIELD_GAP || gaps.1 < FIELD_GAP {
            return Err(format!("the number {:?} {:.2} px from the left end of the field and {:.2} px from the start of the fill (at least {FIELD_GAP})", hp_text(hp), gaps.0, gaps.1));
        }
        let marks = b.all(Part::Mark(unit));
        let edges = b.all(Part::MarkEdge(unit));
        let hit = m.hits_in_view().first().copied();
        let marked = unit == m.front() && hit.is_some();
        if !marked {
            return if marks.is_empty() && edges.is_empty() { Ok((Some(gaps), false)) } else { Err(format!("a mark {marks:?} {edges:?} on a unit with no hit to take")) };
        }
        let damage = f64::from(hit.expect("a hit").size.damage()) * PER_TENTH;
        let ((mx, my, mw, mh), mc) = match marks.as_slice() {
            [s] => rect_of(s).ok_or("the red part is not a rectangle")?,
            other => return Err(format!("{} red parts", other.len())),
        };
        let want = damage.min(len);
        if (mw - want).abs() > WITHIN || (mx + mw - (x + len)).abs() > WITHIN || mc != RED || my < by || my + mh > by + bh {
            return Err(format!("the red part {:?}, not {want:.2} px ending at {:.2} in {RED:?}", (mx, mw, mc), x + len));
        }
        match edges.as_slice() {
            [s] => match rect_of(s) {
                Some(((ex, _, ew, _), WHITE)) if (ex - mx).abs() <= WITHIN && ew > 0.0 && ew <= mw + WITHIN => {}
                other => return Err(format!("the white edge of the red part {other:?}")),
            },
            other => return Err(format!("{} white edges", other.len())),
        }
        Ok((Some(gaps), (mw - len).abs() <= WITHIN))
    }

    /// Check 2: for every HP from 0 to full in tenths and every size of hit (and none), each unit
    /// in front and behind.
    #[test]
    fn g38_check2_the_bar_tells_the_truth() {
        let sets = Lang::BOTH.map(Words::of);
        let mut least: [[Option<(f64, String)>; 2]; 2] = Default::default();
        let (mut cases, mut whole, mut problems) = (0, 0, Vec::new());
        for unit in Unit::BOTH {
            for front in Unit::BOTH {
                for size in std::iter::once(None).chain(SIZES.map(Some)) {
                    for hp in 1..=unit.full_hp() {
                        let mut hps = [Unit::Big.full_hp(), Unit::Small.full_hp()];
                        hps[usize::from(unit == Unit::Small)] = hp;
                        let m = set_up(front, hps, size);
                        let at = format!("{} at {hp} tenths, {} in front, hit {size:?}", unit.name(), front.name());
                        cases += 1;
                        let (gaps, all) = match bar_truth(&board_at_rest(&m), &m, unit) {
                            Ok(r) => r,
                            Err(why) => {
                                if problems.len() < 20 {
                                    problems.push(format!("{at}: {why}"));
                                }
                                continue;
                            }
                        };
                        if let Some((l, r)) = gaps {
                            for (side, g) in [l, r].into_iter().enumerate() {
                                let slot = &mut least[usize::from(unit == Unit::Small)][side];
                                if slot.as_ref().is_none_or(|(s, _)| g < *s) {
                                    *slot = Some((g, format!("{:?}", hp_text(hp))));
                                }
                            }
                        }
                        // The red part is the whole fill exactly when landing that hit makes the
                        // unit fall in the rules, and `will_fall` shows at the same steps.
                        if unit == front && size.is_some() {
                            let mut after = m.clone();
                            while after.clock() < 631 {
                                after.step();
                            }
                            let fell = after.falls().iter().any(|f| f.unit == unit);
                            whole += usize::from(all);
                            if all != fell {
                                problems.push(format!("{at}: the red part is the whole fill {all}, the unit falls {fell}"));
                            }
                        }
                        for w in &sets {
                            let shows = will_fall_shows(&m, w);
                            if shows != (unit == front && all) {
                                problems.push(format!("{at} {:?}: will_fall shows {shows}, the red part is the whole fill on the unit in front {}", w.lang, unit == front && all));
                            }
                        }
                    }
                }
            }
            // HP 0: the unit is down after a small hit; its bar stays, empty, with no number.
            let mut hps = [Unit::Big.full_hp(), Unit::Small.full_hp()];
            hps[usize::from(unit == Unit::Small)] = 1;
            let mut m = Match::by_hand(HandSetUp { seed: DEFAULT_SEED, clock: 600, front: unit, hp: hps, hits: vec![Hit { clock: 601, size: HitSize::Small }, Hit { clock: 700, size: HitSize::Big }] });
            while m.stands(unit) {
                m.step();
            }
            cases += 1;
            if let Err(why) = bar_truth(&board_at_rest(&m), &m, unit) {
                problems.push(format!("{} at 0, down: {why}", unit.name()));
            }
        }
        assert!(problems.is_empty(), "{} problems, the first: {problems:#?}", problems.len());
        for (k, unit) in Unit::BOTH.iter().enumerate() {
            let side = |s: usize| least[k][s].clone().map_or("-".to_string(), |(g, t)| format!("{g:.2} px at {t}"));
            println!("G38 check 2: {}: the smallest gap of the number to the left end of the field {}, to the start of the fill {}", unit.name(), side(0), side(1));
        }
        println!("G38 check 2: {cases} cases (each unit from 0 to full HP in tenths, in front and behind, with each size of hit and with none); the red part is the whole fill at {whole} of them, each time exactly when the rules make the unit fall, and will_fall shows at those and no others in both word sets");
    }

    fn union(a: Area, b: Area) -> Area {
        let (x0, y0) = (a.0.min(b.0), a.1.min(b.1));
        (x0, y0, (a.0 + a.2).max(b.0 + b.2) - x0, (a.1 + a.3).max(b.1 + b.3) - y0)
    }

    /// The box of all shapes of a part on a board.
    fn box_of(b: &Board, part: Part) -> Option<Area> {
        b.all(part).into_iter().filter_map(|s| bounds(layout(), s)).reduce(union)
    }

    /// F2: the colour of the body of a tag and of its number, by the size of the hit.
    fn tag_colours(size: HitSize) -> (Rgba, Rgba) {
        match size {
            HitSize::Small => ([230, 210, 80, 255], [0, 0, 0, 255]),
            HitSize::Medium => ([240, 140, 50, 255], [0, 0, 0, 255]),
            HitSize::Big => ([205, 28, 28, 255], WHITE),
        }
    }

    /// F2 on one board with one hit in view, `steps` away: what is wrong with its tag, and the
    /// box of the tag.
    fn tag_truth(b: &Board, m: &Match, size: HitSize, steps: u32) -> Result<Area, String> {
        let (body, ink) = tag_colours(size);
        let shapes = b.all(Part::Hit(0));
        let tag = box_of(b, Part::Hit(0)).ok_or("no tag")?;
        let dark = |c: &Rgba| c[3] == 255 && c[..3].iter().all(|&v| v <= 40);
        let colours: Vec<Rgba> = shapes
            .iter()
            .map(|s| match s {
                Shape::Rect { colour, .. } | Shape::Triangle { colour, .. } => *colour,
                other => [0, 0, 0, if matches!(other, Shape::Text { .. }) { 1 } else { 0 }],
            })
            .collect();
        if !colours.contains(&body) || colours.iter().any(|c| *c != body && !dark(c)) || !colours.iter().any(dark) {
            return Err(format!("the colours of the tag {colours:?}, not the body {body:?} with a thin dark edge"));
        }
        // A point to the left: a triangle whose one corner is the left end of the tag.
        let pointed = shapes.iter().any(|s| match *s {
            Shape::Triangle { a, b: p, c, .. } => {
                let mut xs = [a.0, p.0, c.0];
                xs.sort_by(f64::total_cmp);
                (xs[0] - tag.0).abs() < WITHIN && xs[1] > xs[0] + 1.0
            }
            _ => false,
        });
        if !pointed {
            return Err("no point to the left".to_string());
        }
        let left = frontline_swap::board::hit_left(m.front(), steps);
        let want = left.min(960.0 - tag.2);
        if (tag.0 - want).abs() > WITHIN {
            return Err(format!("the tip at x {:.2}, not {want:.2} (hit_left {left:.2}, the tag {:.2} px wide)", tag.0, tag.2));
        }
        if tag.1 < 341.0 || tag.0 < 0.0 || tag.0 + tag.2 > 960.0 + WITHIN {
            return Err(format!("the tag {tag:?} not whole on the screen below y 341"));
        }
        let button = box_of(b, Part::Button).ok_or("no button")?;
        if tag.1 + tag.3 > button.1 {
            return Err(format!("the tag {tag:?} reaches the SWAP button {button:?}"));
        }
        let text = format!("-{}", size.damage() / 10);
        let number = match b.all(Part::Damage(0)).as_slice() {
            [s @ Shape::Text { text: t, size: px, colour, .. }] if *t == text && *px == 30.0 && *colour == ink => *s,
            other => return Err(format!("the number {other:?}, not {text:?} at 30 px in {ink:?}")),
        };
        let g = bounds(layout(), number).ok_or("the number has no letters")?;
        if g.0 < tag.0 || g.1 < tag.1 || g.0 + g.2 > tag.0 + tag.2 || g.1 + g.3 > tag.1 + tag.3 {
            return Err(format!("the number {g:?} not inside the tag {tag:?}"));
        }
        Ok(tag)
    }

    /// F2: every hit in view has a tag in place of its block, at each step from 96 to 0, with
    /// either unit in front; the hunter limits of F2 hold on the picture board, and the tags are
    /// drawn after the bars.
    #[test]
    fn g38_f2_every_hit_has_a_tag_that_waits_at_the_right_edge() {
        use frontline_swap::board::view::{picture_board, Draw};
        let mut heights: Vec<(HitSize, Area)> = Vec::new();
        let mut problems = Vec::new();
        let mut cases = 0;
        // The steps at which the tag waits at the right edge, for each unit in front and size.
        let mut waiting: Vec<(Unit, HitSize, usize)> = Vec::new();
        let mut least_hunter: Option<(f64, String)> = None;
        for front in Unit::BOTH {
            for size in SIZES {
                waiting.push((front, size, 0));
                for steps in (0..=96u32).rev() {
                    let m = Match::by_hand(HandSetUp {
                        seed: DEFAULT_SEED,
                        clock: 600,
                        front,
                        hp: [Unit::Big.full_hp(), Unit::Small.full_hp()],
                        hits: vec![Hit { clock: 600 + steps, size }],
                    });
                    let at = format!("{size:?} hit {steps} steps away, {} in front", front.name());
                    cases += 1;
                    let b = board_at_rest(&m);
                    let tag = match tag_truth(&b, &m, size, steps) {
                        Ok(t) => t,
                        Err(why) => {
                            if problems.len() < 20 {
                                problems.push(format!("{at}: {why}"));
                            }
                            continue;
                        }
                    };
                    if let Some(w) = waiting.last_mut() {
                        w.2 += usize::from(frontline_swap::board::hit_left(front, steps) > tag.0 + WITHIN);
                    }
                    match heights.iter().find(|(s, _)| *s == size) {
                        Some((_, t)) if (t.1 - tag.1).abs() > WITHIN || (t.3 - tag.3).abs() > WITHIN => problems.push(format!("{at}: the tag at y {:.2}, {:.2} high, not {:.2}, {:.2}", tag.1, tag.3, t.1, t.3)),
                        Some(_) => {}
                        None => heights.push((size, tag)),
                    }
                    // On the picture board: the tags after the bars, and the hunter limits.
                    let p = picture_board(View { m: &m, places: Places::at_rest(front), preview_steps: None }, &Look::given(1000, [None, None], [None, None]), art(), layout());
                    let last_bar = p.items.iter().rposition(|i| matches!(i.what, What::G8(Part::Bar(_) | Part::Hp(_) | Part::Fill(_) | Part::Field(_) | Part::Lost(_))));
                    let first_tag = p.items.iter().position(|i| matches!(i.what, What::G8(Part::Hit(_) | Part::Damage(_))));
                    if !matches!((last_bar, first_tag), (Some(a), Some(t)) if t > a) {
                        problems.push(format!("{at}: the tag is not drawn after the bars ({last_bar:?}, {first_tag:?})"));
                    }
                    let hunter = match p.find(What::Hunter(0)) {
                        Some(Draw::Sprite(s)) => art().clip(s.clip).and_then(|d| super::opaque().on_screen(s, d)),
                        _ => None,
                    };
                    let Some(h) = hunter else {
                        problems.push(format!("{at}: no hunter"));
                        continue;
                    };
                    let across = tag.0 < h.0 + h.2 && h.0 < tag.0 + tag.2;
                    let (limit, what) = if size == HitSize::Small { (h.1, "its top") } else { (h.1 + h.3 / 3.0, "the end of its upper third") };
                    let bottom = tag.1 + tag.3;
                    let clear = if size == HitSize::Small { bottom <= limit + WITHIN } else { bottom <= h.1 + WITHIN || tag.1 >= limit - WITHIN };
                    if across && !clear {
                        problems.push(format!("{at}: the tag {tag:?} and the hunter {h:?} ({what} at y {limit:.2})"));
                    }
                    let g = if size == HitSize::Small { limit - bottom } else { tag.1 - limit };
                    if least_hunter.as_ref().is_none_or(|(l, _)| g < *l) {
                        least_hunter = Some((g, at.clone()));
                    }
                }
            }
        }
        assert!(problems.is_empty(), "{} problems, the first: {problems:#?}", problems.len());
        assert_eq!(heights.len(), 3);
        for (size, t) in &heights {
            println!("G38 F2: a {size:?} tag {:.2} x {:.2} px from y {:.2} to {:.2} at every step", t.2, t.3, t.1, t.1 + t.3);
        }
        let (g, at) = least_hunter.expect("a hunter");
        // The waiting at the right edge came in each case that is counted apart.
        assert_eq!(waiting.len(), 6);
        for (front, size, n) in &waiting {
            println!("G38 F2: a {size:?} hit, {} in front: the tag waits at the right edge at {n} of the steps 96 to 0", front.name());
            assert!(*n > 0, "a {size:?} hit, {} in front: the tag never waits at the right edge", front.name());
        }
        let total: usize = waiting.iter().map(|w| w.2).sum();
        println!("G38 F2: {cases} cases (3 sizes, steps 96 to 0, either unit in front); the tag waits at the right edge at {total} of them; the smallest room to the hunter limit {g:.2} px ({at})");
    }

    /// The box of a rectangle or triangle item of a screen, and its colour.
    fn shape_box(d: &frontline_swap::board::view::Draw) -> Option<(Area, Rgba)> {
        match d {
            frontline_swap::board::view::Draw::Shape(s @ (Shape::Rect { colour, .. } | Shape::Triangle { colour, .. })) => bounds(layout(), s).map(|b| (b, *colour)),
            _ => None,
        }
    }

    /// F3 on one screen with `will_fall` showing: what is wrong with its plate and point. Gives
    /// the box of the plate, the box of the point and the end of the point.
    fn will_fall_truth(p: &frontline_swap::board::view::Pictures, m: &Match) -> Result<(Area, Area, (f64, f64)), String> {
        use frontline_swap::board::bar_box;
        let plate = match p.items.iter().filter(|i| i.what == What::WordBox("will_fall")).filter_map(|i| shape_box(&i.draw)).collect::<Vec<_>>().as_slice() {
            [(b, c)] if *c == [205, 28, 28, 255] => *b,
            other => return Err(format!("the plate {other:?}")),
        };
        if (plate.1 - 213.0).abs() > WITHIN || (plate.1 + plate.3 - 253.0).abs() > WITHIN {
            return Err(format!("the plate from y {:.2} to {:.2}, not 213 to 253", plate.1, plate.1 + plate.3));
        }
        let front = m.front();
        let rest = Places::at_rest(front);
        let big = bar_box(rest, Unit::Big);
        match front {
            Unit::Big if (plate.0 - big.0).abs() > WITHIN => return Err(format!("the plate begins at x {:.2}, not at the left end of BIG's bar {:.2}", plate.0, big.0)),
            Unit::Small if plate.0 < big.0 + big.2 + 6.0 - WITHIN => return Err(format!("the plate begins at x {:.2}, less than 6 px right of BIG's bar {:.2}", plate.0, big.0 + big.2)),
            _ => {}
        }
        let point = match p.items.iter().filter(|i| i.what == What::WordBox("will_fall_point")).collect::<Vec<_>>().as_slice() {
            [i] => match &i.draw {
                frontline_swap::board::view::Draw::Shape(Shape::Triangle { a, b, c, colour }) if *colour == [205, 28, 28, 255] => {
                    let mut corners = [*a, *b, *c];
                    corners.sort_by(|u, v| u.1.total_cmp(&v.1));
                    let bx = bounds(layout(), &Shape::Triangle { a: *a, b: *b, c: *c, colour: *colour }).expect("a box");
                    (corners[2], [corners[0], corners[1]], bx)
                }
                other => return Err(format!("the point {other:?}")),
            },
            other => return Err(format!("{} points", other.len())),
        };
        let ((tx, ty), base, pb) = point;
        // The base of the point lies inside the lower edge of the plate, from its left end to its
        // right end.
        let (left, right) = (plate.0, plate.0 + plate.2);
        if base.iter().any(|q| (q.1 - (plate.1 + plate.3)).abs() > WITHIN || q.0 < left - WITHIN || q.0 > right + WITHIN) {
            return Err(format!("the base of the point {base:?} not inside the lower edge of the plate from x {left:.2} to {right:.2} at y {:.2}", plate.1 + plate.3));
        }
        let bar = bar_box(rest, front);
        if (ty - (plate.1 + plate.3 + 10.0)).abs() > WITHIN || (pb.1 - (plate.1 + plate.3)).abs() > WITHIN || tx <= bar.0 || tx >= bar.0 + bar.2 {
            return Err(format!("the point {pb:?} with its tip at ({tx:.2}, {ty:.2}), not 10 px down from the plate into the bar {bar:?}"));
        }
        let sign_bottom = frontline_swap::board::screen::SIGN_TOP + 104.0;
        if plate.1 - sign_bottom < 8.0 {
            return Err(format!("the plate {:.2} px below the sign", plate.1 - sign_bottom));
        }
        Ok((plate, pb, (tx, ty)))
    }

    /// F3: `will_fall` on its plate from y 213 to 253 by BIG's bar, with a point down into the bar
    /// of the unit in front, at a fixed place, also while the units change places; `unit_down` in
    /// white in the bar of a unit that is down, moving with it.
    #[test]
    fn g38_f3_will_fall_and_unit_down_by_the_bars() {
        use frontline_swap::board::bar_box;
        use frontline_swap::board::view::Draw;
        let mut problems = Vec::new();
        for w in Lang::BOTH.map(Words::of) {
            for first in Unit::BOTH {
                // Both units at 10 HP, so the big hit 40 steps away fells either: will_fall shows
                // at rest, and from the press on, with the other unit in front, all through the
                // change of places.
                let m = Match::by_hand(HandSetUp { seed: DEFAULT_SEED, clock: 600, front: first, hp: [100, 100], hits: vec![Hit { clock: 640, size: HitSize::Big }] });
                let mut c = Control::with_match(m.clone(), false);
                let mut places: [Vec<Area>; 2] = Default::default();
                let (mut changing, mut nearer_at_rest) = (0, 0);
                for k in 0..30 {
                    let p = screen(&c, &Look::given(1000, [None, None], [None, None]), &Talk::given(1000, &[], false), art(), layout(), &w);
                    let mm = c.real();
                    let front = mm.front();
                    let v = frontline_swap::board::View::of(&c);
                    let at_rest = Unit::BOTH.iter().all(|&u| (v.places.x(u) - Places::at_rest(front).x(u)).abs() <= 0.01);
                    match will_fall_truth(&p, mm) {
                        Ok((plate, point, tip)) => {
                            places[usize::from(front == Unit::Small)].push(union(plate, point));
                            // At rest the end of the point is nearer to the unit in front than to
                            // the other unit; the same distance to both fails too.
                            if at_rest {
                                let (to_front, to_other) = ((tip.0 - v.places.x(front)).abs(), (tip.0 - v.places.x(front.other())).abs());
                                if to_front < to_other {
                                    nearer_at_rest += 1;
                                } else {
                                    problems.push(format!("{:?} {} first, frame {k}, {} in front: the end of the point at x {:.2} is {to_front:.2} px from it and {to_other:.2} px from {}", w.lang, first.name(), front.name(), tip.0, front.other().name()));
                                }
                            }
                        }
                        Err(why) => problems.push(format!("{:?} {} first, frame {k}, {} in front: {why}", w.lang, first.name(), front.name())),
                    }
                    changing += usize::from(!at_rest);
                    let press = if k == 0 { vec![frontline_swap::control::Press::Space] } else { Vec::new() };
                    c.frame(1.0 / 60.0, &press);
                }
                for (k, front) in Unit::BOTH.iter().enumerate() {
                    if places[k].windows(2).any(|a| a[0] != a[1]) {
                        problems.push(format!("{:?} {} first: will_fall with {} in front moves: {:?}", w.lang, first.name(), front.name(), places[k]));
                    }
                    if let Some(b) = places[k].first() {
                        println!("G38 F3 {:?}: {} first: will_fall with {} in front, with its point in {b:?} at {} frames", w.lang, first.name(), front.name(), places[k].len());
                    }
                }
                if changing < 5 || places.iter().any(Vec::is_empty) {
                    problems.push(format!("{:?} {} first: {changing} frames in a change of places, will_fall with each unit in front {:?} frames", w.lang, first.name(), places.each_ref().map(Vec::len)));
                }
                // The limit of the end of the point was met at rest with each unit in front.
                if nearer_at_rest == 0 {
                    problems.push(format!("{:?} {} first: no frame at rest with will_fall", w.lang, first.name()));
                }
                println!("G38 F3 {:?}: {} first: at {nearer_at_rest} frames at rest the end of the point is nearer to the unit in front, at {changing} in a change of places not asked", w.lang, first.name());
            }
            // `unit_down` of each unit, at every step it is down, in the bar of that unit.
            for unit in Unit::BOTH {
                let mut hps = [Unit::Big.full_hp(), Unit::Small.full_hp()];
                hps[usize::from(unit == Unit::Small)] = 1;
                let mut m = Match::by_hand(HandSetUp { seed: DEFAULT_SEED, clock: 600, front: unit, hp: hps, hits: vec![Hit { clock: 601, size: HitSize::Small }] });
                while m.stands(unit) {
                    m.step();
                }
                let mut c = Control::with_match(m, false);
                let (mut steps, mut offsets, mut least) = (0, Vec::new(), f64::INFINITY);
                while c.real().down_time(unit) > 0 && steps < 400 {
                    let p = screen(&c, &Look::given(1000, [None, None], [None, None]), &Talk::given(1000, &[], false), art(), layout(), &w);
                    let bar = bar_box(frontline_swap::board::View::of(&c).places, unit);
                    let words = p.items.iter().filter_map(|i| match (&i.draw, i.what) {
                        (Draw::Label(l), What::Word("unit_down")) => Some(l.clone()),
                        _ => None,
                    });
                    let mine: Vec<_> = words.filter(|l| l.glyph_box(layout()).is_some_and(|b| b.1 >= bar.1 - 30.0 && b.1 <= bar.1 + bar.3)).collect();
                    match mine.as_slice() {
                        [l] => {
                            let b = l.glyph_box(layout()).expect("a box");
                            let sides = [b.0 - bar.0, bar.0 + bar.2 - (b.0 + b.2), b.1 - bar.1, bar.1 + bar.3 - (b.1 + b.3)];
                            least = sides.iter().copied().fold(least, f64::min);
                            if l.colour != WHITE || l.size != 22.0 || sides.iter().any(|&s| s < 2.0) {
                                problems.push(format!("{:?} {} down: unit_down {b:?} in {:?} at {} px, {:?} from the bar {bar:?}", w.lang, unit.name(), l.colour, l.size, sides));
                            }
                            offsets.push(((b.0 + b.2 / 2.0 - bar.0 - bar.2 / 2.0) * 100.0).round());
                        }
                        other => problems.push(format!("{:?} {} down: {} words of unit_down in its bar", w.lang, unit.name(), other.len())),
                    }
                    steps += 1;
                    c.frame(1.0 / 60.0, &[]);
                }
                offsets.dedup();
                // The unit was down at one step at least.
                if steps == 0 {
                    problems.push(format!("{:?} {} down: no step at which it is down", w.lang, unit.name()));
                }
                if offsets.len() > 3 {
                    problems.push(format!("{:?} {} down: unit_down does not move with the bar: {offsets:?}", w.lang, unit.name()));
                }
                println!("G38 F3 {:?}: unit_down of {} at {steps} steps, at least {least:.2} px inside the bar at each side", w.lang, unit.name());
            }
        }
        assert!(problems.is_empty(), "{} problems, the first: {:#?}", problems.len(), &problems[..problems.len().min(12)]);
    }

    /// F4: the preview and the start band have the same bars and tags as a match, with no plate
    /// and no word of the band over them, and the name line box keeps 6 px from every bar; the
    /// result screen draws no bar and no tag, while a screen of the match would draw the bars
    /// there (for a unit that is down, its empty bar and field); no hit is in view at the end.
    #[test]
    fn g38_f4_the_preview_and_the_start_band_have_the_bars_and_the_result_screen_none() {
        use frontline_swap::board::screen::{bar_boxes, gap, is_bar, result_hidden_items, start_band_gaps};
        use frontline_swap::board::view::{picture_bounds, preview_loop, Draw, Pictures};
        let mut problems = Vec::new();
        let tag_of = |p: &Pictures, i: usize| p.all(What::G8(Part::Hit(i))).into_iter().filter_map(|d| picture_bounds(layout(), d)).reduce(union);
        // Bars and tags as in a match: both bars, a tag with its number at 30 px for every hit in
        // view, no plate, and no word of the band or frame over a bar or a tag.
        let same = |p: &Pictures, m: &Match, at: &str, problems: &mut Vec<String>| {
            let bars = bar_boxes(p, layout());
            if bars.len() != 2 {
                problems.push(format!("{at}: {} bars", bars.len()));
            }
            // At full light (G8 5.5): every part of a bar and of a tag after the dark layer.
            if let Some(shade) = p.items.iter().position(|i| i.what == What::G8(Part::PreviewShade)) {
                let under = p.items[..shade].iter().filter(|i| is_bar(i.what) || matches!(i.what, What::G8(Part::Hit(_) | Part::Damage(_)))).count();
                if under > 0 {
                    problems.push(format!("{at}: {under} parts of bars and tags under the dark layer"));
                }
            }
            let mut marks: Vec<(String, Area)> = bars.iter().map(|(u, b)| (format!("the bar of {}", u.name()), *b)).collect();
            for (i, hit) in m.hits_in_view().iter().enumerate() {
                match (tag_of(p, i), p.find(What::G8(Part::Damage(i)))) {
                    (Some(t), Some(Draw::Shape(Shape::Text { text, size, .. }))) if *text == format!("-{}", hit.size.damage() / 10) && *size == 30.0 => marks.push((format!("the tag of hit {i}"), t)),
                    other => problems.push(format!("{at}: hit {i}: {other:?}")),
                }
                if p.find(What::DamagePlate(i)).is_some() {
                    problems.push(format!("{at}: a plate behind the number of hit {i}"));
                }
            }
            for item in p.items.iter().filter(|i| matches!(i.what, What::Word(_) | What::WordBox(_))) {
                let Some(b) = picture_bounds(layout(), &item.draw) else { continue };
                if item.what == What::WordBox("preview_frame") {
                    continue;
                }
                for (name, m) in &marks {
                    if gap(b, *m) < 0.0 {
                        problems.push(format!("{at}: {:?} over {name}", item.what));
                    }
                }
            }
        };
        let mut seen = [0usize; 4];
        for w in Lang::BOTH.map(Words::of) {
            for s in preview_loop() {
                let p = screen(&s.control, &s.look, &s.talk, art(), layout(), &w);
                let m = frontline_swap::board::View::of(&s.control).m;
                seen[0] += usize::from(!m.hits_in_view().is_empty());
                same(&p, m, &format!("{:?} preview {}", w.lang, s.name), &mut problems);
            }
            let mut bands: Vec<_> = super::page_scenes(DEFAULT_SEED).into_iter().filter(|s| s.name == "start_band_name_line").collect();
            bands.extend(super::games_scenes(DEFAULT_SEED).into_iter().filter(|s| s.name == "games_start_band"));
            for s in &bands {
                let (p, _) = super::page_screen(&s.page, &s.look, &s.talk, art(), layout(), &w);
                same(&p, s.page.control().real(), &format!("{:?} {}", w.lang, s.name), &mut problems);
                let to_bars: Vec<_> = start_band_gaps(&p, layout()).into_iter().filter(|g| g.a == "name line box" && g.b.starts_with("bar ")).collect();
                if to_bars.len() != 2 || to_bars.iter().any(|g| g.gap < 6.0) {
                    problems.push(format!("{:?} {}: the name line box to the bars: {:?}", w.lang, s.name, to_bars.iter().map(|g| (g.b.clone(), g.gap)).collect::<Vec<_>>()));
                }
                seen[1] += 1;
            }
            // The result screens: none drawn; a screen of the match would draw both bars, and the
            // tags of the hits in view.
            let names = ["result_crossing", "result_other", "result_nobody", "result_none"];
            let mut results: Vec<(String, Control, Look, Talk)> =
                super::word_scenes(DEFAULT_SEED).into_iter().filter(|s| names.contains(&s.name.as_str())).map(|s| (s.name, s.control, s.look, s.talk)).collect();
            let ring = super::ring_moment().expect("the moment of G24 2.2").1;
            results.push((ring.name, ring.control, ring.look, ring.talk));
            for (name, control, look, talk) in &results {
                let s = (name, control, look, talk);
                let p = screen(s.1, s.2, s.3, art(), layout(), &w);
                let drawn: Vec<What> = p.items.iter().map(|i| i.what).filter(|&wh| is_bar(wh) || matches!(wh, What::G8(Part::Hit(_) | Part::Damage(_)) | What::WordBox("will_fall_point"))).collect();
                if !drawn.is_empty() {
                    problems.push(format!("{:?} {}: the result screen draws {drawn:?}", w.lang, s.0));
                }
                let hidden: Vec<What> = result_hidden_items(s.1, s.2, s.3, art(), layout(), &w).iter().map(|i| i.what).collect();
                let m = s.1.real();
                for u in Unit::BOTH {
                    for part in [Part::Bar(u), Part::Field(u)] {
                        if !hidden.contains(&What::G8(part)) {
                            problems.push(format!("{:?} {}: {part:?} would not be drawn", w.lang, s.0));
                        }
                    }
                }
                // Every hit lands before the clock reaches the end (the rules), so no hit is in
                // view when the result screen comes, and no tag would be drawn there.
                if !m.hits_in_view().is_empty() {
                    problems.push(format!("{:?} {}: {} hits in view at the end", w.lang, s.0, m.hits_in_view().len()));
                }
                let down = Unit::BOTH.iter().filter(|&&u| !m.stands(u)).count();
                seen[2] += 1;
                seen[3] += down;
            }
        }
        assert!(problems.is_empty(), "{} problems, the first: {:#?}", problems.len(), &problems[..problems.len().min(12)]);
        assert!(seen.iter().all(|&n| n > 0), "steps of the preview with a hit, start bands, result screens, units down under them: {seen:?}");
        println!(
            "G38 F4: in both word sets, {} steps of the preview with a hit in view, {} start bands, {} result screens with both bars and fields that a screen of the match would draw ({} of them of a unit that is down) and no hit in view: as the spec says",
            seen[0], seen[1], seen[2], seen[3]
        );
    }
}

// ---- G38 checks 1, 3 and 4: the bars, the tags and the words of every screen of whole
// matches, of the preview and of the start band, and of the hardest cases, as the game draws
// them, against the lines of "What may overlap"; and their letters ----

mod g38_screens {
    use super::{art, layout, opaque};
    use std::sync::OnceLock;

    use frontline_swap::board::screen::{bar_boxes, down_label, gap, page_scenes, page_screen, preview_ring_bands, ring_gap, screen, start_band_gaps, union, Talk};
    use frontline_swap::board::view::{art_dir, load_art, picture_bounds, preview_loop, Draw, Look, Pictures, Sprite, What};
    use frontline_swap::board::words::{Label, Lang, Words};
    use frontline_swap::board::{autoplay_frame, bar_box, bounds, Part, Shape, View, GROUND_Y, SCREEN_H, SCREEN_W};
    use frontline_swap::control::{Control, Places, Press};
    use frontline_swap::{Autoplayer, HandSetUp, Hit, HitSize, Match, Phase, Unit, DEFAULT_SEED, VIEW_STEPS};

    type Area = (f64, f64, f64, f64);

    /// Boxes that share only an edge, to within this, do not overlap.
    const EDGE: f64 = 0.01;
    // The limits of the spec.
    const SIGN_ABOVE: f64 = 8.0;
    const NAME_BOX_GAP: f64 = 6.0;
    const WASTED_GAP: f64 = 6.0;
    /// F3: `unit_down` at least this far from each end of its bar.
    const DOWN_SIDE: f64 = 2.0;
    /// F1: the letters of the number at least this far from both ends of the field.
    const FIELD_GAP: f64 = 4.0;
    /// The plate of `will_fall` may cover the top of the outline of a hunter by this much.
    const OUTLINE_COVER: f64 = 1.0;
    /// A unit stands still when it moves by less than this in a step.
    const STILL: f64 = 0.1;
    /// F1: the lower edge of each bar at least this far above the head of its own unit.
    const HEAD_GAP: f64 = 4.0;

    /// Where the end of the point of `will_fall` lies, by its distance to the places of the two
    /// units.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Side {
        Front,
        Same,
        Other,
    }

    /// One thing of "What may overlap" on a screen.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Kind {
        Bar(Unit),
        Tag(usize),
        Plate,
        Point,
        Sign,
        NameTag(Unit),
        Button,
        Down(Unit),
        /// A pop-up word, by its place among the pop-up words of the screen.
        Pop(usize),
        Wasted,
    }

    fn name(k: Kind) -> String {
        match k {
            Kind::Bar(u) => format!("the bar of {}", u.name()),
            Kind::Tag(i) => format!("the tag of hit {i}"),
            Kind::Plate => "the plate of will_fall".to_string(),
            Kind::Point => "the point of will_fall".to_string(),
            Kind::Sign => "the sign".to_string(),
            Kind::NameTag(u) => format!("the name tag of {}", u.name()),
            Kind::Button => "the SWAP button".to_string(),
            Kind::Down(u) => format!("unit_down of {}", u.name()),
            Kind::Pop(k) => format!("pop-up word {k}"),
            Kind::Wasted => "pop_wasted".to_string(),
        }
    }

    /// The things of the first line: none overlaps another.
    fn never(k: Kind) -> bool {
        matches!(k, Kind::Bar(_) | Kind::Tag(_) | Kind::Plate | Kind::Point | Kind::Sign | Kind::NameTag(_) | Kind::Button)
    }

    fn overlaps(a: Area, b: Area) -> bool {
        gap(a, b) < -EDGE
    }

    #[derive(Clone, Copy, Debug)]
    struct Thing {
        kind: Kind,
        area: Area,
        /// The place of its last item in the drawing order.
        last: usize,
    }

    fn downs(c: &Control, w: &Words) -> Vec<(Unit, Label)> {
        let v = View::of(c);
        Unit::BOTH.iter().filter_map(|&u| down_label(&v, layout(), w, u).map(|l| (u, l))).collect()
    }

    /// The kind of an item, but the pop-up words.
    fn kind_of(what: What, draw: &Draw, downs: &[(Unit, Label)]) -> Option<Kind> {
        Some(match (what, draw) {
            (What::G8(Part::Bar(u) | Part::Field(u) | Part::Lost(u) | Part::Fill(u) | Part::Mark(u) | Part::MarkEdge(u) | Part::Hp(u)), _) => Kind::Bar(u),
            (What::G8(Part::Hit(i) | Part::Damage(i)), _) => Kind::Tag(i),
            (What::Word("will_fall") | What::WordBox("will_fall"), _) => Kind::Plate,
            (What::WordBox("will_fall_point"), _) => Kind::Point,
            (What::Word("sign_took") | What::WordBox("sign_took"), _) => Kind::Sign,
            (What::TagPlate(u) | What::Tag(u), _) => Kind::NameTag(u),
            (What::G8(Part::Button | Part::ButtonEdge | Part::Arrow) | What::Word("btn_swap"), _) => Kind::Button,
            (What::Word("unit_down"), Draw::Label(l)) => Kind::Down(downs.iter().find(|(_, d)| d == l).map(|(u, _)| *u)?),
            (What::Word("pop_wasted"), _) => Kind::Wasted,
            _ => return None,
        })
    }

    /// The things of a screen, each once, with the box of all its items. The screen draws
    /// `unit_down` for the units that are down in the order of `Unit::BOTH`: the n-th is that of
    /// the n-th unit that is down (also when a test has moved it).
    fn things(p: &Pictures, downs: &[(Unit, Label)]) -> Vec<Thing> {
        let mut out: Vec<Thing> = Vec::new();
        let mut pops = 0;
        let mut down = 0;
        for (k, i) in p.items.iter().enumerate() {
            let kind = match i.what {
                What::Word("pop_both" | "pop_fell" | "pop_back") => {
                    pops += 1;
                    Kind::Pop(pops)
                }
                What::Word("unit_down") => {
                    down += 1;
                    match downs.get(down - 1) {
                        Some((u, _)) => Kind::Down(*u),
                        None => continue,
                    }
                }
                _ => match kind_of(i.what, &i.draw, downs) {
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

    /// For each clip, each frame and each row of its cell: the first x and the last x + 1 of
    /// the pixels that are not see-through, from the sheets as read.
    fn rows() -> &'static Vec<Vec<Vec<Option<(usize, usize)>>>> {
        static ROWS: OnceLock<Vec<Vec<Vec<Option<(usize, usize)>>>>> = OnceLock::new();
        ROWS.get_or_init(|| {
            let loaded = load_art(&art_dir());
            let clips = loaded.art.clips.as_ref().expect("every clip loads");
            clips
                .iter()
                .zip(&loaded.clip_images)
                .map(|(data, sheet)| {
                    let width = usize::from(sheet.width);
                    (0..u64::from(data.n))
                        .map(|k| {
                            let (sx, sy, cw, ch) = data.source(k);
                            let (sx, sy, cw, ch) = (sx as usize, sy as usize, cw as usize, ch as usize);
                            (0..ch)
                                .map(|y| {
                                    let mut xs = (0..cw).filter(|&x| sheet.bytes.get(((sy + y) * width + sx + x) * 4 + 3).is_some_and(|&a| a > 0));
                                    let first = xs.next()?;
                                    Some((first, xs.last().unwrap_or(first) + 1))
                                })
                                .collect()
                        })
                        .collect()
                })
                .collect()
        })
    }

    /// The least gap between a box and the part of a sprite that is not see-through, row by row
    /// of the frame as drawn, over the rows within `near` px above or below the box (none when
    /// no such row has a pixel).
    fn row_gap(s: &Sprite, b: Area, near: f64) -> Option<f64> {
        let frames = rows().get(s.clip.index())?;
        let frame = frames.get(s.frame as usize % frames.len())?;
        let (sx, sy) = (s.dest.2 / s.source.2, s.dest.3 / s.source.3);
        let mut least: Option<f64> = None;
        for (y, span) in frame.iter().enumerate() {
            let Some((x0, x1)) = *span else { continue };
            let row = (s.dest.0 + x0 as f64 * sx, s.dest.1 + y as f64 * sy, (x1 - x0) as f64 * sx, sy);
            if row.1 + row.3 < b.1 - near || row.1 > b.1 + b.3 + near {
                continue;
            }
            let g = gap(row, b);
            least = Some(least.map_or(g, |l: f64| l.min(g)));
        }
        least
    }

    /// What one screen shows, for the counts.
    #[derive(Default)]
    struct Facts {
        in_match: bool,
        changing: bool,
        hits: usize,
        down: bool,
        both_down: bool,
        fall: Option<Unit>,
        still: bool,
        /// A pop-up word over `will_fall`: how deep.
        pop_over_fall: Option<f64>,
        /// The plate or the point of `will_fall` over the outline of a hunter: how deep.
        outline_cover: Option<f64>,
        /// In a change of places with `will_fall`: the unit to which the end of its point is
        /// nearer.
        point_side: Option<Side>,
        /// The height of the lower edge of the bar of BIG and of SMALL over the ground.
        heights: [Option<f64>; 2],
        least: Vec<(&'static str, f64, String)>,
    }

    impl Facts {
        fn least(&mut self, group: &'static str, g: f64, what: String) {
            match self.least.iter_mut().find(|(k, ..)| *k == group) {
                Some(l) if g < l.1 => *l = (group, g, what),
                Some(_) => {}
                None => self.least.push((group, g, what)),
            }
        }
    }

    /// The rectangle of the bar of a unit as drawn.
    fn bar_rect(p: &Pictures, u: Unit) -> Option<Area> {
        p.items.iter().find_map(|i| match (i.what, &i.draw) {
            (What::G8(Part::Bar(x)), Draw::Shape(Shape::Rect { x: bx, y, w, h, .. })) if x == u => Some((*bx, *y, *w, *h)),
            _ => None,
        })
    }

    /// F1: how far the lower edge of the bar of a unit lies above the highest pixel of the
    /// picture of that unit that is not see-through, as drawn on this screen.
    fn own_head_gap(p: &Pictures, u: Unit) -> Option<f64> {
        let bar = bar_rect(p, u)?;
        let head = p.items.iter().find_map(|i| match (i.what, &i.draw) {
            (What::Unit(x), Draw::Sprite(s)) if x == u => art().clip(s.clip).and_then(|d| opaque().on_screen(s, d)),
            _ => None,
        })?;
        Some(head.1 - (bar.1 + bar.3))
    }

    /// The end of the point of `will_fall`: its lowest corner.
    fn point_tip(p: &Pictures) -> Option<(f64, f64)> {
        match p.find(What::WordBox("will_fall_point")) {
            Some(Draw::Shape(Shape::Triangle { a, b, c, .. })) => Some([*a, *b, *c].into_iter().fold(*a, |t, q| if q.1 > t.1 { q } else { t })),
            _ => None,
        }
    }

    /// Check 1 on one screen. `still`: both units moved by less than 0.1 px since the step
    /// before. `name_box`: the screen is a start band with the name line.
    fn check(p: &Pictures, c: &Control, w: &Words, still: bool) -> (Vec<String>, Facts) {
        let v = View::of(c);
        let m = v.m;
        let mut bad = Vec::new();
        let mut f = Facts { in_match: c.preview().is_none() && m.phase() == Phase::Walking, ..Facts::default() };
        let downs = downs(c, w);
        bad.extend(downs_drawn(p, &downs));
        let ts = things(p, &downs);
        let get = |k: Kind| ts.iter().find(|t| t.kind == k);
        let front = m.front();
        let at_rest = Places::at_rest(front);
        f.changing = Unit::BOTH.iter().any(|&u| (v.places.x(u) - at_rest.x(u)).abs() > EDGE);
        f.hits = m.hits_in_view().len();
        f.down = !m.both_stand();
        f.both_down = Unit::BOTH.iter().all(|&u| !m.stands(u));
        f.fall = get(Kind::Plate).map(|_| front);
        f.still = still && m.both_stand();

        // Never: the things of the first line overlap each other.
        for (k, a) in ts.iter().enumerate() {
            for b in &ts[k + 1..] {
                if never(a.kind) && never(b.kind) && overlaps(a.area, b.area) {
                    bad.push(format!("{} overlaps {} by {:.2} px", name(a.kind), name(b.kind), -gap(a.area, b.area)));
                }
            }
        }
        for t in ts.iter().filter(|t| matches!(t.kind, Kind::Bar(_) | Kind::Tag(_) | Kind::Plate | Kind::Point)) {
            let group = match t.kind {
                Kind::Bar(_) => "bar",
                Kind::Tag(_) => "tag",
                Kind::Plate => "plate of will_fall",
                _ => "point of will_fall",
            };
            for o in ts.iter().filter(|o| never(o.kind) && o.kind != t.kind) {
                // The plate and its point share their edge by design.
                if matches!((t.kind, o.kind), (Kind::Plate, Kind::Point) | (Kind::Point, Kind::Plate)) {
                    continue;
                }
                f.least(group, gap(t.area, o.area), format!("{} to {}", name(t.kind), name(o.kind)));
            }
        }
        // `unit_down` in the bar of its own unit, at least 2 px from each end, and over none of
        // the others.
        for (u, _) in &downs {
            let Some(d) = get(Kind::Down(*u)) else {
                bad.push(format!("unit_down of {} has no letters", u.name()));
                continue;
            };
            let Some(bar) = get(Kind::Bar(*u)) else {
                bad.push(format!("no bar of {}, which is down", u.name()));
                continue;
            };
            let (left, right) = (d.area.0 - bar.area.0, bar.area.0 + bar.area.2 - (d.area.0 + d.area.2));
            if left < DOWN_SIDE {
                bad.push(format!("unit_down of {} {left:.2} px from the left end of its bar and field (at least {DOWN_SIDE})", u.name()));
            }
            if right < DOWN_SIDE {
                bad.push(format!("unit_down of {} {right:.2} px from the right end of its bar (at least {DOWN_SIDE})", u.name()));
            }
            if d.area.1 < bar.area.1 - EDGE || d.area.1 + d.area.3 > bar.area.1 + bar.area.3 + EDGE {
                bad.push(format!("unit_down of {} not whole in its bar: {:?} in {:?}", u.name(), d.area, bar.area));
            }
            f.least("unit_down", left.min(right), format!("unit_down of {} to the ends of its bar", u.name()));
            for o in ts.iter().filter(|o| (never(o.kind) && o.kind != Kind::Bar(*u)) || matches!(o.kind, Kind::Down(x) if x != *u)) {
                if overlaps(d.area, o.area) {
                    bad.push(format!("unit_down of {} overlaps {} by {:.2} px", u.name(), name(o.kind), -gap(d.area, o.area)));
                }
            }
        }
        // The sign at least 8 px above the plate, and not touching a bar.
        if let Some(sign) = get(Kind::Sign) {
            if let Some(plate) = get(Kind::Plate) {
                let g = plate.area.1 - (sign.area.1 + sign.area.3);
                f.least("sign", g, "the plate of will_fall to the sign above it".to_string());
                if g < SIGN_ABOVE {
                    bad.push(format!("the sign ends {g:.2} px above the plate of will_fall (at least {SIGN_ABOVE})"));
                }
            }
            for bar in ts.iter().filter(|t| matches!(t.kind, Kind::Bar(_))) {
                let g = gap(sign.area, bar.area);
                f.least("sign", g, format!("the sign to {}", name(bar.kind)));
                if g <= EDGE {
                    bad.push(format!("the sign touches {} ({g:.2} px)", name(bar.kind)));
                }
            }
        }
        // The pictures of the units and the hunters (and the outlines of the hunters).
        let mut pictures: Vec<(usize, What, &Sprite, Area)> = Vec::new();
        for (k, i) in p.items.iter().enumerate() {
            if let (What::Unit(_) | What::Hunter(_) | What::Outline(_), Draw::Sprite(s)) = (i.what, &i.draw) {
                if let Some(b) = art().clip(s.clip).and_then(|d| opaque().on_screen(s, d)) {
                    pictures.push((k, i.what, s, b));
                }
            }
        }
        let picture_name = |w: What| match w {
            What::Unit(u) => format!("the picture of {}", u.name()),
            What::Hunter(n) => format!("hunter {n}"),
            What::Outline(n) => format!("the outline of hunter {n}"),
            _ => format!("{w:?}"),
        };
        // `will_fall` over no picture of a unit or a hunter; over the outline of a hunter by
        // at most 1 px.
        for fall in ts.iter().filter(|t| matches!(t.kind, Kind::Plate | Kind::Point)) {
            for (_, what, _, b) in &pictures {
                if !overlaps(fall.area, *b) {
                    continue;
                }
                if let What::Outline(_) = what {
                    let depth = fall.area.1 + fall.area.3 - b.1;
                    f.outline_cover = Some(f.outline_cover.map_or(depth, |d: f64| d.max(depth)));
                    if depth > OUTLINE_COVER + EDGE || fall.area.1 > b.1 {
                        bad.push(format!("{} covers {} by {depth:.2} px from its top (at most {OUTLINE_COVER})", name(fall.kind), picture_name(*what)));
                    }
                } else {
                    bad.push(format!("{} over {} by {:.2} px", name(fall.kind), picture_name(*what), -gap(fall.area, *b)));
                }
            }
        }
        // No picture over a bar, a tag or a word.
        let mut drawn: Vec<(usize, String, Area)> = ts.iter().filter(|t| matches!(t.kind, Kind::Bar(_) | Kind::Tag(_))).map(|t| (t.last, name(t.kind), t.area)).collect();
        for (k, i) in p.items.iter().enumerate() {
            if let What::Word(key) | What::WordBox(key) = i.what {
                if let Some(b) = picture_bounds(layout(), &i.draw) {
                    drawn.push((k, format!("the word {key}"), b));
                }
            }
        }
        for (k, what, _, b) in &pictures {
            for (j, n, a) in &drawn {
                if k > j && overlaps(*b, *a) {
                    bad.push(format!("{} drawn over {n}", picture_name(*what)));
                }
            }
        }
        // While both stand and stand still: no bar over a part of a unit picture that is not
        // see-through, row by row.
        if f.still {
            for (_, what, s, _) in pictures.iter().filter(|(_, w, ..)| matches!(w, What::Unit(_))) {
                for bar in ts.iter().filter(|t| matches!(t.kind, Kind::Bar(_))) {
                    if let Some(g) = row_gap(s, bar.area, 30.0) {
                        f.least("bar to a unit picture, row by row, at rest", g, format!("{} to {}", name(bar.kind), picture_name(*what)));
                        if g < -EDGE {
                            bad.push(format!("{} over {} row by row by {:.2} px", name(bar.kind), picture_name(*what), -g));
                        }
                    }
                }
            }
        }
        // F1: at every step each bar at least 4 px above the head of its own unit as drawn, at
        // one height over the ground (also while its unit is down), and the bar of BIG the higher.
        for u in Unit::BOTH {
            if let Some(g) = own_head_gap(p, u) {
                let group = if u == Unit::Big { "bar of BIG above the head of BIG" } else { "bar of SMALL above the head of SMALL" };
                f.least(group, g, format!("{} standing: {}", u.name(), m.stands(u)));
                if g < HEAD_GAP {
                    bad.push(format!("the bar of {} ends {g:.2} px above the head of its own unit (at least {HEAD_GAP})", u.name()));
                }
            }
            f.heights[usize::from(u == Unit::Small)] = bar_rect(p, u).map(|b| GROUND_Y - (b.1 + b.3));
        }
        if let [Some(big), Some(small)] = f.heights {
            if big <= small {
                bad.push(format!("the bar of BIG {big:.2} px over the ground, not higher than the bar of SMALL at {small:.2} px"));
            }
        }
        // The pop-up words: over no bar (and so over no unit_down); over will_fall allowed.
        for pop in ts.iter().filter(|t| matches!(t.kind, Kind::Pop(_))) {
            for o in &ts {
                if !overlaps(pop.area, o.area) {
                    continue;
                }
                match o.kind {
                    Kind::Bar(_) | Kind::Down(_) => bad.push(format!("{} over {}", name(pop.kind), name(o.kind))),
                    Kind::Plate | Kind::Point => {
                        let depth = -gap(pop.area, o.area);
                        f.pop_over_fall = Some(f.pop_over_fall.map_or(depth, |d: f64| d.max(depth)));
                    }
                    _ => {}
                }
            }
        }
        // `pop_wasted` at least 6 px from both bars.
        if let Some(wasted) = get(Kind::Wasted) {
            for bar in ts.iter().filter(|t| matches!(t.kind, Kind::Bar(_))) {
                let g = gap(wasted.area, bar.area);
                f.least("pop_wasted", g, format!("pop_wasted to {}", name(bar.kind)));
                if g < WASTED_GAP {
                    bad.push(format!("pop_wasted {g:.2} px from {} (at least {WASTED_GAP})", name(bar.kind)));
                }
            }
        }
        // Each bar, tag and word whole on the screen.
        let whole = |b: Area| b.0 >= -EDGE && b.1 >= -EDGE && b.0 + b.2 <= SCREEN_W + EDGE && b.1 + b.3 <= SCREEN_H + EDGE;
        for t in ts.iter().filter(|t| matches!(t.kind, Kind::Bar(_) | Kind::Tag(_))) {
            if !whole(t.area) {
                bad.push(format!("{} not whole on the screen: {:?}", name(t.kind), t.area));
            }
        }
        for i in &p.items {
            if let What::Word(key) | What::WordBox(key) = i.what {
                if let Some(b) = picture_bounds(layout(), &i.draw).filter(|b| !whole(*b)) {
                    bad.push(format!("the word {key} not whole on the screen: {b:?}"));
                }
            }
        }
        // The end of the point of `will_fall` between the ends of the bar of the unit in front,
        // at rest.
        if let Some(tip) = point_tip(p) {
            let bar = bar_box(at_rest, front);
            let g = (tip.0 - bar.0).min(bar.0 + bar.2 - tip.0);
            f.least("end of the point of will_fall", g, format!("to the nearer end of the bar of {} at rest", front.name()));
            if g < 0.0 {
                bad.push(format!("the end of the point of will_fall at x {:.2}, beside the bar of {} from {:.2} to {:.2}", tip.0, front.name(), bar.0, bar.0 + bar.2));
            }
            // With both units at their places at rest (also when one is down), the end of the
            // point nearer to the unit in front than to the other; the same distance fails too.
            // While they change places this is no limit: only counted.
            let (to_front, to_other) = ((tip.0 - v.places.x(front)).abs(), (tip.0 - v.places.x(front.other())).abs());
            let side = if (to_front - to_other).abs() <= EDGE {
                Side::Same
            } else if to_front < to_other {
                Side::Front
            } else {
                Side::Other
            };
            if f.changing {
                f.point_side = Some(side);
            } else {
                f.least("end of the point of will_fall nearer to the unit in front", to_other - to_front, format!("{} in front", front.name()));
                if side != Side::Front {
                    bad.push(format!("will_fall points at x {:.2}, {to_front:.2} px from {} in front and {to_other:.2} px from {}", tip.0, front.name(), front.other().name()));
                }
            }
        }
        // No ring of the preview touches a bar.
        for ring in preview_ring_bands(p) {
            for bar in ts.iter().filter(|t| matches!(t.kind, Kind::Bar(_))) {
                let g = ring_gap(&ring, bar.area);
                f.least("ring of the preview", g, format!("a ring to {}", name(bar.kind)));
                if g <= 0.0 {
                    bad.push(format!("a ring of the preview touches {} ({g:.2} px)", name(bar.kind)));
                }
            }
        }
        // The name line box of the start band at least 6 px from every bar.
        for g in start_band_gaps(p, layout()).into_iter().filter(|g| g.a == "name line box" && g.b.starts_with("bar ")) {
            f.least("name line box", g.gap, format!("the name line box to the {}", g.b));
            if g.gap < NAME_BOX_GAP {
                bad.push(format!("the name line box {:.2} px from the {} (at least {NAME_BOX_GAP})", g.gap, g.b));
            }
        }
        // F1: the letters of each number at least 4 px from both ends of its field.
        for u in Unit::BOTH {
            let field = p.items.iter().find_map(|i| match (i.what, &i.draw) {
                (What::G8(Part::Field(x)), Draw::Shape(Shape::Rect { x: fx, w: fw, .. })) if x == u => Some((*fx, *fw)),
                _ => None,
            });
            let number = p.items.iter().find_map(|i| match (i.what, &i.draw) {
                (What::G8(Part::Hp(x)), Draw::Shape(s @ Shape::Text { .. })) if x == u => Some(s),
                _ => None,
            });
            let (Some((fx, fw)), Some(s)) = (field, number) else { continue };
            let Some(g) = bounds(layout(), s) else { continue };
            let text = match s {
                Shape::Text { text, .. } => text.as_str(),
                _ => "",
            };
            let (left, right) = (g.0 - fx, fx + fw - (g.0 + g.2));
            f.least("number in its field", left.min(right), format!("{text} of {}", u.name()));
            if left < FIELD_GAP {
                bad.push(format!("the number {text} of {} {left:.2} px from the left end of its field (at least {FIELD_GAP})", u.name()));
            }
            if right < FIELD_GAP {
                bad.push(format!("the number {text} of {} {right:.2} px from the start of the fill (at least {FIELD_GAP})", u.name()));
            }
        }
        (bad, f)
    }

    /// The counts of check 1 in one word set.
    #[derive(Default)]
    struct Seen {
        steps: usize,
        before: usize,
        changing: usize,
        down: usize,
        both_down: usize,
        two_hits: usize,
        fall: [usize; 2],
        still: usize,
        pop_steps: usize,
        pop_deepest: Option<(f64, String)>,
        outline_deepest: Option<(f64, String)>,
        /// Steps of a match in a change of places with `will_fall`, by where the end of its point
        /// lies: nearer to the unit in front, at the same distance, nearer to the other unit.
        point_sides: [usize; 3],
        /// The run of steps, one after the other, at which the end is nearer to the other unit:
        /// the one going on and the longest, with where it ended.
        run: usize,
        longest_run: Option<(usize, String)>,
        /// The least and the greatest height of the bar of BIG and of SMALL over the ground.
        heights: [Option<(f64, f64)>; 2],
        least: Vec<(&'static str, f64, String)>,
        first: Vec<String>,
        problems: usize,
    }

    fn widen(r: &mut Option<(f64, f64)>, lo: f64, hi: f64) {
        *r = Some(r.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))));
    }

    fn deeper(a: &mut Option<(f64, String)>, d: f64, at: &str) {
        if a.as_ref().is_none_or(|(l, _)| d > *l) {
            *a = Some((d, at.to_string()));
        }
    }

    impl Seen {
        fn add(&mut self, at: &str, bad: Vec<String>, f: Facts) {
            for s in bad {
                self.problems += 1;
                let kind: String = s.chars().take_while(|c| *c != ':' && !c.is_ascii_digit()).collect();
                if self.first.len() < 40 && !self.first.iter().any(|p| p.starts_with(&kind)) {
                    self.first.push(format!("{s} ({at})"));
                }
            }
            for (group, g, what) in f.least {
                let what = format!("{what} ({at})");
                match self.least.iter_mut().find(|(k, ..)| *k == group) {
                    Some(l) if g < l.1 => *l = (group, g, what),
                    Some(_) => {}
                    None => self.least.push((group, g, what)),
                }
            }
            if let Some(d) = f.outline_cover {
                deeper(&mut self.outline_deepest, d, at);
            }
            if let Some(d) = f.pop_over_fall {
                self.pop_steps += 1;
                deeper(&mut self.pop_deepest, d, at);
            }
            for (k, h) in f.heights.iter().enumerate() {
                if let Some(h) = *h {
                    widen(&mut self.heights[k], h, h);
                }
            }
            if !f.in_match {
                self.before += 1;
                self.run = 0;
                return;
            }
            match f.point_side {
                Some(Side::Other) => {
                    self.point_sides[2] += 1;
                    self.run += 1;
                    if self.longest_run.as_ref().is_none_or(|(l, _)| self.run > *l) {
                        self.longest_run = Some((self.run, at.to_string()));
                    }
                }
                Some(side) => {
                    self.point_sides[usize::from(side == Side::Same)] += 1;
                    self.run = 0;
                }
                None => self.run = 0,
            }
            self.steps += 1;
            self.changing += usize::from(f.changing);
            self.down += usize::from(f.down);
            self.both_down += usize::from(f.both_down);
            self.two_hits += usize::from(f.hits >= 2);
            self.still += usize::from(f.still);
            if let Some(u) = f.fall {
                self.fall[usize::from(u == Unit::Small)] += 1;
            }
        }

        fn merge(&mut self, o: Seen) {
            self.steps += o.steps;
            self.before += o.before;
            self.changing += o.changing;
            self.down += o.down;
            self.both_down += o.both_down;
            self.two_hits += o.two_hits;
            self.still += o.still;
            self.pop_steps += o.pop_steps;
            for k in 0..2 {
                self.fall[k] += o.fall[k];
            }
            if let Some((d, at)) = o.pop_deepest {
                deeper(&mut self.pop_deepest, d, &at);
            }
            if let Some((d, at)) = o.outline_deepest {
                deeper(&mut self.outline_deepest, d, &at);
            }
            for k in 0..3 {
                self.point_sides[k] += o.point_sides[k];
            }
            if let Some((n, at)) = o.longest_run {
                if self.longest_run.as_ref().is_none_or(|(l, _)| n > *l) {
                    self.longest_run = Some((n, at));
                }
            }
            for k in 0..2 {
                if let Some((lo, hi)) = o.heights[k] {
                    widen(&mut self.heights[k], lo, hi);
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

    fn xs(c: &Control) -> [f64; 2] {
        let v = View::of(c);
        Unit::BOTH.map(|u| v.places.x(u))
    }

    fn is_still(before: Option<[f64; 2]>, now: [f64; 2]) -> bool {
        before.is_some_and(|b| (0..2).all(|k| (b[k] - now[k]).abs() < STILL))
    }

    /// One whole match of `player` on `seed`, then the start band after it, in both word sets.
    fn one_match(seed: u64, player: Autoplayer, sets: &[Words; 2]) -> [Seen; 2] {
        let mut seen: [Seen; 2] = Default::default();
        let mut c = Control::new(seed);
        let (mut look, mut talk) = (Look::new(), Talk::new());
        let mut before: Option<[f64; 2]> = None;
        while c.real().phase() != Phase::Over {
            autoplay_frame(&mut c, player);
            look.frame(1.0 / 60.0, &c);
            talk.frame(&look, &c);
            if c.preview().is_some() || c.real().phase() != Phase::Walking {
                continue;
            }
            let now = xs(&c);
            let still = is_still(before, now);
            before = Some(now);
            for (k, w) in sets.iter().enumerate() {
                let p = screen(&c, &look, &talk, art(), layout(), w);
                let (bad, f) = check(&p, &c, w, still);
                seen[k].add(&format!("seed {seed} {} clock {}", player.name(), c.real().clock()), bad, f);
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
            let p = screen(&c, &look, &talk, art(), layout(), w);
            let (bad, f) = check(&p, &c, w, true);
            seen[k].add(&format!("seed {seed} {} start band after the match", player.name()), bad, f);
        }
        seen
    }

    /// The screen with the items of `pick` moved by (dx, dy), for this test only.
    fn moved(p: &Pictures, pick: &dyn Fn(What, &Draw) -> bool, dx: f64, dy: f64) -> Pictures {
        let mut q = p.clone();
        for i in &mut q.items {
            if !pick(i.what, &i.draw) {
                continue;
            }
            match &mut i.draw {
                Draw::Shape(Shape::Text { x, baseline, .. }) => {
                    *x += dx;
                    *baseline += dy;
                }
                Draw::Shape(Shape::Rect { x, y, .. } | Shape::Edge { x, y, .. } | Shape::Circle { x, y, .. } | Shape::Ring { x, y, .. }) => {
                    *x += dx;
                    *y += dy;
                }
                Draw::Shape(Shape::Triangle { a, b, c, .. }) => {
                    for q in [a, b, c] {
                        q.0 += dx;
                        q.1 += dy;
                    }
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

    /// Moves every item of one thing.
    fn moved_kind(p: &Pictures, c: &Control, w: &Words, kind: Kind, dx: f64, dy: f64) -> Pictures {
        let downs = downs(c, w);
        moved(p, &|what, draw| kind_of(what, draw, &downs) == Some(kind), dx, dy)
    }

    /// The screen has a `unit_down` for each unit that is down, and no other.
    fn downs_drawn(p: &Pictures, downs: &[(Unit, Label)]) -> Option<String> {
        let n = p.items.iter().filter(|i| i.what == What::Word("unit_down")).count();
        (n != downs.len()).then(|| format!("{n} words unit_down for {} units down", downs.len()))
    }

    fn area(p: &Pictures, c: &Control, w: &Words, kind: Kind) -> Area {
        things(p, &downs(c, w)).into_iter().find(|t| t.kind == kind).unwrap_or_else(|| panic!("{} shows", name(kind))).area
    }

    fn given(m: Match, sign: bool) -> (Control, Look, Talk) {
        let look = if sign { Look::given(1000, [Some(988), None], [Some(988), None]) } else { Look::given(1000, [None, None], [None, None]) };
        (Control::with_match(m, false), look, Talk::given(1000, &[], false))
    }

    /// BIG in front with 30 HP, SMALL behind at full health, two big hits 30 and 69 steps away,
    /// and the sign of a big hit that BIG blocked 12 ticks before.
    fn two_hits_and_the_sign() -> (Control, Look, Talk) {
        let m = Match::by_hand(HandSetUp {
            seed: DEFAULT_SEED,
            clock: 600,
            front: Unit::Big,
            hp: [300, Unit::Small.full_hp()],
            hits: vec![Hit { clock: 630, size: HitSize::Big }, Hit { clock: 669, size: HitSize::Big }],
        });
        given(m, true)
    }

    /// Both at full health, BIG in front, one small hit as far away as the view shows: its tag
    /// waits at the right edge.
    fn one_tag_at_the_edge() -> (Control, Look, Talk) {
        let m = Match::by_hand(HandSetUp { seed: DEFAULT_SEED, clock: 600, front: Unit::Big, hp: [Unit::Big.full_hp(), Unit::Small.full_hp()], hits: vec![Hit { clock: 600 + VIEW_STEPS, size: HitSize::Small }] });
        given(m, false)
    }

    /// `unit` in front with 1 tenth and a big hit at the next step, stepped until it is down.
    fn down(unit: Unit) -> (Control, Look, Talk) {
        let mut hp = [Unit::Big.full_hp(), Unit::Small.full_hp()];
        hp[usize::from(unit == Unit::Small)] = 1;
        let mut m = Match::by_hand(HandSetUp { seed: DEFAULT_SEED, clock: 600, front: unit, hp, hits: vec![Hit { clock: 600, size: HitSize::Big }] });
        while m.stands(unit) {
            m.step();
        }
        given(m, false)
    }

    /// A screen of a check scene with `pop_wasted`, in a word set.
    fn with_wasted(w: &Words) -> (Pictures, Control) {
        use frontline_swap::board::screen::check_scenes;
        check_scenes(w, layout())
            .into_iter()
            .find_map(|s| {
                let p = screen(&s.control, &s.look, &s.talk, art(), layout(), w);
                p.find(What::Word("pop_wasted")).is_some().then_some((p, s.control))
            })
            .expect("a check scene shows pop_wasted")
    }

    /// The move that brings box `a` to `to` px from box `b` along the axis on which they are
    /// apart the most, and no farther than `to` on the other.
    fn bring(a: Area, b: Area, to: f64) -> (f64, f64) {
        let across = (b.0 - (a.0 + a.2)).max(a.0 - (b.0 + b.2));
        let down = (b.1 - (a.1 + a.3)).max(a.1 - (b.1 + b.3));
        let toward = |gap: f64, before: bool| if gap > to { (gap - to) * if before { 1.0 } else { -1.0 } } else { 0.0 };
        let dx = toward(across, a.0 + a.2 <= b.0);
        let dy = toward(down, a.1 + a.3 <= b.1);
        (dx, dy)
    }

    fn expect_one(at: &str, lang: Lang, bad: &[String], want: &str) {
        assert!(bad.len() == 1 && bad[0].starts_with(want), "{lang:?} {at}: found {bad:?}, not one line that starts with {want:?}");
        println!("G38 check 1 {lang:?}: {at}: found by that limit alone: {}", bad[0]);
    }

    #[test]
    fn g38_check1_bars_tags_and_words_in_whole_matches_the_preview_and_the_start_band() {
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
        let mut before: Option<[f64; 2]> = None;
        for s in preview_loop() {
            let now = xs(&s.control);
            let still = is_still(before, now);
            before = Some(now);
            for (k, w) in sets.iter().enumerate() {
                let p = screen(&s.control, &s.look, &s.talk, art(), layout(), w);
                let (bad, f) = check(&p, &s.control, w, still);
                seen[k].add(&format!("preview {}", s.name), bad, f);
            }
        }
        // The start band after a match with the name WWWWWWWW, with its name line.
        let band = page_scenes(DEFAULT_SEED).into_iter().find(|s| s.name == "start_band_name_line").expect("the start band with the name line");
        assert_eq!(band.page.name(), Some("WWWWWWWW"));
        for (k, w) in sets.iter().enumerate() {
            let (p, _) = page_screen(&band.page, &band.look, &band.talk, art(), layout(), w);
            assert_eq!(start_band_gaps(&p, layout()).iter().filter(|g| g.a == "name line box" && g.b.starts_with("bar ")).count(), 2, "{:?}: the name line box and both bars", w.lang);
            let (bad, f) = check(&p, band.page.control(), w, true);
            seen[k].add("the start band with the name line WWWWWWWW", bad, f);
        }
        let secs = started.elapsed().as_secs_f64();
        for (k, s) in seen.iter().enumerate() {
            let lang = sets[k].lang;
            for line in &s.first {
                println!("G38 check 1 {lang:?}: {line}");
            }
            assert_eq!(s.problems, 0, "{lang:?}: {} problems, the first of each kind above", s.problems);
            let mut least = s.least.clone();
            least.sort_by(|a, b| a.1.total_cmp(&b.1));
            for (group, g, what) in &least {
                println!("G38 check 1 {lang:?}: the smallest gap of the {group}: {g:.2} px, {what}");
            }
            let pop = s.pop_deepest.clone().map_or("-".to_string(), |(d, at)| format!("the deepest {d:.2} px ({at})"));
            let outline = s.outline_deepest.clone().map_or("never".to_string(), |(d, at)| format!("at most {d:.2} px ({at})"));
            println!(
                "G38 check 1 {lang:?}: {} matches; {} steps of a match looked at, {} of them in a change of places, {} with a unit down, {} with both down, {} with two hits or more, {} with will_fall and BIG in front, {} with will_fall and SMALL in front, {} with both standing still; {} screens of the preview and the start band; a pop-up word over will_fall at {} screens, {pop}; will_fall over the outline of a hunter: {outline}",
                jobs.len(),
                s.steps,
                s.changing,
                s.down,
                s.both_down,
                s.two_hits,
                s.fall[0],
                s.fall[1],
                s.still,
                s.before,
                s.pop_steps
            );
            for (what, n) in [("in a change of places", s.changing), ("with a unit down", s.down), ("with both down", s.both_down), ("with two hits", s.two_hits), ("with will_fall and BIG in front", s.fall[0]), ("with will_fall and SMALL in front", s.fall[1]), ("standing still", s.still)] {
                assert!(n > 0, "{lang:?}: no step {what}");
            }
            // F1: the bar of each unit at one height over the ground at every step; the smallest
            // gap over the head of its own unit.
            for (k, u) in Unit::BOTH.iter().enumerate() {
                let (lo, hi) = s.heights[k].unwrap_or_else(|| panic!("{lang:?}: no bar of {}", u.name()));
                println!("G38 F1 in check 1 {lang:?}: the lower edge of the bar of {} from {lo:.2} to {hi:.2} px over the ground at every step", u.name());
                assert!(hi - lo <= EDGE, "{lang:?}: the bar of {} at more than one height over the ground: {lo:.2} to {hi:.2}", u.name());
                let group = if *u == Unit::Big { "bar of BIG above the head of BIG" } else { "bar of SMALL above the head of SMALL" };
                let (_, g, at) = s.least.iter().find(|(k, ..)| *k == group).unwrap_or_else(|| panic!("{lang:?}: {group} never measured"));
                println!("G38 F1 in check 1 {lang:?}: the smallest gap from the bar of {} to the head of {} {g:.2} px ({at})", u.name(), u.name());
            }
            // (0) of 253m.go: in a change of places with will_fall, where the end of the point lies.
            let run = s.longest_run.clone().map_or("none".to_string(), |(n, at)| format!("{n} steps, ending at {at}"));
            println!(
                "G38 check 1 {lang:?}: {} matches: steps in a change of places with will_fall {}: the end of the point nearer to the unit in front at {}, at the same distance at {}, nearer to the other unit at {}; the longest run of the last: {run}",
                jobs.len(),
                s.point_sides.iter().sum::<usize>(),
                s.point_sides[0],
                s.point_sides[1],
                s.point_sides[2]
            );
        }

        for w in &sets {
            let lang = w.lang;
            // The check can fail: a bar, a tag, will_fall and unit_down each moved onto its
            // neighbour.
            let (c, look, talk) = two_hits_and_the_sign();
            let p = screen(&c, &look, &talk, art(), layout(), w);
            let (bad, _) = check(&p, &c, w, true);
            assert!(bad.is_empty(), "{lang:?}: two hits and the sign: {bad:?}");
            let (dc, dlook, dtalk) = down(Unit::Small);
            let dp = screen(&dc, &dlook, &dtalk, art(), layout(), w);
            let (bad, _) = check(&dp, &dc, w, true);
            assert!(bad.is_empty(), "{lang:?}: SMALL down: {bad:?}");
            let cases: [(&Pictures, &Control, Kind, Kind); 4] = [
                (&p, &c, Kind::Bar(Unit::Big), Kind::Bar(Unit::Small)),
                (&p, &c, Kind::Tag(0), Kind::Tag(1)),
                (&p, &c, Kind::Plate, Kind::Bar(Unit::Big)),
                (&dp, &dc, Kind::Down(Unit::Small), Kind::Bar(Unit::Big)),
            ];
            for (p, c, what, onto) in cases {
                let (a, b) = (area(p, c, w, what), area(p, c, w, onto));
                let q = moved_kind(p, c, w, what, b.0 - a.0, b.1 - a.1);
                let (bad, _) = check(&q, c, w, true);
                let found: Vec<&String> = bad.iter().filter(|s| s.contains(" overlaps ") && s.contains(&name(what)) && s.contains(&name(onto))).collect();
                assert!(!found.is_empty(), "{lang:?}: {} moved onto {} is not found: {bad:?}", name(what), name(onto));
                println!("G38 check 1 {lang:?}: {} moved onto {}: found: {}", name(what), name(onto), found[0]);
            }

            // It fails by one limit alone in each of these cases.
            // The plate of will_fall 7 px below the sign.
            let sign = area(&p, &c, w, Kind::Sign);
            let plate = area(&p, &c, w, Kind::Plate);
            let q = moved_kind(&p, &c, w, Kind::Plate, 0.0, sign.1 + sign.3 + 7.0 - plate.1);
            expect_one("the plate of will_fall 7 px below the sign", lang, &check(&q, &c, w, true).0, "the sign ends 7.00 px above the plate of will_fall");
            // The point at its earlier place, its end 20 px right of the left end of the plate,
            // with BIG in front: nearer to SMALL.
            let tip = point_tip(&p).unwrap_or_else(|| panic!("{lang:?}: the point shows"));
            let q = moved_kind(&p, &c, w, Kind::Point, plate.0 + 20.0 - tip.0, 0.0);
            expect_one("the end of the point at its earlier place, 20 px right of the left end of the plate, BIG in front", lang, &check(&q, &c, w, true).0, "will_fall points at x");
            // SMALL in front, a hit 96 steps away (its hunter far to the right): a slanted point
            // with its base at the left end of the plate, as wide as the point, and its end over
            // the bar of SMALL, halfway from the left end of that bar to the middle between the
            // two places: nearer to BIG.
            let (sc, slook, stalk) = given(hand(Unit::Small, [Unit::Big.full_hp(), 100], vec![Hit { clock: 600 + VIEW_STEPS, size: HitSize::Big }]), false);
            let sp = screen(&sc, &slook, &stalk, art(), layout(), w);
            let (bad, _) = check(&sp, &sc, w, true);
            assert!(bad.is_empty(), "{lang:?}: will_fall with SMALL in front: {bad:?}");
            let splate = area(&sp, &sc, w, Kind::Plate);
            let stip = point_tip(&sp).unwrap_or_else(|| panic!("{lang:?}: the point shows with SMALL in front"));
            let rest = Places::at_rest(Unit::Small);
            let sbar = bar_box(rest, Unit::Small);
            let middle = (rest.x(Unit::Big) + rest.x(Unit::Small)) / 2.0;
            assert!(sbar.0 < middle, "{lang:?}: no place over the bar of SMALL nearer to BIG");
            let end = sbar.0 + (middle - sbar.0) / 2.0;
            let width = frontline_swap::board::screen::WILL_FALL_POINT_W;
            let mut q = sp.clone();
            for i in q.items.iter_mut().filter(|i| i.what == What::WordBox("will_fall_point")) {
                if let Draw::Shape(Shape::Triangle { a, b, c: cc, .. }) = &mut i.draw {
                    let base = splate.1 + splate.3;
                    (*a, *b, *cc) = ((splate.0, base), (splate.0 + width, base), (end, stip.1));
                }
            }
            expect_one(&format!("a slanted point with its base in the plate and its end at x {end:.2} over the bar of SMALL, SMALL in front"), lang, &check(&q, &sc, w, true).0, "will_fall points at x");
            // The end of the point 1 px right of the bar of BIG, BIG in front, a hit 96 steps away:
            // beside the bar, and still nearer to BIG than to SMALL.
            let (fc, flook, ftalk) = given(hand(Unit::Big, [300, Unit::Small.full_hp()], vec![Hit { clock: 600 + VIEW_STEPS, size: HitSize::Big }]), false);
            let fp = screen(&fc, &flook, &ftalk, art(), layout(), w);
            let (bad, _) = check(&fp, &fc, w, true);
            assert!(bad.is_empty(), "{lang:?}: will_fall with BIG in front and the hit 96 steps away: {bad:?}");
            let ftip = point_tip(&fp).unwrap_or_else(|| panic!("{lang:?}: the point shows"));
            let bar = bar_box(Places::at_rest(Unit::Big), Unit::Big);
            let q = moved_kind(&fp, &fc, w, Kind::Point, bar.0 + bar.2 + 1.0 - ftip.0, 0.0);
            expect_one("the end of the point of will_fall 1 px right of the bar of BIG", lang, &check(&q, &fc, w, true).0, "the end of the point of will_fall at x");
            // A bar 3 px above the head of its own unit, with nothing overlapping: the first of
            // these units and scenes at which the bar moved down so is found by this limit alone.
            let small_front = given(hand(Unit::Small, [Unit::Big.full_hp(), Unit::Small.full_hp()], vec![]), false);
            let mut shown: Option<String> = None;
            'scenes: for (scene, (hc, hlook, htalk)) in [("BIG in front", two_hits_and_the_sign()), ("SMALL in front", small_front)] {
                let hp = screen(&hc, &hlook, &htalk, art(), layout(), w);
                for u in Unit::BOTH {
                    let g = own_head_gap(&hp, u).unwrap_or_else(|| panic!("{lang:?}: the bar and the picture of {}", u.name()));
                    let q = moved_kind(&hp, &hc, w, Kind::Bar(u), 0.0, g - 3.0);
                    let bad = check(&q, &hc, w, true).0;
                    let want = format!("the bar of {} ends 3.00 px above the head of its own unit", u.name());
                    println!("G38 check 1 {lang:?}: {scene}, the bar of {} moved down by {:.2} px to 3 px above its unit: {bad:?}", u.name(), g - 3.0);
                    if bad.len() == 1 && bad[0].starts_with(&want) {
                        let label = format!("the bar of {} 3 px above the head of its own unit, {scene}", u.name());
                        expect_one(&label, lang, &bad, &want);
                        shown = Some(label);
                        break 'scenes;
                    }
                }
            }
            assert!(shown.is_some(), "{lang:?}: no copy with a bar 3 px above its own unit found by that limit alone");
            // unit_down 1 px from the left end of its bar and field.
            let d = area(&dp, &dc, w, Kind::Down(Unit::Small));
            let sb = area(&dp, &dc, w, Kind::Bar(Unit::Small));
            let q = moved_kind(&dp, &dc, w, Kind::Down(Unit::Small), sb.0 + 1.0 - d.0, 0.0);
            expect_one("unit_down of SMALL 1 px from the left end of its bar and field", lang, &check(&q, &dc, w, true).0, "unit_down of SMALL 1.00 px from the left end");
            // A tag cut by 1 px at x 960; the number 120 of BIG 3 px from the start of the fill
            // and 3 px from the left end of its field.
            let (tc, tlook, ttalk) = one_tag_at_the_edge();
            let tp = screen(&tc, &tlook, &ttalk, art(), layout(), w);
            let (bad, _) = check(&tp, &tc, w, true);
            assert!(bad.is_empty(), "{lang:?}: one tag at the edge: {bad:?}");
            let t = area(&tp, &tc, w, Kind::Tag(0));
            assert!((t.0 + t.2 - SCREEN_W).abs() <= EDGE, "{lang:?}: the tag waits at the right edge: {t:?}");
            let q = moved_kind(&tp, &tc, w, Kind::Tag(0), 1.0, 0.0);
            expect_one("a tag cut by 1 px at x 960", lang, &check(&q, &tc, w, true).0, "the tag of hit 0 not whole on the screen");
            let Some(Draw::Shape(number @ Shape::Text { text, .. })) = tp.find(What::G8(Part::Hp(Unit::Big))) else { panic!("{lang:?}: the number of BIG") };
            assert_eq!(text, "120");
            let g = bounds(layout(), number).expect("the letters of 120");
            let Some(Draw::Shape(Shape::Rect { x: fx, w: fw, .. })) = tp.find(What::G8(Part::Field(Unit::Big))) else { panic!("{lang:?}: the field of BIG") };
            let hp_only = |what: What, _: &Draw| what == What::G8(Part::Hp(Unit::Big));
            let q = moved(&tp, &hp_only, fx + fw - 3.0 - (g.0 + g.2), 0.0);
            expect_one("120 of BIG 3 px from the start of the fill", lang, &check(&q, &tc, w, true).0, "the number 120 of BIG 3.00 px from the start of the fill");
            let q = moved(&tp, &hp_only, fx + 3.0 - g.0, 0.0);
            expect_one("120 of BIG 3 px from the left end of its field", lang, &check(&q, &tc, w, true).0, "the number 120 of BIG 3.00 px from the left end of its field");
            // A bar 5 px from the name line box.
            let (bp, _) = page_screen(&band.page, &band.look, &band.talk, art(), layout(), w);
            let near = start_band_gaps(&bp, layout()).into_iter().filter(|g| g.a == "name line box" && g.b.starts_with("bar ")).min_by(|a, b| a.gap.total_cmp(&b.gap)).expect("a bar near the name line box");
            let unit = if near.b == "bar BIG" { Unit::Big } else { Unit::Small };
            let name_box = frontline_swap::board::keypad::NAME_LINE_BOX;
            let ub = bar_boxes(&bp, layout()).into_iter().find(|(u, _)| *u == unit).expect("the bar").1;
            let (dx, dy) = bring(ub, name_box, 5.0);
            let q = moved_kind(&bp, band.page.control(), w, Kind::Bar(unit), dx, dy);
            expect_one(&format!("the {} 5 px from the name line box", near.b), lang, &check(&q, band.page.control(), w, true).0, "the name line box 5.00 px from the bar");
            // pop_wasted 5 px from a bar.
            let (wp, wc) = with_wasted(w);
            let (bad, _) = check(&wp, &wc, w, true);
            assert!(bad.is_empty(), "{lang:?}: the scene with pop_wasted: {bad:?}");
            let wa = area(&wp, &wc, w, Kind::Wasted);
            let nearest = bar_boxes(&wp, layout()).into_iter().min_by(|a, b| gap(wa, a.1).total_cmp(&gap(wa, b.1))).expect("a bar");
            let (dx, dy) = bring(wa, nearest.1, 5.0);
            let q = moved_kind(&wp, &wc, w, Kind::Wasted, dx, dy);
            expect_one(&format!("pop_wasted 5 px from the bar of {}", nearest.0.name()), lang, &check(&q, &wc, w, true).0, "pop_wasted 5.00 px from the bar");
        }
        println!("G38 check 1: the test took {secs:.1} s ({threads} threads) for the matches, the start bands and the preview");
    }

    /// What a case of check 3 must show at one of its steps at least, from the rules, the screen
    /// and its things.
    type Moment = Box<dyn Fn(&Match, &Pictures, &[Thing]) -> bool>;

    /// One hard case of check 3: set up by hand, looked at for `steps` frames of 1/60 s after
    /// its start (and at its start), each screen by the lines of check 1.
    struct Case {
        name: &'static str,
        start: (Control, Look, Talk),
        steps: usize,
        moment: Moment,
    }

    fn hand(front: Unit, hp: [i32; 2], hits: Vec<Hit>) -> Match {
        Match::by_hand(HandSetUp { seed: DEFAULT_SEED, clock: 600, front, hp, hits })
    }

    fn texts_of(p: &Pictures, u: Unit) -> Option<String> {
        p.items.iter().find_map(|i| match (i.what, &i.draw) {
            (What::G8(Part::Hp(x)), Draw::Shape(Shape::Text { text, .. })) if x == u => Some(text.clone()),
            _ => None,
        })
    }

    fn has(ts: &[Thing], k: Kind) -> bool {
        ts.iter().any(|t| t.kind == k)
    }

    /// The screen draws the health number of each unit that stands with the text of the rules.
    fn numbers_drawn(m: &Match, p: &Pictures) -> bool {
        Unit::BOTH.iter().filter(|&&u| m.stands(u)).all(|&u| texts_of(p, u) == Some(frontline_swap::board::hp_text(m.hp(u))))
    }

    fn cases() -> Vec<Case> {
        let full = [Unit::Big.full_hp(), Unit::Small.full_hp()];
        let both_down = {
            let mut m = hand(Unit::Big, [1, 1], vec![Hit { clock: 600, size: HitSize::Big }, Hit { clock: 640, size: HitSize::Big }]);
            while m.stands(Unit::Big) || m.stands(Unit::Small) {
                m.step();
            }
            m
        };
        vec![
            Case {
                name: "three digits for BIG, one for SMALL",
                start: given(hand(Unit::Big, [full[0], 90], vec![]), false),
                steps: 0,
                moment: Box::new(|m, p, _| hp_digits(m) == (3, 1) && numbers_drawn(m, p)),
            },
            Case { name: "one digit for BIG", start: given(hand(Unit::Big, [90, full[1]], vec![]), false), steps: 0, moment: Box::new(|m, p, _| hp_digits(m).0 == 1 && numbers_drawn(m, p)) },
            Case {
                name: "HP of 1 tenth on both, a small hit coming",
                start: given(hand(Unit::Big, [1, 1], vec![Hit { clock: 630, size: HitSize::Small }]), false),
                steps: 20,
                moment: Box::new(|m, p, ts| m.hp(Unit::Big) == 1 && m.hp(Unit::Small) == 1 && numbers_drawn(m, p) && has(ts, Kind::Plate)),
            },
            Case {
                name: "two tags 39 steps apart",
                start: given(hand(Unit::Big, full, vec![Hit { clock: 640, size: HitSize::Small }, Hit { clock: 679, size: HitSize::Big }]), false),
                steps: 45,
                moment: Box::new(|_, _, ts| has(ts, Kind::Tag(0)) && has(ts, Kind::Tag(1))),
            },
            Case { name: "will_fall with BIG in front and the sign", start: two_hits_and_the_sign(), steps: 10, moment: Box::new(|m, _, ts| m.front() == Unit::Big && has(ts, Kind::Plate) && has(ts, Kind::Sign)) },
            Case {
                name: "will_fall with SMALL in front",
                start: given(hand(Unit::Small, [full[0], 100], vec![Hit { clock: 630, size: HitSize::Big }]), false),
                steps: 10,
                moment: Box::new(|m, _, ts| m.front() == Unit::Small && has(ts, Kind::Plate)),
            },
            Case { name: "BIG down", start: down(Unit::Big), steps: 30, moment: Box::new(|_, _, ts| has(ts, Kind::Down(Unit::Big))) },
            Case { name: "SMALL down", start: down(Unit::Small), steps: 30, moment: Box::new(|_, _, ts| has(ts, Kind::Down(Unit::Small))) },
            Case { name: "both down", start: given(both_down, false), steps: 30, moment: Box::new(|_, _, ts| has(ts, Kind::Down(Unit::Big)) && has(ts, Kind::Down(Unit::Small))) },
            a_second_tag_comes(45),
        ]
    }

    /// Two tags 39 steps apart, the second coming into view some steps after the start: the
    /// first hit 90 steps away, the second 129, which comes into view (96 steps away) at frame
    /// 33 after the start. Looked at for `steps` frames after its start.
    fn a_second_tag_comes(steps: usize) -> Case {
        let full = [Unit::Big.full_hp(), Unit::Small.full_hp()];
        Case {
            name: "a second tag comes into view, 39 steps after the first",
            start: given(hand(Unit::Big, full, vec![Hit { clock: 690, size: HitSize::Small }, Hit { clock: 729, size: HitSize::Big }]), false),
            steps,
            moment: Box::new(|_, _, ts| has(ts, Kind::Tag(0)) && has(ts, Kind::Tag(1))),
        }
    }

    /// The text of `run_case` when the moment of a case never came.
    const NEVER_SHOWN: &str = "the moment of the case is never shown";

    /// The number of digits of the health numbers of BIG and SMALL as the rules give them.
    fn hp_digits(m: &Match) -> (usize, usize) {
        let d = |u: Unit| frontline_swap::board::hp_text(m.hp(u)).len();
        (d(Unit::Big), d(Unit::Small))
    }

    /// Runs a case in a word set: the number of frames that show its moment and the first of
    /// them, or what went wrong.
    fn run_case(case: &Case, w: &Words) -> Result<(usize, usize), String> {
        let (mut c, mut look, mut talk) = (case.start.0.clone(), case.start.1.clone(), case.start.2.clone());
        let mut shown = 0;
        let mut first: Option<usize> = None;
        let mut before: Option<[f64; 2]> = None;
        for k in 0..=case.steps {
            let now = xs(&c);
            let still = is_still(before, now);
            before = Some(now);
            let p = screen(&c, &look, &talk, art(), layout(), w);
            let (bad, _) = check(&p, &c, w, still);
            if !bad.is_empty() {
                return Err(format!("frame {k}: {bad:?}"));
            }
            if (case.moment)(c.real(), &p, &things(&p, &downs(&c, w))) {
                shown += 1;
                first.get_or_insert(k);
            }
            if k == 0 {
                if let (Some(a), Some(b)) = (texts_of(&p, Unit::Big), texts_of(&p, Unit::Small)) {
                    println!("G38 check 3 {:?}: {}: the health numbers {a:?} and {b:?}", w.lang, case.name);
                }
            }
            c.frame(1.0 / 60.0, &[]);
            look.frame(1.0 / 60.0, &c);
            talk.frame(&look, &c);
        }
        match first {
            Some(k) => Ok((shown, k)),
            None => Err(format!("{NEVER_SHOWN} in {} frames", case.steps + 1)),
        }
    }

    #[test]
    fn g38_check3_the_hardest_cases_keep_the_limits() {
        for w in Lang::BOTH.map(Words::of) {
            for case in cases() {
                match run_case(&case, &w) {
                    Ok((n, k)) => println!("G38 check 3 {:?}: {}: {} frames looked at, the moment at {n} of them from frame {k} on, no limit broken", w.lang, case.name, case.steps + 1),
                    Err(why) => panic!("{:?}: {}: {why}", w.lang, case.name),
                }
            }
            // A screen without one of the numbers that a moment asks for is found: the moment is
            // not shown on it.
            for case in cases().iter().filter(|c| c.name.starts_with("three digits") || c.name.starts_with("one digit") || c.name.starts_with("HP of 1 tenth")) {
                let (c, look, talk) = &case.start;
                let p = screen(c, look, talk, art(), layout(), &w);
                let ts = things(&p, &downs(c, &w));
                assert!((case.moment)(c.real(), &p, &ts), "{:?}: {}: the moment at its start", w.lang, case.name);
                for u in Unit::BOTH {
                    let mut q = p.clone();
                    q.items.retain(|i| i.what != What::G8(Part::Hp(u)));
                    let ts = things(&q, &downs(c, &w));
                    assert!(!(case.moment)(c.real(), &q, &ts), "{:?}: {}: a screen without the number of {} is not found", w.lang, case.name, u.name());
                    println!("G38 check 3 {:?}: {}: a copy of the screen without the number of {}: found, the moment is not shown", w.lang, case.name, u.name());
                }
            }
            // A case cut off before its moment is found, because the moment was never shown and
            // for no other reason: the second tag comes into view only at frame 33.
            let (_, first) = run_case(&a_second_tag_comes(45), &w).unwrap_or_else(|why| panic!("{:?}: the second tag: {why}", w.lang));
            assert!(first > 0, "{:?}: the moment of the second tag comes at the start", w.lang);
            let cut = a_second_tag_comes(first - 1);
            let found = run_case(&cut, &w).expect_err("the case cut off before its moment is found");
            assert!(found.starts_with(NEVER_SHOWN), "{:?}: the cut case fails for another reason: {found}", w.lang);
            println!("G38 check 3 {:?}: {}, cut off after frame {} (the moment from frame {first} on): found: {found}", w.lang, cut.name, first - 1);
        }
    }

    /// The letters of the texts that the glyph sheets of `l` do not hold, each with its letter.
    fn missing_letters(l: &glyph_sheet::Layout, shapes: &[Shape], labels: &[Label]) -> Vec<String> {
        let mut out = Vec::new();
        for s in shapes {
            let Shape::Text { text, .. } = s else { continue };
            match frontline_swap::board::text_quads(l, s) {
                Some((step, _, missing)) => out.extend(missing.into_iter().map(|ch| format!("{ch:?} of {text:?} at {step} px"))),
                None => out.push(format!("{text:?}: no letters")),
            }
        }
        for lab in labels {
            out.extend(lab.quads(l).1.into_iter().map(|ch| format!("{ch:?} of {:?} at {} px", lab.text, lab.step)));
        }
        out
    }

    #[test]
    fn g38_check4_no_letter_is_missing_in_the_numbers_the_tags_and_the_words_of_f3() {
        use frontline_swap::board::words::word_plan;
        use frontline_swap::board::{step_for, FONT_BYTES};
        let at = |text: String| Shape::Text { text, size: 30.0, x: 100.0, baseline: 100.0, centred: true, colour: [255, 255, 255, 255] };
        let mut shapes: Vec<Shape> = (0..=120).map(|n: i32| at(n.to_string())).collect();
        shapes.extend(["-6", "-16", "-38"].map(|t| at(t.to_string())));
        for w in Lang::BOTH.map(Words::of) {
            // The words of F3 as the screens draw them: will_fall, and unit_down at every second
            // of a unit that is down.
            let mut labels: Vec<Label> = Vec::new();
            let (c, look, talk) = two_hits_and_the_sign();
            let p = screen(&c, &look, &talk, art(), layout(), &w);
            labels.extend(p.items.iter().filter_map(|i| match (i.what, &i.draw) {
                (What::Word("will_fall"), Draw::Label(l)) => Some(l.clone()),
                _ => None,
            }));
            let (mut c, mut look, mut talk) = down(Unit::Small);
            while !c.real().stands(Unit::Small) {
                let p = screen(&c, &look, &talk, art(), layout(), &w);
                for i in &p.items {
                    if let (What::Word("unit_down"), Draw::Label(l)) = (i.what, &i.draw) {
                        if !labels.iter().any(|x| x.text == l.text) {
                            labels.push(l.clone());
                        }
                    }
                }
                c.frame(1.0 / 60.0, &[]);
                look.frame(1.0 / 60.0, &c);
                talk.frame(&look, &c);
            }
            assert!(labels.len() >= 2, "{:?}: will_fall and unit_down: {:?}", w.lang, labels.iter().map(|l| &l.text).collect::<Vec<_>>());
            let missing = missing_letters(layout(), &shapes, &labels);
            assert!(missing.is_empty(), "{:?}: {missing:?}", w.lang);
            println!(
                "G38 check 4 {:?}: {} numbers and tag texts at 30 px (from the letters of {} px) and the words {:?}: no letter missing",
                w.lang,
                shapes.len(),
                step_for(30.0),
                labels.iter().map(|l| (l.text.as_str(), l.step)).collect::<Vec<_>>()
            );
            // For this test only: the minus, a digit, a letter of will_fall and one of unit_down
            // taken out, one by one.
            let letter = |l: &Label| l.text.chars().find(|c| !c.is_whitespace() && !c.is_ascii_digit()).expect("a letter");
            let fall = &labels[0];
            let downs: Vec<&Label> = labels[1..].iter().collect();
            for (out_step, out_ch) in [(step_for(30.0), '-'), (step_for(30.0), '7'), (fall.step, letter(fall)), (downs[0].step, letter(downs[0]))] {
                let plan: Vec<(u16, Vec<char>)> = word_plan().into_iter().map(|(s, chars)| (s, chars.into_iter().filter(|c| (s, *c) != (out_step, out_ch)).collect())).collect();
                let less = glyph_sheet::build(FONT_BYTES, &plan).expect("the sheets without it").layout;
                let found = missing_letters(&less, &shapes, &labels);
                assert!(!found.is_empty() && found.iter().all(|s| s.starts_with(&format!("{out_ch:?} of "))), "{:?}: {out_ch:?} at {out_step} px taken out: {found:?}", w.lang);
                println!("G38 check 4 {:?}: {out_ch:?} at {out_step} px taken out: {} found, the first {}", w.lang, found.len(), found[0]);
            }
        }
    }
}
