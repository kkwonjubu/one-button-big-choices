//! G6 acceptance check 10 (docs/spec/G6_gold_keeper_web_board.md, section 10): the corrections
//! to the G5 screens, on the pure drawing state, in both languages. The text box of a word is
//! its em box (the font's typographic ascender and descender): the box the letters are drawn
//! in, which a band or a box edge must hold.

use std::path::PathBuf;

use gold_keeper::font::{em_box, FontMetrics};
use gold_keeper::render::{lowest_alpha, set_opaque};
use gold_keeper::screens::{
    carried_place, frame, panel_texts, pop_alpha, result_frame, Frame, Game, Layer, PopKind, Rgba, TextItem, LAYERS,
    LIGHT_GREY, LIGHT_RED, GREEN, RED, RESULT_BOX,
};
use gold_keeper::sheet::{Rig, P2};
use gold_keeper::view::{layout, time_text, view_state, Carried, Stage, SCREEN_H, SCREEN_W};
use gold_keeper::words::{Words, ENGLISH, KOREAN};
use gold_keeper::{Autoplayer, Match, Phase, DEFAULT_SEED};

fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

fn stage() -> Stage {
    Stage::new(Rig::load(&repo("materials/gold-keeper/art")).unwrap())
}

type Rect = (f64, f64, f64, f64);

fn holds(outer: Rect, inner: Rect) -> bool {
    outer.0 <= inner.0 && outer.1 <= inner.1 && outer.0 + outer.2 >= inner.0 + inner.2 && outer.1 + outer.3 >= inner.1 + inner.3
}

/// How far two rectangles overlap (the smaller of the two overlaps; 0 or less when apart).
fn overlap(a: Rect, b: Rect) -> f64 {
    let x = (a.0 + a.2).min(b.0 + b.2) - a.0.max(b.0);
    let y = (a.1 + a.3).min(b.1 + b.3) - a.1.max(b.1);
    x.min(y)
}

/// Apart without touching.
fn apart(a: Rect, b: Rect) -> bool {
    a.0 + a.2 < b.0 || b.0 + b.2 < a.0 || a.1 + a.3 < b.1 || b.1 + b.3 < a.1
}

fn inside(r: Rect) -> bool {
    r.0 >= 0.0 && r.1 >= 0.0 && r.0 + r.2 <= SCREEN_W && r.1 + r.3 <= SCREEN_H
}

fn em(t: &TextItem, fm: &FontMetrics) -> Rect {
    em_box(fm, &t.text, t.size, t.x, t.baseline, t.align)
}

fn banded(t: &TextItem) -> bool {
    matches!(t.key, "pop_kept" | "pop_lost" | "pop_wasted" | "lost_wait")
}

/// Check (a) on one frame; returns the number of bands.
fn check_bands(f: &Frame, fm: &FontMetrics, what: &str) -> usize {
    let words: Vec<&TextItem> = f.texts.iter().filter(|t| banded(t)).collect();
    assert_eq!(f.bands.len(), words.len(), "{what}: one band per word");
    for (t, (r, c)) in words.iter().zip(&f.bands) {
        let b = em(t, fm);
        assert!(holds(*r, b), "{what}: band {r:?} holds {} {b:?}", t.key);
        let w = fm.width(&t.text, t.size);
        assert!((r.2 - (w + 28.0)).abs() < 1e-9 && (r.0 + r.2 / 2.0 - 640.0).abs() < 1e-9, "{what}: as wide as the text plus 28, centred at 640");
        if t.key == "lost_wait" {
            assert_eq!((r.1, r.1 + r.3), (485.0, 515.0));
            assert!((c[3] - 0.75).abs() < 1e-6);
        } else {
            assert!((r.1 - (t.baseline - 27.0)).abs() < 1e-9 && (r.3 - 34.0).abs() < 1e-9, "{what}: 27 above to 7 below the base line");
            assert!((c[3] - 0.75 * t.colour[3]).abs() < 1e-6, "{what}: fades with the word");
        }
        assert_eq!(&c[..3], &[0.0, 0.0, 0.0]);
        assert!(inside(*r), "{what}: {r:?} inside 1280x720");
        assert!(apart(*r, layout::BANK), "{what}: {r:?} clear of the bank button");
        assert!(apart(*r, layout::MAP_BOX), "{what}: {r:?} clear of the map");
    }
    for (i, a) in f.bands.iter().enumerate() {
        for b in &f.bands[i + 1..] {
            assert!(overlap(a.0, b.0) <= 0.1, "{what}: bands {:?} and {:?} overlap by {}", a.0, b.0, overlap(a.0, b.0));
        }
    }
    f.bands.len()
}

#[test]
fn check10a_every_word_of_a_match_has_its_band() {
    let st = stage();
    let fm = FontMetrics::built_in();
    for (lang, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let words = Words::parse(file).unwrap();
        for player in [Autoplayer::Mash, Autoplayer::Never] {
            let mut g = Game::new(DEFAULT_SEED);
            let (mut ticks, mut bands, mut lost_wait) = (0, 0, 0);
            while !g.real().is_over() {
                let p = g.real().phase() == Phase::Ready || player.presses(g.real());
                g.tick(p, &st);
                let f = frame(&g, &st, &words, &fm);
                bands += check_bands(&f, &fm, &format!("{lang} {player:?} clock {}", g.real().clock()));
                lost_wait += f.texts.iter().filter(|t| t.key == "lost_wait").count();
                if let Some(t) = f.texts.iter().find(|t| t.key == "lost_wait") {
                    assert!((t.baseline - (500.0 + 0.36 * 24.0)).abs() < 1e-9, "lost_wait centred at y 500");
                }
                ticks += 1;
            }
            assert!(bands > 0);
            println!("check10a: {lang} {player:?}: {ticks} ticks, {bands} bands ({lost_wait} of lost_wait): each holds its word, none overlaps another by more than 0.1 px, none touches the bank button or the map, all inside 1280x720");
        }
    }
}

/// Relative luminance of an sRGB colour (0..1 channels).
fn luminance(c: [f64; 3]) -> f64 {
    let lin = |v: f64| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}

#[test]
fn check10b_word_colours_stand_out_on_their_band_over_lava() {
    let lava = [255.0 / 255.0, 153.0 / 255.0, 38.0 / 255.0];
    // 75% black over the lava colour.
    let band = lava.map(|v| v * 0.25);
    let lb = luminance(band);
    let words: [(&str, Rgba); 4] = [("pop_kept", GREEN), ("pop_lost", RED), ("pop_wasted", LIGHT_GREY), ("lost_wait", LIGHT_RED)];
    for (key, c) in words {
        let lw = luminance([f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]);
        let ratio = (lw.max(lb) + 0.05) / (lw.min(lb) + 0.05);
        assert!(ratio >= 3.0, "{key}: {ratio:.2}");
        println!("check10b: {key} {:?} on its band over lava (255,153,38): contrast {ratio:.2} to 1", &c[..3]);
    }
    assert_eq!(PopKind::Wasted.colour(), LIGHT_GREY, "pop_wasted is light grey");
}

#[test]
fn check10_pop_wasted_full_until_its_last_third_of_a_second() {
    assert_eq!(PopKind::Wasted.lasts(), 36, "still 0.6 s");
    for age in 0..36u32 {
        let left = f64::from(36 - age) / 60.0;
        let a = pop_alpha(PopKind::Wasted, left);
        if left >= 0.3 {
            assert_eq!(a, 1.0, "age {age}");
        } else {
            assert!((a - left / 0.3).abs() < 1e-12 && a < 1.0);
        }
    }
    // The others keep their time and fading.
    assert_eq!((PopKind::Kept.lasts(), PopKind::Lost.lasts()), (72, 96));
    assert_eq!(pop_alpha(PopKind::Kept, 0.5), 0.5);
    assert_eq!(pop_alpha(PopKind::Lost, 1.2), 1.0);
}

#[test]
fn check10c_red_flash_comes_before_the_bands_and_the_words() {
    let at = |l: Layer| LAYERS.iter().position(|x| *x == l).unwrap();
    assert!(at(Layer::World) < at(Layer::Panels));
    assert!(at(Layer::Panels) < at(Layer::RedFlash));
    assert!(at(Layer::RedFlash) < at(Layer::Bands));
    assert!(at(Layer::Bands) < at(Layer::Texts));
    println!("check10c: drawing order {LAYERS:?}");
}

/// The time text boxes at 22 px and 34 px (G5 section 10.4).
fn time_boxes(fm: &FontMetrics) -> Vec<Rect> {
    [(2700u32, layout::TIME_SIZE), (599, layout::TIME_SIZE_BIG), (60, layout::TIME_SIZE_BIG)]
        .iter()
        .map(|&(ticks, size)| layout::time_text_box(fm.width(&time_text(ticks), size), size))
        .collect()
}

#[test]
fn check10d_carried_gold_way_in_homeward() {
    let st = stage();
    let fm = FontMetrics::built_in();
    let words = Words::parse(ENGLISH).unwrap();
    let times = time_boxes(&fm);
    let (hw, hh) = layout::COIN_HALF;
    // Gold 1..999 as text classes: the "+N" widths that occur.
    let mut golds: Vec<(u32, f64)> = Vec::new();
    for gold in 1..=999u32 {
        let w = fm.width(&format!("+{gold}"), 60.0);
        if !golds.iter().any(|(_, x)| (*x - w).abs() < 1e-9) {
            golds.push((gold, w));
        }
    }
    let stand = st.carried_anchor(gold_keeper::view::VIEW_ORIGIN, 1.0);
    // Every Homeward tick of matches of all autoplayers on seeds 1207 and 1..40 (near-miss
    // holds included), each kind of drawing state once.
    let mut states: Vec<(u64, gold_keeper::view::ViewState)> = Vec::new();
    let (mut ticks, mut holds_seen) = (0, 0);
    for seed in std::iter::once(DEFAULT_SEED).chain(1..=40) {
        for player in [Autoplayer::Ideal, Autoplayer::React, Autoplayer::LateThenIdeal, Autoplayer::Mash] {
            let mut m = Match::new(seed);
            while !m.is_over() {
                m.step(player.presses(&m));
                if m.phase() != Phase::Homeward {
                    continue;
                }
                let v = view_state(&m, &st);
                ticks += 1;
                if v.hold || v.zoom != 1.0 {
                    holds_seen += 1;
                }
                assert_eq!(v.cam, gold_keeper::view::VIEW_ORIGIN);
                let key = (v.carried.map_or(0.0, |c| c.fly).to_bits(), v.zoom.to_bits());
                if !states.iter().any(|(k, s)| *k == key.0 && s.zoom.to_bits() == key.1) {
                    states.push((key.0, v));
                }
            }
        }
    }
    assert!(holds_seen > 0, "near-miss holds are among the ticks");
    let mut checked = 0u64;
    for (_, base) in &states {
        let f = base.carried.map_or(0.0, |c| c.fly);
        for coins in 1..=14u32 {
            for &(gold, _) in &golds {
                let mut v = base.clone();
                v.carried = Some(Carried { gold, coins, fly: f });
                let (texts, drawn) = panel_texts(&v, true, &st, &words, &fm);
                let plus = texts.iter().find(|t| t.key == "carried").unwrap();
                for (c, _, _) in &drawn {
                    let cb = (c.x - hw, c.y - hh, 2.0 * hw, 2.0 * hh);
                    for t in &times {
                        assert!(apart(cb, *t), "f {f}: coin {cb:?} touches the time box {t:?}");
                    }
                }
                if f >= 0.2 {
                    let b = em(plus, &fm);
                    for t in &times {
                        assert!(apart(b, *t), "f {f} gold {gold}: +N {b:?} touches the time box {t:?}");
                    }
                }
                // The place: from the standing place right to x 640, then up to y 102.
                let centre = P2::new(plus.x + fm.width(&plus.text, plus.size) / 2.0, plus.baseline);
                let want = carried_place(stand, f);
                assert!((centre.x - want.x).abs() < 1e-9 && (centre.y - want.y).abs() < 1e-9);
                checked += 1;
            }
        }
    }
    // At f = 0 the place is the standing place (the place in Camp); the way is right, then up,
    // each at an even pace, with no jump at f = 0.5.
    assert_eq!(carried_place(stand, 0.0), stand);
    assert!(stand.x < 640.0, "the standing place is left of x 640: {stand:?}");
    let mid = carried_place(stand, 0.5);
    assert!((mid.x - 640.0).abs() < 1e-12 && (mid.y - stand.y).abs() < 1e-12);
    let before = carried_place(stand, 0.5 - 1e-9);
    assert!((mid.x - before.x).abs() < 1e-6 && (mid.y - before.y).abs() < 1e-6, "no jump at f = 0.5");
    assert_eq!(carried_place(stand, 1.0), P2::new(640.0, 102.0));
    let steps: Vec<P2> = (0..=48).map(|i| carried_place(stand, f64::from(i) / 48.0)).collect();
    for w in steps.windows(2).take(24) {
        assert!(w[1].x > w[0].x && w[1].y == w[0].y, "only to the right");
        assert!(((w[1].x - w[0].x) - (640.0 - stand.x) / 24.0).abs() < 1e-9, "even pace");
    }
    for w in steps.windows(2).skip(24) {
        assert!(w[1].x == w[0].x && w[1].y < w[0].y, "only up");
        assert!(((w[0].y - w[1].y) - (stand.y - 102.0) / 24.0).abs() < 1e-9, "even pace");
    }
    // The same place in Camp at f = 0.
    let mut m = Match::new(DEFAULT_SEED);
    while !(m.phase() == Phase::Camp && m.carried_gold() > 0) {
        m.step(m.phase() == Phase::Ready);
    }
    let camp = view_state(&m, &st);
    assert_eq!(camp.zoom, 1.0);
    let (texts, _) = panel_texts(&camp, true, &st, &words, &fm);
    let plus = texts.iter().find(|t| t.key == "carried").unwrap();
    let mut home = camp.clone();
    home.carried = Some(Carried { fly: 0.0, ..camp.carried.unwrap() });
    home.zoom = 1.06;
    let (texts2, _) = panel_texts(&home, true, &st, &words, &fm);
    let plus2 = texts2.iter().find(|t| t.key == "carried").unwrap();
    assert_eq!((plus.x, plus.baseline), (plus2.x, plus2.baseline), "the hold does not zoom it");
    println!(
        "check10d: {ticks} Homeward ticks ({holds_seen} in a near-miss hold or its ease), {} drawing states x 1..14 coins x {} '+N' widths of gold 1..999 = {checked}: no coin touches the time box at 22 or 34 px, from f = 0.2 no '+N' either; way from ({:.2}, {:.2}) right to x 640, then up to y 102; no jump at f = 0.5",
        states.len(),
        golds.len(),
        stand.x,
        stand.y
    );
}

#[test]
fn check10e_result_title_at_140_inside_the_result_box() {
    let st = stage();
    let fm = FontMetrics::built_in();
    for (lang, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let words = Words::parse(file).unwrap();
        let m = gold_keeper::play(DEFAULT_SEED, Autoplayer::Ideal);
        let f = result_frame(&m, None, &st, &words, &fm);
        let t = f.texts.iter().find(|t| t.key == "res_title").unwrap();
        assert_eq!(t.baseline, 140.0);
        assert_eq!(t.size, 26.0);
        let b = em(t, &fm);
        assert!(b.1 >= RESULT_BOX.1, "{lang}: the title box starts at y {:.2}, the result box at {}", b.1, RESULT_BOX.1);
        println!("check10e: {lang}: res_title base line 140, its box from y {:.2} (result box top {})", b.1, RESULT_BOX.1);
    }
}

#[test]
fn check10f_page_colours() {
    let html = std::fs::read_to_string(repo("web/gold-and-gone/index.html")).unwrap();
    let style = |sel: &str| -> String {
        let at = html.find(&format!("{sel} {{")).unwrap_or_else(|| panic!("a rule for {sel}"));
        let end = html[at..].find('}').unwrap();
        html[at..at + end].to_string()
    };
    assert!(style("canvas").contains("background: #000000;"), "the canvas element is black");
    assert!(style("html, body").contains("background: #14161c;"), "the page keeps #14161c");
    // The engine loader files stay as they are (check 5 compares them byte for byte).
    println!("check10f: canvas background #000000, page #14161c");
}

#[test]
fn check10_pictures_are_written_opaque_with_their_colours() {
    let mut px = vec![10, 20, 30, 0, 200, 100, 50, 128, 1, 2, 3, 255];
    assert_eq!(lowest_alpha(&px), 0);
    set_opaque(&mut px);
    assert_eq!(px, vec![10, 20, 30, 255, 200, 100, 50, 255, 1, 2, 3, 255], "red, green and blue as read");
    assert_eq!(lowest_alpha(&px), 255);
}
