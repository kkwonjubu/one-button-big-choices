//! G14 acceptance checks 1 to 3 (docs/spec/G14_english_set.md, section 5): the English web set
//! `web_en/` against the Korean set `web/`: the same relative paths and byte-same shared files and
//! materials, pages that differ only in `lang`, the title line and the word data, and no Korean
//! letter outside the license texts and the byte-same copies of materials; in the English `.wasm`
//! files no run of Hangul letters and no Korean word outside the built-in Korean word file of
//! the glyph plan.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The four pages of this step; the licenses pages of G16 differ in more.
const PAGES: [&str; 4] = ["index.html", "board.html", "gold-and-gone/index.html", "frontline-swap/index.html"];

/// The materials of G18 that differ between the languages (G18 check 5): the clips, posters and
/// covers, each showing the words of its set and byte-same to its file under
/// `materials/captures/<language>/`, as (path in a web set, file name under the material folder).
const DIFFER_BY_LANGUAGE: [(&str, &str); 6] = [
    ("demo/gold-keeper.mp4", "gold-keeper.mp4"),
    ("demo/gold-keeper.jpg", "gold-keeper.jpg"),
    ("demo/frontline-swap.mp4", "frontline-swap.mp4"),
    ("demo/frontline-swap.jpg", "frontline-swap.jpg"),
    ("gold-and-gone/assets/cover.jpg", "gold-keeper_cover.jpg"),
    ("frontline-swap/assets/cover.jpg", "frontline-swap_cover.jpg"),
];

fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

fn read(path: &str) -> String {
    std::fs::read_to_string(repo(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn files_under(dir: &Path, base: &Path, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let p = e.unwrap().path();
        if p.is_dir() {
            files_under(&p, base, out);
        } else {
            out.push(p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/"));
        }
    }
}

/// The files of a set, as paths relative to its folder, sorted; system files left out.
fn set_files(set: &str) -> Vec<String> {
    let base = repo(set);
    let mut out = Vec::new();
    files_under(&base, &base, &mut out);
    out.retain(|f| !f.ends_with(".DS_Store"));
    out.sort();
    out
}

fn bytes(path: &str) -> Vec<u8> {
    std::fs::read(repo(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// SHA-256 of some bytes, as lower-case hex.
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

fn is_hangul(c: char) -> bool {
    matches!(c, '\u{1100}'..='\u{11FF}' | '\u{3130}'..='\u{318F}' | '\u{AC00}'..='\u{D7AF}')
}

/// A `key<TAB>text` file: its rows after the header.
fn word_rows(path: &str) -> Vec<(String, String)> {
    let text = read(path);
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("key\ttext"), "{path}: the header");
    lines.map(|l| l.split_once('\t').map(|(k, t)| (k.to_string(), t.to_string())).unwrap_or_else(|| panic!("{path}: {l}"))).collect()
}

fn word(rows: &[(String, String)], key: &str) -> String {
    rows.iter().find(|(k, _)| k == key).map(|(_, t)| t.clone()).unwrap_or_else(|| panic!("no word {key}"))
}

/// The SHA-256 of every file under `materials/`, to its path.
fn material_hashes() -> BTreeMap<String, String> {
    let base = repo("materials");
    let mut files = Vec::new();
    files_under(&base, &base, &mut files);
    files.into_iter().map(|f| (sha256(&bytes(&format!("materials/{f}"))), f)).collect()
}

#[test]
fn check1_both_sets_have_the_same_paths_and_byte_same_shared_files_and_materials() {
    let ko = set_files("web");
    let en = set_files("web_en");
    assert_eq!(en, ko, "the same relative paths in web/ and web_en/");
    let materials = material_hashes();
    let mut shared = 0;
    let mut loaders = 0;
    let mut assets = 0;
    let mut captures = 0;
    for f in &ko {
        if let Some((_, m)) = DIFFER_BY_LANGUAGE.iter().find(|(p, _)| *p == f.as_str()) {
            let a = bytes(&format!("web/{f}"));
            let b = bytes(&format!("web_en/{f}"));
            assert!(a != b, "web/{f} and web_en/{f} differ by language");
            assert!(a == bytes(&format!("materials/captures/ko/{m}")), "web/{f} is byte-same to materials/captures/ko/{m}");
            assert!(b == bytes(&format!("materials/captures/en/{m}")), "web_en/{f} is byte-same to materials/captures/en/{m}");
            captures += 1;
            continue;
        }
        let is_shared = f.starts_with("shared/");
        let is_asset = f.contains("/assets/");
        if !is_shared && !is_asset {
            continue;
        }
        let a = bytes(&format!("web/{f}"));
        let b = bytes(&format!("web_en/{f}"));
        assert!(a == b, "web_en/{f} is byte-same to web/{f}");
        if is_shared {
            shared += 1;
            if f == "shared/gl.js" || f == "shared/audio.js" {
                loaders += 1;
            }
        } else {
            assets += 1;
            let name = f.rsplit('/').next().unwrap();
            if !name.starts_with("LICENSE") {
                assert!(materials.contains_key(&sha256(&b)), "web_en/{f} is byte-same to a file under materials/");
            }
        }
    }
    assert_eq!(loaders, 2, "the two engine loader files");
    assert_eq!(captures, DIFFER_BY_LANGUAGE.len(), "the clips, posters and covers in both sets");
    println!("check1: {captures} files differ by language, each byte-same to its file under materials/captures/ of its set: {:?}", DIFFER_BY_LANGUAGE.map(|(p, _)| p));
    for wasm in ["gold-and-gone/gold_and_gone.wasm", "frontline-swap/frontline_swap.wasm"] {
        assert!(ko.iter().any(|f| f == wasm), "web/{wasm}");
    }
    println!(
        "check1: {} files in each set, the same relative paths; byte-same: {shared} files of shared/ (the engine loader files gl.js and audio.js among them) and {assets} files under assets/ (materials and license texts)",
        en.len()
    );
}

/// A page without its `lang`, its title line and the lines of its word data; and those parts.
fn page_parts(path: &str) -> (String, String, String, Vec<(String, String)>) {
    let html = read(path);
    let mut rest = String::new();
    let mut lang = String::new();
    let mut title = String::new();
    let mut words = Vec::new();
    let mut in_words = false;
    for line in html.split_inclusive('\n') {
        let bare = line.trim_end_matches('\n');
        if let Some(l) = bare.strip_prefix("<html lang=\"").and_then(|r| r.strip_suffix("\">")) {
            assert!(lang.is_empty(), "{path}: one html line");
            lang = l.to_string();
            rest.push_str("<html lang=\"\">\n");
        } else if let Some(t) = bare.strip_prefix("<title>").and_then(|r| r.strip_suffix("</title>")) {
            assert!(title.is_empty(), "{path}: one title line");
            title = t.to_string();
            rest.push_str("<title></title>\n");
        } else if bare == "\"words\": {" {
            in_words = true;
            rest.push_str(line);
        } else if in_words && bare == "}" {
            in_words = false;
            rest.push_str(line);
        } else if in_words {
            let kv = bare.strip_suffix(',').unwrap_or(bare);
            let (k, v) = kv.split_once("\": \"").unwrap_or_else(|| panic!("{path}: a word line {bare}"));
            let k = k.strip_prefix('"').expect("a quoted key");
            let v = v.strip_suffix('"').expect("a quoted text");
            words.push((k.to_string(), v.to_string()));
            rest.push_str(&format!("\"{k}\": \"\"{}\n", if bare.ends_with(',') { "," } else { "" }));
        } else {
            rest.push_str(line);
        }
    }
    assert!(!lang.is_empty() && !title.is_empty() && !words.is_empty(), "{path}: lang, title and words");
    (rest, lang, title, words)
}

#[test]
fn check2_the_four_pages_differ_only_in_lang_title_and_words() {
    let menu_en = word_rows("page_words/menu_board_words_en.tsv");
    let shell_en = word_rows("page_words/words_en.tsv");
    let gk_en = word_rows("games/gold-keeper/src/words_en.tsv");
    let fs_en = word_rows("games/frontline-swap/src/words_en.tsv");
    for page in PAGES {
        let (rest_ko, lang_ko, _, words_ko) = page_parts(&format!("web/{page}"));
        let (rest_en, lang_en, title_en, words_en) = page_parts(&format!("web_en/{page}"));
        assert_eq!(rest_en, rest_ko, "web_en/{page}: the rest is byte-same to web/{page}");
        assert_eq!((lang_ko.as_str(), lang_en.as_str()), ("ko", "en"), "{page}: lang");
        let (title, words_file) = match page {
            "index.html" => (word(&menu_en, "menu_title"), &menu_en),
            "board.html" => (word(&menu_en, "board_title"), &menu_en),
            "gold-and-gone/index.html" => (word(&gk_en, "title"), &shell_en),
            _ => (word(&fs_en, "title"), &shell_en),
        };
        assert_eq!(title_en, title, "web_en/{page}: the English title word");
        let keys_ko: Vec<&String> = words_ko.iter().map(|(k, _)| k).collect();
        let keys_en: Vec<&String> = words_en.iter().map(|(k, _)| k).collect();
        assert_eq!(keys_en, keys_ko, "{page}: the same keys in the same order");
        for (k, t) in &words_en {
            assert_eq!(*t, word(words_file, k), "web_en/{page}: {k} is the English word");
        }
        println!("check2 {page}: the rest is byte-same; lang ko -> en; title {title_en:?}; {} words, the English ones", words_en.len());
    }
}

#[test]
fn check3_no_korean_letter_in_the_english_set() {
    let materials = material_hashes();
    let mut passed = Vec::new();
    let mut text_files = 0;
    for f in set_files("web_en") {
        let path = format!("web_en/{f}");
        let data = bytes(&path);
        if f.ends_with(".wasm") {
            continue;
        }
        let Ok(text) = String::from_utf8(data.clone()) else { continue };
        text_files += 1;
        if !text.chars().any(is_hangul) {
            continue;
        }
        let name = f.rsplit('/').next().unwrap();
        let hash = sha256(&data);
        if name.starts_with("LICENSE") {
            passed.push(format!("{path} (license text)"));
        } else if let Some(m) = materials.get(&hash) {
            passed.push(format!("{path} (byte-same to materials/{m})"));
        } else {
            panic!("{path}: Korean letters, and it is neither a license text nor a copy of a material");
        }
    }
    for p in &passed {
        println!("check3 let pass: {p}");
    }
    println!("check3: {text_files} text files of web_en/ searched, Korean letters only in the {} files above", passed.len());
    // The English .wasm files (team decision of part 17): each game keeps one glyph plan for both
    // word sets, so its Korean word file is built in whole as input of that plan and is never
    // drawn. Outside every copy of the bytes of that file, a run of two or more Hangul letters is
    // a failure; a single Hangul letter there is a chance match of binary bytes, counted and
    // printed. Every Korean word of two or more Hangul letters is found only inside a copy.
    // Both games are measured before anything is asserted.
    let mut results = Vec::new();
    for (wasm, words) in [
        ("gold-and-gone/gold_and_gone.wasm", "games/gold-keeper/src/words_ko.tsv"),
        ("frontline-swap/frontline_swap.wasm", "games/frontline-swap/src/words_ko.tsv"),
    ] {
        let data = bytes(&format!("web_en/{wasm}"));
        let file = bytes(words);
        let mut inside_copy = vec![false; data.len()];
        let mut copies = 0;
        for at in find_all(&data, &file) {
            inside_copy[at..at + file.len()].iter_mut().for_each(|b| *b = true);
            copies += 1;
        }
        // Hangul letters outside the copies, grouped into runs of letters that follow each other.
        let outside: Vec<(usize, char)> = hangul_letters(&data).into_iter().filter(|(at, _)| !inside_copy[*at]).collect();
        let mut runs: Vec<Vec<(usize, char)>> = Vec::new();
        for (at, c) in outside {
            match runs.last_mut() {
                Some(run) if run.last().unwrap().0 + 3 == at => run.push((at, c)),
                _ => runs.push(vec![(at, c)]),
            }
        }
        let long_runs: Vec<String> = runs.iter().filter(|r| r.len() >= 2).map(|r| format!("at {}: {}", r[0].0, r.iter().map(|(_, c)| c).collect::<String>())).collect();
        let singles = runs.iter().filter(|r| r.len() == 1).count();
        // Korean words of two or more Hangul letters found at a place outside every copy.
        let mut words_outside = Vec::new();
        let mut checked = 0;
        for (k, t) in word_rows(words) {
            if t.chars().filter(|c| is_hangul(*c)).count() < 2 {
                continue;
            }
            checked += 1;
            let len = t.len();
            let out = find_all(&data, t.as_bytes()).into_iter().filter(|&at| !(inside_copy[at] && inside_copy[at + len - 1])).count();
            if out > 0 {
                words_outside.push(format!("{k} ({out})"));
            }
        }
        println!(
            "check3 let pass: web_en/{wasm}: {copies} copy of the bytes of {words}; runs of two or more Hangul letters outside the copy {}; single Hangul letters outside the copy (byte matches) {singles}; of {checked} Korean words, found outside the copy {}",
            long_runs.len(),
            words_outside.len()
        );
        results.push((wasm, copies, long_runs, words_outside));
    }
    for (wasm, copies, long_runs, words_outside) in results {
        assert!(copies >= 1, "web_en/{wasm}: the Korean word file of the glyph plan is in it");
        assert!(long_runs.is_empty(), "web_en/{wasm}: runs of Hangul letters outside the copy: {long_runs:?}");
        assert!(words_outside.is_empty(), "web_en/{wasm}: Korean words outside the copy: {words_outside:?}");
    }
}

/// Every place where `needle` starts in `data`, copies not overlapping.
fn find_all(data: &[u8], needle: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut i = 0;
    while !needle.is_empty() && i + needle.len() <= data.len() {
        if data[i..i + needle.len()] == needle[..] {
            out.push(i);
            i += needle.len();
        } else {
            i += 1;
        }
    }
    out
}

/// The Hangul letters of some bytes read as UTF-8 where they form a valid three-byte sequence:
/// the byte place of each and the letter.
fn hangul_letters(data: &[u8]) -> Vec<(usize, char)> {
    let mut out = Vec::new();
    for at in 0..data.len().saturating_sub(2) {
        let (a, b, c) = (data[at], data[at + 1], data[at + 2]);
        if (0xE0..=0xEF).contains(&a) && (0x80..=0xBF).contains(&b) && (0x80..=0xBF).contains(&c) {
            if let Ok(s) = std::str::from_utf8(&data[at..at + 3]) {
                let ch = s.chars().next().unwrap();
                if is_hangul(ch) {
                    out.push((at, ch));
                }
            }
        }
    }
    out
}
