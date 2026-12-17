//! G6 acceptance check 2 (docs/spec/G6_gold_keeper_web_board.md, section 4): the name keypad,
//! its cells, its limits and its input order, and its words inside the screen.

use gold_keeper::font::FontMetrics;
use gold_keeper::keypad::{cells, key_at, keypad_layer, Key, KeyIn, Keypad, QUIET_TICKS, REFUSED_TICKS, ROWS};
use gold_keeper::sheet::P2;
use gold_keeper::view::{SCREEN_H, SCREEN_W};
use gold_keeper::words::{Words, ENGLISH, KOREAN};

/// A keypad past its quiet first 0.5 s.
fn ready(name: &str) -> Keypad {
    let mut k = Keypad::open(name);
    for _ in 0..QUIET_TICKS {
        k.tick();
    }
    k
}

fn centre(r: (f64, f64, f64, f64)) -> P2 {
    P2::new(r.0 + r.2 / 2.0, r.1 + r.3 / 2.0)
}

#[test]
fn check2_every_cell_maps_to_its_key() {
    let all = cells();
    assert_eq!(all.len(), 38);
    // The rows of the spec, cells 112 x 88 with 8 px gaps from (44, 213).
    for (row, keys) in ROWS.iter().enumerate() {
        for (col, c) in keys.chars().enumerate() {
            let r = all.iter().find(|(k, _)| *k == Key::Char(c)).unwrap().1;
            assert_eq!(r, (44.0 + 120.0 * col as f64, 213.0 + 96.0 * row as f64, 112.0, 88.0), "{c}");
        }
    }
    let del = all.iter().find(|(k, _)| *k == Key::Del).unwrap().1;
    let ok = all.iter().find(|(k, _)| *k == Key::Ok).unwrap().1;
    assert_eq!(del, (764.0, 501.0, 232.0, 88.0), "DEL at column 6, double width");
    assert_eq!(ok, (1004.0, 501.0, 232.0, 88.0), "OK at column 8, double width");
    let mut taps = 0;
    for (k, r) in &all {
        let (x, y, w, h) = *r;
        for p in [centre(*r), P2::new(x, y), P2::new(x + w - 0.01, y + h - 0.01), P2::new(x + 1.0, y + h - 1.0)] {
            assert_eq!(key_at(p), Some(*k), "{k:?} at {p:?}");
            taps += 1;
        }
        // Just outside each side: another key or nothing, never this one.
        for p in [P2::new(x - 0.5, y + 1.0), P2::new(x + w + 0.5, y + 1.0), P2::new(x + 1.0, y - 0.5), P2::new(x + 1.0, y + h + 0.5)] {
            assert_ne!(key_at(p), Some(*k), "{k:?} outside at {p:?}");
        }
        assert!(x >= 0.0 && y >= 0.0 && x + w <= SCREEN_W && y + h <= SCREEN_H);
    }
    // Gaps and the empty end of the last row do nothing.
    for p in [P2::new(160.0, 250.0), P2::new(60.0, 305.0), P2::new(760.0, 540.0), P2::new(1000.0, 540.0), P2::new(20.0, 20.0), P2::new(640.0, 680.0)] {
        assert_eq!(key_at(p), None, "{p:?}");
    }
    println!("check2: 38 cells (36 letters and digits, DEL, OK) at the places of the spec; {taps} taps map to their key; gaps and outside do nothing");
}

#[test]
fn check2_taps_type_delete_and_accept() {
    let mut k = ready("");
    let tap = |c: char| centre(cells().into_iter().find(|(k, _)| *k == Key::Char(c)).unwrap().1);
    let del = centre(cells().into_iter().find(|(k, _)| *k == Key::Del).unwrap().1);
    let ok = centre(cells().into_iter().find(|(k, _)| *k == Key::Ok).unwrap().1);
    assert_eq!(k.input(&[tap('A'), tap('7'), tap('Z')], &[]), None);
    assert_eq!(k.name(), "A7Z");
    assert_eq!(k.input(&[del], &[]), None);
    assert_eq!(k.name(), "A7");
    assert_eq!(k.input(&[P2::new(5.0, 5.0)], &[]), None, "a tap outside the cells does nothing");
    assert_eq!(k.name(), "A7");
    assert_eq!(k.input(&[ok], &[]), Some("A7".to_string()));
}

#[test]
fn check2_at_most_eight_letters() {
    let mut k = ready("");
    let keys: Vec<KeyIn> = "abcdefghijk".chars().map(KeyIn::Char).collect();
    k.input(&[], &keys);
    assert_eq!(k.name(), "ABCDEFGH", "upper case, at most 8");
    k.input(&[], &[KeyIn::Char('Z')]);
    assert_eq!(k.name(), "ABCDEFGH");
    k.input(&[], &[KeyIn::Char('-'), KeyIn::Char(' ')]);
    assert_eq!(k.name(), "ABCDEFGH");
    k.input(&[], &[KeyIn::Backspace, KeyIn::Char('9')]);
    assert_eq!(k.name(), "ABCDEFG9");
    println!("check2: at most 8 letters and digits, typed keys upper case, Backspace removes");
}

#[test]
fn check2_empty_name_is_refused() {
    let fm = FontMetrics::built_in();
    let words = Words::parse(ENGLISH).unwrap();
    let mut k = ready("");
    let ok = centre(cells().into_iter().find(|(k, _)| *k == Key::Ok).unwrap().1);
    assert_eq!(k.input(&[ok], &[]), None, "OK refused");
    assert_eq!(k.input(&[], &[KeyIn::Accept]), None, "Space and Enter refused");
    assert!(k.refused_now());
    let hint = |k: &Keypad| keypad_layer(k, &words, &fm).2.into_iter().find(|t| t.key == "name_empty").unwrap();
    assert_eq!(hint(&k).size, 26.0, "26 px after a refused OK");
    assert_eq!(hint(&k).colour[3], 1.0, "steady");
    for _ in 0..REFUSED_TICKS {
        k.tick();
    }
    assert!(!k.refused_now(), "for 1.5 s");
    assert_eq!(hint(&k).size, 24.0);
    // OK is grey with an empty name and green with one.
    let (boxes, _, _) = keypad_layer(&k, &words, &fm);
    let ok_fill = boxes.iter().find(|(r, _)| r.0 == 1004.0 && r.1 == 501.0).unwrap().1;
    k.input(&[], &[KeyIn::Char('Q')]);
    let (boxes, _, texts) = keypad_layer(&k, &words, &fm);
    let ok_fill_named = boxes.iter().find(|(r, _)| r.0 == 1004.0 && r.1 == 501.0).unwrap().1;
    assert!(ok_fill[1] < 0.5 && ok_fill_named[1] > ok_fill_named[0], "grey {ok_fill:?}, then green {ok_fill_named:?}");
    assert!(texts.iter().any(|t| t.key == "name_next") && !texts.iter().any(|t| t.key == "name_empty"));
    assert_eq!(k.input(&[], &[KeyIn::Accept]), Some("Q".to_string()));
    println!("check2: an empty name is refused (OK, Space, Enter); the hint is 26 px and steady for 1.5 s");
}

#[test]
fn check2_no_input_in_the_first_half_second() {
    let mut k = Keypad::open("");
    let tap = centre(cells().into_iter().find(|(k, _)| *k == Key::Char('A')).unwrap().1);
    for t in 0..QUIET_TICKS {
        assert_eq!(k.input(&[tap], &[KeyIn::Char('B'), KeyIn::Accept]), None);
        assert_eq!(k.name(), "", "tick {t}");
        k.tick();
    }
    k.input(&[tap], &[]);
    assert_eq!(k.name(), "A", "counts from 0.5 s on");
    println!("check2: no input counts for the first {QUIET_TICKS} ticks (0.5 s)");
}

#[test]
fn check2_two_keys_in_one_frame_keep_their_order() {
    let mut k = ready("");
    k.input(&[], &[KeyIn::Char('b'), KeyIn::Char('a')]);
    assert_eq!(k.name(), "BA");
    k.input(&[], &[KeyIn::Char('3'), KeyIn::Char('1'), KeyIn::Char('2')]);
    assert_eq!(k.name(), "BA312");
    println!("check2: two physical keys in one frame keep their order and both count");
}

#[test]
fn keypad_words_stay_inside_in_both_languages() {
    let fm = FontMetrics::built_in();
    for (lang, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let words = Words::parse(file).unwrap();
        let mut count = 0;
        for name in ["", "W", "WWWWWWWW", "MM00MM00"] {
            let mut k = ready(name);
            for _ in 0..3 {
                let (_, _, texts) = keypad_layer(&k, &words, &fm);
                for t in &texts {
                    let b = t.bounds(&fm);
                    assert!(b.0 >= 0.0 && b.1 >= 0.0 && b.0 + b.2 <= SCREEN_W && b.1 + b.3 <= SCREEN_H, "{lang} {} {b:?}", t.key);
                    count += 1;
                }
                // Each key word fits its cell.
                for t in texts.iter().filter(|t| t.key.starts_with("key_")) {
                    let w = fm.width(&t.text, t.size);
                    assert!(w <= 112.0 * 2.0 + 8.0 - 8.0, "{lang} {}: {w}", t.key);
                }
                k.input(&[], &[KeyIn::Accept]);
                for _ in 0..REFUSED_TICKS {
                    k.tick();
                }
            }
        }
        println!("keypad: {lang}: {count} text boxes inside 1280x720");
    }
}

#[test]
fn name_title_stands_clear_of_name_sub_in_both_languages() {
    use gold_keeper::font::em_box;
    let fm = FontMetrics::built_in();
    for (lang, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let words = Words::parse(file).unwrap();
        let (_, _, texts) = keypad_layer(&ready(""), &words, &fm);
        let find = |key: &str| texts.iter().find(|t| t.key == key).unwrap_or_else(|| panic!("{key}"));
        let em = |key: &str| {
            let t = find(key);
            em_box(&fm, &t.text, t.size, t.x, t.baseline, t.align)
        };
        let (title, sub) = (em("name_title"), em("name_sub"));
        let gap = sub.1 - (title.1 + title.3);
        assert!(gap >= 8.0, "{lang}: {gap} px between name_title and name_sub");
        assert!(title.0 >= 0.0 && title.1 >= 0.0 && title.0 + title.2 <= SCREEN_W && title.1 + title.3 <= SCREEN_H, "{lang}: name_title {title:?}");
        println!(
            "keypad title: {lang}: name_title em box y {:.2}..{:.2}, name_sub from y {:.2}, gap {gap:.2} px (at least 8)",
            title.1,
            title.1 + title.3,
            sub.1
        );
    }
}

#[test]
fn every_name_character_is_in_the_font() {
    let fm = FontMetrics::built_in();
    let chars = gold_keeper::render::NAME_CHARS;
    let missing: Vec<char> = chars.chars().filter(|c| !fm.has(*c)).collect();
    assert!(missing.is_empty(), "not in the font: {missing:?}");
    let plan = gold_keeper::render::bake_plan();
    for (step, baked) in &plan {
        assert!(chars.chars().all(|c| baked.contains(&c)), "step {step} bakes every name character");
    }
    println!("keypad: the {} name characters are in the font and baked at all {} steps", chars.len(), plan.len());
}
