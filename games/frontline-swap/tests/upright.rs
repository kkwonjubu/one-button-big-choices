//! Check 8 of docs/spec/G10b_frontline_swap_web_board.md (section 7), without a window: at
//! 540 x 960 the page shows the rotate screen and neither the match clock nor the preview
//! moves, and input is dropped; back at 960 x 540 the first frame adds no time and the match
//! goes on from the same step. Also the rotate screen of section 6 (as G6 section 7).

use frontline_swap::board::scores::{MapStore, GOLD};
use frontline_swap::board::upright::{is_upright, rotate_size, upright_screen, UprightGate, UprightShape, KOREAN_ROTATE_MAX};
use frontline_swap::board::words::{has_hangul, Lang, Words, KOREAN};
use frontline_swap::board::WHITE;
use frontline_swap::control::{Page, PageInput, Press};
use frontline_swap::{Phase, DEFAULT_SEED};

const DT: f64 = 1.0 / 60.0;

fn press() -> PageInput {
    PageInput { presses: vec![Press::Pointer], taps: vec![(480.0, 400.0)], ..PageInput::default() }
}

#[test]
fn check8_the_preview_stands_still_upright() {
    let mut page = Page::new(DEFAULT_SEED, MapStore::new());
    for _ in 0..40 {
        page.frame(DT, 960.0, 540.0, &PageInput::default(), 0).unwrap();
    }
    let steps = page.control().preview().unwrap().steps();
    let clock = page.control().preview().unwrap().rules().clock();
    for _ in 0..120 {
        assert_eq!(page.frame(DT, 540.0, 960.0, &press(), 0), None);
        assert!(page.upright());
    }
    assert_eq!(page.control().preview().unwrap().steps(), steps, "the preview does not move");
    assert_eq!(page.control().preview().unwrap().rules().clock(), clock);
    assert_eq!(page.control().real().phase(), Phase::Ready, "the presses were dropped");
    assert!(!page.control().started());
    // Back: the first frame adds no time, the next one goes on.
    assert_eq!(page.frame(DT, 960.0, 540.0, &PageInput::default(), 0).map(|(s, _)| s), Some(0.0));
    assert!(!page.upright());
    assert_eq!(page.control().preview().unwrap().steps(), steps);
    page.frame(DT, 960.0, 540.0, &PageInput::default(), 0).unwrap();
    assert!(page.control().preview().unwrap().steps() > steps);
    println!("check8: preview at step {steps} (clock {clock}) stays there through 120 upright frames with presses; back at 960 x 540 the first frame adds 0 s, then it goes on");
}

#[test]
fn check8_the_match_clock_stands_still_upright() {
    let mut page = Page::new(DEFAULT_SEED, MapStore::new());
    page.frame(DT, 960.0, 540.0, &press(), 0).unwrap();
    assert_eq!(page.control().real().phase(), Phase::Walking);
    for _ in 0..200 {
        page.frame(DT, 960.0, 540.0, &PageInput::default(), 0).unwrap();
    }
    // What the match is now, by its visible facts.
    let facts = |p: &Page<MapStore>| {
        let m = p.control().real();
        (m.clock(), m.phase(), m.front(), m.distance(), m.crossing(), m.counts(), p.control().carry(), format!("{:?}", p.control().places()))
    };
    let before = facts(&page);
    let clock = before.0;
    assert!(clock > 0);
    for _ in 0..300 {
        assert_eq!(page.frame(DT, 540.0, 960.0, &press(), 0), None);
    }
    assert_eq!(facts(&page), before, "the match does not move and takes no press");
    assert_eq!(page.frame(DT, 960.0, 540.0, &PageInput::default(), 0).map(|(s, _)| s), Some(0.0));
    assert_eq!(page.control().real().clock(), clock, "the first frame back adds no time");
    page.frame(DT, 960.0, 540.0, &PageInput::default(), 0).unwrap();
    assert_eq!(page.control().real().clock(), clock + 1, "then the match goes on from the same step");
    println!("check8: match clock {clock} stays through 300 upright frames with presses; back at 960 x 540: {clock}, then {}", clock + 1);
}

#[test]
fn upright_gate_and_rotate_screen() {
    assert!(is_upright(540.0, 960.0) && !is_upright(960.0, 540.0) && !is_upright(600.0, 600.0));
    let mut g = UprightGate::new();
    assert_eq!(g.frame(960.0, 540.0, 0.5), Some(0.5));
    assert_eq!(g.frame(540.0, 960.0, 0.5), None);
    assert_eq!(g.frame(540.0, 960.0, 3.0), None);
    assert_eq!(g.frame(960.0, 540.0, 0.5), Some(0.0));
    assert_eq!(g.frame(960.0, 540.0, 0.5), Some(0.5));
    for words in [Words::parse(Lang::Korean, KOREAN).unwrap(), Words::active()] {
        for (w, h) in [(540.0, 960.0), (390.0, 844.0), (1000.0, 1400.0)] {
            let s = upright_screen(w, h, &words);
            let lines: Vec<_> = s.shapes.iter().filter(|x| matches!(x, UprightShape::Lines { colour, .. } if *colour == WHITE)).collect();
            assert_eq!(lines.len(), 2, "two white phone outlines");
            assert!(s.shapes.iter().any(|x| matches!(x, UprightShape::Triangle { colour, .. } if *colour == GOLD)), "a gold arrow");
            assert_eq!(s.word.key, "rotate");
            assert_eq!(s.word.colour, WHITE);
            let size = rotate_size(w, &s.word.text);
            assert_eq!(s.word.size, size);
            if has_hangul(&s.word.text) {
                assert_eq!(size, (0.08 * w).min(KOREAN_ROTATE_MAX));
            } else {
                assert_eq!(size, 0.08 * w);
            }
            assert!(s.word.baseline < h && s.word.x == w / 2.0, "the word under them, inside the window");
        }
    }
    println!("upright: taller than wide pauses; the first frame back adds 0 s; two white phone outlines, a gold arrow and `rotate` in white at 8% of the width (at most {KOREAN_ROTATE_MAX} px for Korean)");
}
