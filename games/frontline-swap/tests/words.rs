//! Checks 1 to 5 of docs/spec/G10a_frontline_swap_words_sound.md (section 8): the two word
//! files, the glyphs of the font, the one glyph plan, the fit of every centred line and the
//! lines of the result screen. Both word sets are checked in either build.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::OnceLock;

use frontline_swap::board::screen::{fall_lines, fix_texts, result_places, secs_tenths, sign_box};
use frontline_swap::board::view::view_plan;
use frontline_swap::board::words::{
    has_hangul, placeholders, sample_texts, sizes, width_at, word_glyph_sheets, word_plan, word_step, CharMap, Label, Lang, Value, Words,
    ENGLISH, EXTRA_CHARS, FIT_WIDTH, KEYS, KOREAN, KOREAN_STEPS, SIGN_STEP,
};
use frontline_swap::board::{FONT_BYTES, SCREEN_W, WHITE};
use frontline_swap::{Fall, FixLine, Unit};
use glyph_sheet::Layout;

fn layout() -> &'static Layout {
    static LAYOUT: OnceLock<Layout> = OnceLock::new();
    LAYOUT.get_or_init(|| word_glyph_sheets().layout)
}

fn repo(p: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(p)
}

/// SHA-256 of some bytes, as lower-case hex (the same function as the Gold Keeper web test).
fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
        0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
        0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
        0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[test]
fn sha256_of_known_strings() {
    assert_eq!(sha256(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn check1_both_files_have_exactly_the_45_keys_in_order_once() {
    for lang in Lang::BOTH {
        let w = Words::parse(lang, lang.file()).unwrap();
        assert_eq!(w.keys(), KEYS.to_vec(), "{lang:?}: the keys of section 2 in the same order");
        let once: BTreeSet<&str> = w.keys().into_iter().collect();
        assert_eq!(once.len(), 45, "{lang:?}: each key once");
    }
    println!("check 1: both word files have exactly the 45 keys of section 2 (without res_counts, G35 2.1) in the same order, each once");
}

#[test]
fn check1_same_placeholders_in_both_files() {
    let (en, ko) = (Words::of(Lang::English), Words::of(Lang::Korean));
    let mut with = 0;
    for key in KEYS {
        assert_eq!(placeholders(en.raw(key)), placeholders(ko.raw(key)), "{key}");
        with += usize::from(!placeholders(en.raw(key)).is_empty());
    }
    println!("check 1: every key has the same placeholder names in both files ({with} keys have placeholders)");
}

#[test]
fn check1_english_is_ascii_and_korean_has_the_sha256_of_the_spec_file() {
    assert!(ENGLISH.is_ascii(), "the English file is ASCII only");
    let spec = std::fs::read(repo("docs/spec/G10a_words_ko.tsv")).unwrap();
    let here = std::fs::read(repo("games/frontline-swap/src/words_ko.tsv")).unwrap();
    let (a, b) = (sha256(&spec), sha256(&here));
    assert_eq!(a, b, "the Korean word file has the SHA-256 of docs/spec/G10a_words_ko.tsv");
    assert_eq!(KOREAN.as_bytes(), &spec[..], "the built-in Korean words are that file");
    assert!(has_hangul(KOREAN) && !has_hangul(ENGLISH));
    println!("check 1: the English file is ASCII only; the Korean file and docs/spec/G10a_words_ko.tsv have SHA-256 {b}");
}

#[test]
fn check1_english_words_follow_the_table_of_section_2() {
    let en = Words::of(Lang::English);
    assert_eq!(en.raw("title"), "Frontline Swap");
    assert_eq!(en.raw("start_2"), "enemies hit only the one in front - put BIG in front of big ones");
    assert_eq!(
        en.raw("fall_other"),
        "Fall to fix, at {secs} s: {unit} took {dmg} with {hp} HP. {other} had {other_hp} HP behind."
    );
    // G35 2.1: the grey line of the three counts is gone from both files.
    for lang in Lang::BOTH {
        assert!(!Words::of(lang).keys().contains(&"res_counts"), "{lang:?}: no res_counts");
    }
    assert_eq!(en.raw("board_mine"), "YOUR RUN: #{rank}   {name}   {m} m");
    assert_eq!(en.unit(Unit::Big), Unit::Big.name());
    assert_eq!(en.unit(Unit::Small), Unit::Small.name());
}

#[test]
fn check2_every_glyph_of_both_files_is_in_the_font() {
    let font = CharMap::parse(FONT_BYTES).expect("the font has a character map");
    let mut chars = BTreeSet::new();
    for lang in Lang::BOTH {
        for text in Words::of(lang).visible_with_digits() {
            chars.extend(text.chars());
        }
    }
    chars.extend(EXTRA_CHARS.chars());
    let missing: Vec<char> = chars.iter().copied().filter(|&c| !font.has(c)).collect();
    assert!(missing.is_empty(), "characters not in the font: {missing:?}");
    let hangul = chars.iter().filter(|&&c| has_hangul(&c.to_string())).count();
    println!("check 2: all {} characters of both word files (placeholders filled with digits) and of {EXTRA_CHARS:?} are in the font ({hangul} Korean letters)", chars.len());
}

#[test]
fn check3_every_key_of_both_files_at_every_size_is_in_the_one_plan() {
    let mut lines = 0;
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        for key in KEYS {
            for &size in sizes(key, lang) {
                for text in sample_texts(&w, key) {
                    let l = Label::left(key, text.clone(), size, 0.0, 100.0, WHITE);
                    let (_, missing) = l.quads(layout());
                    assert!(missing.is_empty(), "{lang:?} {key} at {size} px from step {}: {missing:?} not in the plan", l.step);
                    lines += 1;
                }
            }
        }
    }
    // The plan holds the plan of G9; Korean letters only at 16, 26, 40, and 84 for `sign_took`.
    let plan = word_plan();
    for (step, chars) in view_plan() {
        let here = &plan.iter().find(|(s, _)| *s == step).expect("a step of G9").1;
        assert!(chars.iter().all(|c| here.contains(c)), "step {step} keeps the characters of G9");
    }
    let sign: BTreeSet<char> = Lang::BOTH
        .iter()
        .flat_map(|&l| sample_texts(&Words::of(l), "sign_took"))
        .flat_map(|t| t.chars().collect::<Vec<_>>())
        .collect();
    for (step, chars) in &plan {
        for c in chars.iter().filter(|c| has_hangul(&c.to_string())) {
            assert!(KOREAN_STEPS.contains(step) || (*step == SIGN_STEP && sign.contains(c)), "{c} at step {step}");
        }
    }
    let l = layout();
    println!(
        "check 3: {lines} lines (every key of both files at every size the game uses for it) have every glyph in the one plan: {} steps, {} glyphs on {} sheets {:?}, layout value {:016x}",
        plan.len(),
        l.glyphs().len(),
        l.sheets().len(),
        l.sheets(),
        l.value()
    );
}

/// The values of check 4.
fn fit_values<'a>(unit: &'a str, other: &'a str) -> Vec<(&'static str, Value<'a>)> {
    vec![
        ("secs", Value::Tenths(449)),
        ("dmg", Value::Whole(38)),
        ("hp", Value::Whole(120)),
        ("other_hp", Value::Whole(120)),
        ("swaps", Value::Whole(999)),
        ("wasted", Value::Whole(999)),
        ("count", Value::Whole(999)),
        ("blocked", Value::Whole(99)),
        ("m", Value::Tenths(1609)),
        ("seed", Value::Whole(99999)),
        ("unit", Value::Text(unit)),
        ("other", Value::Text(other)),
    ]
}

/// The centred lines of sections 4 to 6, with their size in each set.
const CENTRED: [(&str, f64, f64); 20] = [
    ("loading", 28.0, 28.0),
    ("band_start", 44.0, 44.0),
    ("start_1", 34.0, 38.0),
    ("start_2", 28.0, 28.0),
    ("start_line", 26.0, 26.0),
    ("pop_both", 34.0, 34.0),
    ("pop_fell", 34.0, 34.0),
    ("pop_back", 34.0, 34.0),
    ("res_title", 30.0, 30.0),
    ("res_distance", 135.0, 135.0),
    ("fall_crossing", 32.0, 32.0),
    ("fall_other", 32.0, 32.0),
    ("fall_nobody", 32.0, 32.0),
    ("fall_none", 32.0, 32.0),
    ("next_crossing", 32.0, 32.0),
    ("next_other", 32.0, 32.0),
    ("next_nobody", 32.0, 32.0),
    ("next_none", 32.0, 32.0),
    ("res_again", 28.0, 28.0),
    ("sign_took", 84.0, 84.0),
];

#[test]
fn check4_every_centred_line_fits_after_shrink_and_the_sign_fits() {
    let l = layout();
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        // The longer unit name of this set, at the size of the sign.
        let width = |u: Unit| width_at(l, word_step("sign_took", 84.0, w.unit(u)), w.unit(u), 84.0);
        let longer = if width(Unit::Small) >= width(Unit::Big) { Unit::Small } else { Unit::Big };
        let values = fit_values(w.unit(longer), w.unit(longer.other()));
        let mut shrunk = Vec::new();
        let mut widest = (0.0, "");
        for (key, en, ko) in CENTRED {
            let size = if lang == Lang::Korean { ko } else { en };
            let text = w.text(key, &values);
            assert!(!text.contains('{'), "{key}: every placeholder filled: {text}");
            // G35 2.2: a text of a fall is drawn on two lines.
            let lines = match key {
                "fall_crossing" | "fall_other" | "fall_nobody" => {
                    let (head, rest) = fall_lines(&text);
                    vec![Label::centred(l, "fall_line", head, size, SCREEN_W / 2.0, 300.0, WHITE), Label::centred(l, "fall_rest", rest, size, SCREEN_W / 2.0, 340.0, WHITE)]
                }
                _ => vec![Label::centred(l, key, text, size, SCREEN_W / 2.0, 300.0, WHITE)],
            };
            for line in lines {
                let lw = line.width(l);
                assert!(lw <= FIT_WIDTH + 1e-6, "{lang:?} {key}: {lw:.1} px");
                if line.size < size {
                    shrunk.push(format!("{key} {size}->{:.1}", line.size));
                }
                if lw > widest.0 {
                    widest = (lw, key);
                }
            }
        }
        // The sign and its box: in a match with both unit names; in the preview place with the
        // unit that takes the blocked big hit of the preview (BIG, see
        // check4_the_blocked_big_hit_of_the_preview_is_taken_by_big in tests/screens.rs).
        let sign_w = |u: Unit| {
            let text = w.text("sign_took", &[("unit", Value::Text(w.unit(u)))]);
            width_at(l, word_step("sign_took", 84.0, &text), &text, 84.0)
        };
        let mut in_match = Vec::new();
        for u in Unit::BOTH {
            let b = sign_box(sign_w(u), false);
            assert!(b.0 >= 0.0 && b.0 + b.2 <= SCREEN_W, "{lang:?} sign of {u:?} in a match: {b:?}");
            in_match.push(format!("{} x {:.1}..{:.1}", w.unit(u), b.0, b.0 + b.2));
        }
        // G26 2.5: in the preview the sign is smaller (63 px) and centred; there is no tag.
        let preview_w = {
            let text = w.text("sign_took", &[("unit", Value::Text(w.unit(Unit::Big)))]);
            width_at(l, word_step("sign_took", 63.0, &text), &text, 63.0)
        };
        let p = sign_box(preview_w, true);
        assert!(p.0 >= 0.0 && p.0 + p.2 <= SCREEN_W, "{lang:?} sign of BIG in the preview: {p:?}");
        assert!((p.0 + p.2 / 2.0 - SCREEN_W / 2.0).abs() < 1e-9, "centred on x 480");
        println!(
            "check 4: {lang:?} (longer unit name {}): all {} centred lines fit in 900 px (widest {} at {:.1} px; shrunk: {}); sign_took box in a match: {}; in the preview with {}: x {:.1}..{:.1} (centred, no tag)",
            w.unit(longer),
            CENTRED.len(),
            widest.1,
            widest.0,
            if shrunk.is_empty() { "none".to_string() } else { shrunk.join(", ") },
            in_match.join(", "),
            w.unit(Unit::Big),
            p.0,
            p.0 + p.2
        );
    }
}

fn fall(unit: Unit, damage: i32, hp_before: i32, other_hp: Option<i32>, crossing: bool) -> Fall {
    Fall { clock: 900, unit, damage, hp_before, other_hp, crossing }
}

#[test]
fn check5_the_four_cases_give_the_right_lines() {
    let en = Words::of(Lang::English);
    let cases = [
        (
            FixLine::Crossing(fall(Unit::Big, 380, 1, Some(800), true)),
            "Fall to fix, at 15.0 s: a 38 hit landed mid-swap and hit both.",
            "Next time: finish the swap before the hit arrives.",
        ),
        (
            FixLine::Other(fall(Unit::Small, 160, 1, Some(1195), false)),
            "Fall to fix, at 15.0 s: SMALL took 16 with 1 HP. BIG had 120 HP behind.",
            "Next time: put BIG in front before that 16.",
        ),
        (
            FixLine::Nobody(fall(Unit::Big, 380, 1, None, false)),
            "Fall to fix, at 15.0 s: BIG took 38 with 1 HP; nobody could take it.",
            "Next time: swap earlier so the hurt one can heal behind.",
        ),
        (FixLine::NoFall, "No fall. Both walked the whole way.", "Next time: same match, fewer swaps."),
    ];
    for (fix, fall_line, next_line) in &cases {
        let (a, b) = fix_texts(fix, &en);
        assert_eq!((a.as_str(), b.as_str()), (*fall_line, *next_line));
        println!("check 5: English {}: {a} / {b}", fix.code());
    }
    // The Korean lines carry the same numbers and names (this file stays ASCII: the Korean
    // words come from the word file only).
    let ko = Words::of(Lang::Korean);
    let (a, b) = fix_texts(&cases[1].0, &ko);
    let (small, big) = (ko.unit(Unit::Small), ko.unit(Unit::Big));
    let want_a = ko
        .raw("fall_other")
        .replace("{secs}", "15.0")
        .replace("{unit}", small)
        .replace("{dmg}", "16")
        .replace("{other_hp}", "120")
        .replace("{hp}", "1")
        .replace("{other}", big);
    assert_eq!(a, want_a);
    assert_eq!(b, ko.raw("next_other").replace("{dmg}", "16").replace("{other}", big));
    assert!(!a.contains('{') && !b.contains('{') && has_hangul(&a));
    println!("check 5: Korean other: {a} / {b}");
    // A fall at clock 900 is 15.0 s; 1 tenth of HP shows as 1.
    assert_eq!(secs_tenths(900), 150);
    assert_eq!(frontline_swap::board::words::up(1), 1);
    assert_eq!(frontline_swap::board::words::up(1200), 120);
    assert_eq!((result_places(Lang::English, 3).fix, result_places(Lang::English, 2).fix, result_places(Lang::English, 3).again), (vec![358.0, 397.0, 436.0], vec![377.0, 416.0], 493.0));
    assert_eq!((result_places(Lang::Korean, 3).fix, result_places(Lang::Korean, 2).fix, result_places(Lang::Korean, 3).again), (vec![358.0, 396.0, 434.0], vec![375.0, 413.0], 493.0));
}

// ---- G27 (docs/spec/G27_frontline_swap_down_time_and_seed.md) 2.7 and check 10 ----

#[test]
fn g27_check10_no_word_of_either_file_says_seed() {
    // The Korean word for seed, as escapes (this file stays ASCII).
    const KOREAN_SEED: &str = "\u{C528}\u{C557}";
    let mut words = 0;
    for lang in [Lang::English, Lang::Korean] {
        let w = Words::of(lang);
        for key in w.keys() {
            // The words only: the names between braces are taken out, the keys are not looked at.
            let raw = w.raw(key);
            let blanks: Vec<(String, Value)> = placeholders(raw).into_iter().map(|n| (n, Value::Text(""))).collect();
            let values: Vec<(&str, Value)> = blanks.iter().map(|(n, v)| (n.as_str(), *v)).collect();
            let text = frontline_swap::board::words::fill(raw, &values);
            assert!(!text.to_lowercase().contains("seed"), "{lang:?} {key}: {text:?}");
            assert!(!text.contains(KOREAN_SEED), "{lang:?} {key}");
            words += 1;
        }
    }
    // The three keys of 2.7, in English, and no placeholder left in them.
    let en = Words::of(Lang::English);
    assert_eq!(en.raw("next_none"), "Next time: same match, fewer swaps.");
    assert_eq!(en.raw("res_again"), "press to go again - same match");
    assert_eq!(en.raw("board_seed"), "same match");
    let ko = Words::of(Lang::Korean);
    for key in ["next_none", "res_again", "board_seed"] {
        assert!(placeholders(en.raw(key)).is_empty() && placeholders(ko.raw(key)).is_empty(), "{key}");
    }
    // Their widths at the sizes of G10a (the centred two within the fit width of check 4).
    for (key, size) in [("next_none", 32.0), ("res_again", 28.0), ("board_seed", 16.0)] {
        for w in [&en, &ko] {
            let t = w.raw(key);
            let width = width_at(layout(), word_step(key, size, t), t, size);
            if key != "board_seed" {
                assert!(width <= FIT_WIDTH, "{:?} {key}: {width}", w.lang);
            }
            println!("G27 2.7 {:?} {key} at {size} px: width {width:.1} px{}", w.lang, if w.lang == Lang::English { format!(" {t:?}") } else { String::new() });
        }
    }
    // The checker sees the word when it is there.
    assert!("same seed {seed}".to_lowercase().contains("seed"));
    println!("G27 check 10: {words} lines of the two word files, none with the word seed in either language");
}
