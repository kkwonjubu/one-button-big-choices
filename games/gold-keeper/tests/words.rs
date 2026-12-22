//! G5 acceptance checks 1, 2 and 4 (docs/spec/G5_gold_keeper_words_screens.md): the two word
//! files, the glyphs of the font, and the result lines after shrink to fit. Also the size
//! ladder of section 3.

use std::collections::BTreeSet;
use std::path::PathBuf;

use gold_keeper::font::{fit_size, step_for, FontMetrics, EXTRA_CHARS, KOREAN_STEPS, LADDER};
use gold_keeper::screens::{fit_values, result_items, GOLD, RESULT_MAX_WIDTH, WHITE};
use gold_keeper::words::{fill, has_hangul, placeholders, Value, Words, ENGLISH, KEYS, KOREAN};

fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

#[test]
fn check1_both_files_have_exactly_the_keys_once() {
    for (name, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let w = Words::parse(file).unwrap_or_else(|e| panic!("{name}: {e}"));
        let keys = w.keys();
        assert_eq!(keys.len(), KEYS.len(), "{name}: number of keys");
        let set: BTreeSet<&str> = keys.iter().copied().collect();
        assert_eq!(set.len(), keys.len(), "{name}: a key shows up twice");
        let want: BTreeSet<&str> = KEYS.iter().copied().collect();
        assert_eq!(set, want, "{name}: keys differ from section 2");
        assert!(!file.lines().any(str::is_empty), "{name}: blank line");
    }
    println!("check1: both files have the {} keys of section 2, each once", KEYS.len());
}

#[test]
fn check1_same_placeholders_in_both_files() {
    let en = Words::parse(ENGLISH).unwrap();
    let ko = Words::parse(KOREAN).unwrap();
    let mut with = 0;
    for key in KEYS {
        let a = placeholders(en.raw(key));
        let b = placeholders(ko.raw(key));
        assert_eq!(a, b, "{key}: placeholder names differ");
        if !a.is_empty() {
            with += 1;
        }
    }
    println!("check1: {with} keys with placeholders, the same names in both files");
}

#[test]
fn check1_english_is_ascii_and_korean_is_the_spec_file() {
    assert!(ENGLISH.is_ascii(), "the English file is ASCII only");
    let spec = std::fs::read(repo("docs/spec/G5_words_ko.tsv")).unwrap();
    let here = std::fs::read(repo("games/gold-keeper/src/words_ko.tsv")).unwrap();
    assert_eq!(here, spec, "the Korean word file is byte for byte docs/spec/G5_words_ko.tsv");
    assert_eq!(KOREAN.as_bytes(), &spec[..], "the built-in Korean words are that file");
    assert!(has_hangul(KOREAN) && !has_hangul(ENGLISH));
}

#[test]
fn check1_english_words_follow_the_table_of_section_2() {
    let en = Words::parse(ENGLISH).unwrap();
    assert_eq!(en.raw("pop_lost"), "LOST  -{gold}");
    // G29 2.2: trips, presses outside the camp, and no seed.
    assert_eq!(
        en.raw("res_counts"),
        "trips {sorties}  kept {kept}  lost {lost}  presses outside the camp {wasted}"
    );
    assert_eq!(en.text("lost_wait", &[("secs", Value::Tenths(17))]), "back in 1.7s");
    assert_eq!(en.text("pop_kept", &[("gold", Value::Whole(140))]), "+140 KEPT");
    // A missing value stays visible.
    assert_eq!(fill("a {x} b", &[]), "a {x} b");
    assert_eq!(fill("{secs}s", &[("secs", Value::Tenths(-5))]), "-0.5s");
}

#[test]
fn check2_every_glyph_is_in_the_font() {
    let fm = FontMetrics::built_in();
    for (name, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let w = Words::parse(file).unwrap();
        let mut chars: BTreeSet<char> = EXTRA_CHARS.chars().collect();
        for t in w.visible_with_digits() {
            chars.extend(t.chars());
        }
        let missing: Vec<char> = chars.iter().copied().filter(|c| !fm.has(*c)).collect();
        assert!(missing.is_empty(), "{name}: not in the font: {missing:?}");
        println!("check2: {name}: {} different characters, all in the font", chars.len());
    }
}

#[test]
fn check4_every_result_line_fits_after_shrink() {
    let fm = FontMetrics::built_in();
    let values = fit_values();
    let result_keys = [
        "res_title", "fix_expired", "fix_late", "fix_never", "fix_wasted", "fix_zero", "fix_best",
        "best_first", "best_new", "best_same", "best_below", "res_counts", "res_again",
    ];
    for (name, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let w = Words::parse(file).unwrap();
        let mut lines = vec![("score", "9999".to_string(), 144.0, GOLD, 262.0)];
        for key in result_keys {
            let size = match key {
                "res_title" => 26.0,
                "res_counts" => 18.0,
                "res_again" => 20.0,
                _ => 22.0,
            };
            lines.push((key, w.text(key, &values), size, WHITE, 300.0));
        }
        let mut shrunk = Vec::new();
        for (line, item) in lines.clone().into_iter().zip(result_items(lines, &fm)) {
            let width = fm.width(&item.text, item.size);
            assert!(width <= RESULT_MAX_WIDTH + 1e-9, "{name} {}: {width}", item.key);
            assert!(!item.text.contains('{'), "{name} {}: a placeholder is left", item.key);
            if item.size < line.2 {
                shrunk.push(format!("{} {:.1} -> {:.1} px", item.key, line.2, item.size));
            }
        }
        println!("check4: {name}: all 14 result lines at most 840 px wide; shrunk: {shrunk:?}");
    }
    assert_eq!(fit_size(&fm, "x", 22.0, 840.0), 22.0);
}

#[test]
fn section1_the_build_feature_picks_the_word_set() {
    let active = Words::active();
    let want = if cfg!(feature = "korean") { KOREAN } else { ENGLISH };
    assert_eq!(active, Words::parse(want).unwrap());
    println!(
        "section1: this build shows {} words (title {:?})",
        if cfg!(feature = "korean") { "Korean" } else { "English" },
        active.text("title", &[])
    );
}

#[test]
fn section3_size_ladder_and_korean_steps() {
    assert_eq!(step_for(56.0, "415"), 60);
    assert_eq!(step_for(144.0, "9999"), 148);
    assert_eq!(step_for(22.0, "KEPT GOLD"), 24);
    // Korean text is taken from the Korean word file, so Hangul stays in that file only.
    let ko = Words::parse(KOREAN).unwrap();
    let (kept, bank, map) = (ko.raw("hud_kept"), ko.raw("btn_bank"), ko.raw("map_label"));
    assert!(has_hangul(kept) && has_hangul(bank) && has_hangul(map));
    assert_eq!(step_for(22.0, kept), 26);
    assert_eq!(step_for(54.0, bank), 40);
    assert_eq!(step_for(14.0, map), 16);
    // One Hangul syllable, written as an escape: U+AC00.
    let syllable = "\u{AC00}";
    for s in [10.0, 13.5, 27.0, 200.0, 7.0] {
        assert!(LADDER.contains(&step_for(s, "abc")));
        assert!(KOREAN_STEPS.contains(&step_for(s, syllable)));
    }
}
