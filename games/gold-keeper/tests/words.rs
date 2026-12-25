//! G5 acceptance checks 1, 2 and 4 (docs/spec/G5_gold_keeper_words_screens.md): the two word
//! files, the glyphs of the font, and the result lines after shrink to fit. Also the size
//! ladder of section 3.
//! With G47 (docs/spec/G47_english_name.md): the row `title` of the English word file (check 1),
//! and the characters of the letter sheet with the old and the new name (check 3).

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

/// The rows of the word table of a spec between two headings: (key, English).
fn spec_rows(path: &str, from: &str, to: &str) -> Vec<(String, String)> {
    let spec = std::fs::read_to_string(repo(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    let start = spec.find(from).unwrap_or_else(|| panic!("{path}: {from}"));
    let end = start + spec[start..].find(to).unwrap_or_else(|| panic!("{path}: {to}"));
    spec[start..end]
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Key |"))
        .map(|l| {
            let cells: Vec<&str> = l.trim_matches('|').split(" | ").map(str::trim).collect();
            assert!(cells.len() >= 2, "{path}: {l}");
            (cells[0].to_string(), cells[1].to_string())
        })
        .collect()
}

/// The row `title` of G47 2.1, the one row of its table.
fn g47_title() -> String {
    let rows = spec_rows("docs/spec/G47_english_name.md", "### 2.1 The words of the game", "### 2.2");
    assert_eq!(rows.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["title"], "the one row of G47 2.1");
    assert!(!rows[0].1.is_empty(), "the row of G47 2.1 has a word");
    rows[0].1.clone()
}

#[test]
fn g47_check1_the_title_row_of_the_english_words_is_the_row_of_2_1() {
    let title = g47_title();
    let file = std::fs::read_to_string(repo("games/gold-keeper/src/words_en.tsv")).unwrap();
    let rows: Vec<&str> = file.lines().filter(|l| l.starts_with("title\t")).collect();
    assert_eq!(rows.len(), 1, "one row title in the English word file");
    assert_eq!(rows[0], format!("title\t{title}"), "the row title of the English word file is the row of G47 2.1");
    assert_eq!(Words::parse(ENGLISH).unwrap().raw("title"), title, "the built-in English words have the row of G47 2.1");
    println!("G47 check 1: the row title of games/gold-keeper/src/words_en.tsv and of the built-in English words is {title:?}, the row of G47 2.1");
}

/// What the loading bakes, in the way of `bake_plan`, with this English word file.
fn plan_with(english: &str) -> Vec<(u16, Vec<char>)> {
    let mut all: Vec<char> = EXTRA_CHARS.chars().chain(gold_keeper::render::NAME_CHARS.chars()).collect();
    for file in [english, KOREAN] {
        for t in Words::parse(file).expect("word file parses").visible_with_digits() {
            all.extend(t.chars());
        }
    }
    all.sort_unstable();
    all.dedup();
    let mut ladder: Vec<char> = all.iter().copied().filter(|c| !gold_keeper::words::is_hangul(*c)).collect();
    ladder.extend(gold_keeper::render::NAME_CHARS.chars());
    ladder.sort_unstable();
    ladder.dedup();
    let mut steps: Vec<(u16, Vec<char>)> = LADDER.iter().map(|&s| (s, ladder.clone())).collect();
    steps.extend(KOREAN_STEPS.iter().map(|&s| (s, all.clone())));
    steps.sort_by(|a, b| b.0.cmp(&a.0));
    steps
}

#[test]
fn g47_check3_the_letter_sheet_is_the_same_with_the_old_and_the_new_title() {
    // The English word file with the row title of G5 section 2, the old name.
    let old_title = spec_rows("docs/spec/G5_gold_keeper_words_screens.md", "## 2. Words (English)", "## 3.").into_iter().find(|(k, _)| k == "title").expect("the row title of G5 section 2").1;
    assert_eq!(ENGLISH.lines().filter(|l| l.starts_with("title\t")).count(), 1, "one row title");
    let old_file: String = ENGLISH.lines().map(|l| if l.starts_with("title\t") { format!("title\t{old_title}\n") } else { format!("{l}\n") }).collect();
    let new = plan_with(ENGLISH);
    assert_eq!(new, gold_keeper::render::bake_plan(), "the plan here is that of the game");
    let old = plan_with(&old_file);
    assert_eq!(old.len(), LADDER.len() + KOREAN_STEPS.len(), "every step of the sheet");
    for ((step, before), (step_after, after)) in old.iter().zip(&new) {
        assert_eq!(step, step_after);
        assert!(!before.is_empty(), "step {step}: characters");
        let gone: String = before.iter().filter(|c| !after.contains(c)).collect();
        let came: String = after.iter().filter(|c| !before.contains(c)).collect();
        println!("G47 check 3: step {step}: {} characters with the title {old_title:?}, {} with the title {:?}; gone {gone:?}, new {came:?}", before.len(), after.len(), g47_title());
        assert_eq!(before, after, "step {step}: the same characters with the old and the new title");
    }
}
