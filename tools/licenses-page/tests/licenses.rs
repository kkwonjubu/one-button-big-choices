//! G16 acceptance checks 1 to 10 (docs/spec/G16_licenses.md, section 8) on the committed pages.
//! Check 11 is a browser check outside the session.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use licenses_page::{
    check_pages, compare, crate_list, escape, gather, has_mail, lf, read_provenance, registry_dir, render, used_license, word_rows, Lang, ART_LINE,
    LANGS, MATERIAL_TEXTS, PAGE, RIOT, STD_IN_TOOLCHAIN, STD_PAGE, WORDS_EN, WORDS_KO,
};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(repo().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn page(lang: Lang) -> String {
    read(&format!("{}/{PAGE}", lang.set()))
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

/// Every `<details>` block of a page: its summary and the text of its `<pre>` block with the
/// escapes undone (the line end right after `<pre>` is not part of the text).
fn details(page: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for block in page.split("<details><summary>").skip(1) {
        let (summary, rest) = block.split_once("</summary>").unwrap();
        let pre = rest.split_once("<pre>\n").unwrap().1;
        let text = pre.split_once("</pre>").unwrap().0;
        out.push((unescape(summary), unescape(text)));
    }
    out
}

/// The cells of the body rows of the table with this id.
fn table_rows(page: &str, id: &str) -> Vec<Vec<String>> {
    let table = page.split_once(&format!("<table id=\"{id}\">")).unwrap_or_else(|| panic!("table {id}")).1;
    let body = table.split_once("<tbody>").unwrap().1.split_once("</tbody>").unwrap().0;
    body.split("<tr>")
        .skip(1)
        .map(|row| row.split("<td>").skip(1).map(|cell| unescape(cell.split_once("</td>").unwrap().0)).collect())
        .collect()
}

/// The page without its `<style>` block and its `<pre>` blocks: the page's own words and markup.
fn own_part(page: &str) -> String {
    let mut out = String::new();
    let (head, rest) = page.split_once("<style>").unwrap();
    out.push_str(head);
    let rest = rest.split_once("</style>").unwrap().1;
    let mut parts = rest.split("<pre>");
    out.push_str(parts.next().unwrap());
    for part in parts {
        out.push_str(part.split_once("</pre>").unwrap().1);
    }
    out
}

fn word(lang: Lang, key: &str) -> String {
    word_rows(lang.words()).unwrap().into_iter().find(|(k, _)| k == key).unwrap().1
}

/// SHA-256 (FIPS 180-4), for the rows of docs/third-party.tsv.
fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
        0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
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
fn check1_check_mode_passes_and_fails_on_one_changed_letter() {
    let lines = check_pages(&repo()).unwrap_or_else(|e| panic!("check mode: {e}"));
    for line in &lines {
        println!("check1: {line}");
    }
    assert_eq!(lines.len(), 4);

    // One letter changed in a temporary duplicate of a committed page.
    let src = gather(&repo()).unwrap();
    let want = render(&src, Lang::En).unwrap();
    let mut changed = page(Lang::En);
    let at = changed.find("<h1>").unwrap() + "<h1>".len();
    let letter = changed[at..].chars().next().unwrap();
    assert!(letter.is_ascii_alphabetic());
    let other = if letter.is_ascii_uppercase() { letter.to_ascii_lowercase() } else { letter.to_ascii_uppercase() };
    changed.replace_range(at..at + 1, &other.to_string());
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("licenses-page-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let copy = dir.join(PAGE);
    std::fs::write(&copy, &changed).unwrap();
    let result = compare(want.as_bytes(), &copy, "duplicate of web_en/licenses.html");
    let _ = std::fs::remove_dir_all(&dir);
    let error = result.expect_err("one changed letter must fail the check");
    println!("check1: one letter changed ({letter:?} to {other:?} at byte {at}) in a temporary duplicate: {error}");
    assert!(error.contains(&format!("first difference at byte {at}")));
}

#[test]
fn check2_every_license_text_equals_its_source() {
    let mut counts = Vec::new();
    for lang in LANGS {
        let blocks = details(&page(lang));
        for (summary, text) in &blocks {
            let (named, file) = summary.rsplit_once(", ").unwrap();
            let source = if MATERIAL_TEXTS.iter().any(|t| t.0 == file) {
                repo().join("materials/licenses").join(file)
            } else {
                let (name, version) = named.split_once(' ').unwrap();
                registry_dir(name, version).unwrap().join(file)
            };
            let want = lf(&String::from_utf8(std::fs::read(&source).unwrap()).unwrap());
            assert!(*text == want, "{}: the text of {summary} differs from its source", lang.set());
        }
        counts.push(blocks.len());
        println!("check2: {}/{PAGE}: {} texts, each equal to its source (crate texts against the registry, the sound and font texts against materials/licenses/)", lang.set(), blocks.len());
    }
    assert_eq!(counts[0], counts[1]);
    assert!(counts[0] > MATERIAL_TEXTS.len());
}

#[test]
fn check3_no_crate_is_missing() {
    let list = crate_list(&repo()).unwrap();
    for lang in LANGS {
        let page = page(lang);
        let rows = table_rows(&page, "crates");
        let want: Vec<Vec<String>> = list.iter().map(|(n, v, l)| vec![n.clone(), v.clone(), l.clone(), used_license(l).unwrap()]).collect();
        assert_eq!(rows, want, "{}: the crate table is cargo's list", lang.set());
        let summaries: Vec<String> = details(&page).into_iter().map(|(s, _)| s).collect();
        let mut nofile = Vec::new();
        for row in &rows {
            let named = format!("{} {}", row[0], row[1]);
            if !summaries.iter().any(|s| s.starts_with(&format!("{named}, "))) {
                nofile.push(named);
            }
        }
        // Every row without a text is named in crates_nofile, and only those.
        let sentence = escape(&word(lang, "crates_nofile").replace("{names}", &nofile.join(", ")));
        assert!(nofile.is_empty() || page.contains(&format!("<p>{sentence}</p>")), "{}: crates_nofile names {nofile:?}", lang.set());
        println!("check3: {}: {} rows, equal to cargo's list; without a license file: {}", lang.set(), rows.len(), nofile.join(", "));
    }
}

/// The `name-version` folder names in the text strings of a file: `/name-1.2.3/`.
fn name_versions(bytes: &[u8]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let parts: Vec<&[u8]> = bytes.split(|b| *b == b'/').collect();
    for part in &parts[1..parts.len().saturating_sub(1)] {
        if part.is_empty() || !part.iter().all(|b| b.is_ascii_alphanumeric() || b"_.+-".contains(b)) {
            continue;
        }
        let text = std::str::from_utf8(part).unwrap();
        for (at, _) in text.match_indices('-') {
            let (name, version) = (&text[..at], &text[at + 1..]);
            let core: Vec<&str> = version.split(['-', '+']).next().unwrap().split('.').collect();
            if !name.is_empty() && name.as_bytes()[0].is_ascii_alphabetic() && core.len() == 3 && core.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())) {
                out.insert(text.to_string());
                break;
            }
        }
    }
    out
}

#[test]
fn check4_every_package_in_the_wasm_files_is_listed() {
    let table: BTreeSet<String> = table_rows(&page(Lang::En), "crates").into_iter().map(|r| format!("{}-{}", r[0], r[1])).collect();
    let std_notice = read(&format!("web/{STD_PAGE}"));
    let mut found = BTreeSet::new();
    for wasm in ["web/gold-and-gone/gold_and_gone.wasm", "web/frontline-swap/frontline_swap.wasm", "web_en/gold-and-gone/gold_and_gone.wasm", "web_en/frontline-swap/frontline_swap.wasm"] {
        found.extend(name_versions(&std::fs::read(repo().join(wasm)).unwrap()));
    }
    assert!(found.contains("macroquad-0.4.16") || found.iter().any(|n| n.starts_with("macroquad-")), "the scan finds the engine");
    let (mut in_table, mut in_std, mut neither) = (Vec::new(), Vec::new(), Vec::new());
    for nv in &found {
        if table.contains(nv) {
            in_table.push(nv.clone());
        } else if std_notice.contains(nv.as_str()) {
            in_std.push(nv.clone());
        } else {
            neither.push(nv.clone());
        }
    }
    println!("check4: {} name-version strings in the four .wasm files; in the crate table: {}; in {STD_PAGE}: {}; in neither: {}", found.len(), in_table.join(", "), in_std.join(", "), neither.len());
    assert!(neither.is_empty(), "in neither: {neither:?}");
}

/// The rustc version in the producers section of a .wasm file: the name `rustc` with its length
/// byte (5) before it, then the length and the bytes of the version.
fn producers_rustc(bytes: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    for (at, window) in bytes.windows(5).enumerate() {
        if window == b"rustc" && at > 0 && bytes[at - 1] == 5 && at + 6 < bytes.len() {
            let len = bytes[at + 5] as usize;
            if (5..64).contains(&len) && at + 6 + len <= bytes.len() {
                let text = &bytes[at + 6..at + 6 + len];
                if text[0].is_ascii_digit() && text.iter().all(|b| (0x20..0x7f).contains(b)) {
                    out.push(String::from_utf8(text.to_vec()).unwrap());
                }
            }
        }
    }
    out
}

#[test]
fn check5_the_rust_standard_library_notices() {
    let src = gather(&repo()).unwrap();
    let notice = std::fs::read(&src.toolchain.notice).unwrap();
    let sha = sha256(&notice);
    let tsv = read("docs/third-party.tsv");
    for set in ["web", "web_en"] {
        let copy = std::fs::read(repo().join(set).join(STD_PAGE)).unwrap();
        assert!(copy == notice, "{set}/{STD_PAGE} is byte-same to the toolchain's {STD_IN_TOOLCHAIN}");
        let row = format!("{set}/{STD_PAGE}\t{sha}\tRust toolchain {}\t{STD_IN_TOOLCHAIN}\tApache-2.0 OR MIT, others named inside", src.toolchain.version);
        assert_eq!(tsv.lines().filter(|l| *l == row).count(), 1, "the row of {set}/{STD_PAGE} in docs/third-party.tsv");
    }
    for wasm in ["web/gold-and-gone/gold_and_gone.wasm", "web/frontline-swap/frontline_swap.wasm", "web_en/gold-and-gone/gold_and_gone.wasm", "web_en/frontline-swap/frontline_swap.wasm"] {
        let versions = producers_rustc(&std::fs::read(repo().join(wasm)).unwrap());
        assert!(!versions.is_empty() && versions.iter().all(|v| *v == src.toolchain.version), "{wasm} was built by rustc {}: {versions:?}", src.toolchain.version);
    }
    for lang in LANGS {
        let std_1 = escape(&word(lang, "std_1").replace("{version}", &src.toolchain.version));
        assert_eq!(page(lang).matches(&std_1).count(), 1, "{}: std_1 with the version", lang.set());
        assert_eq!(page(lang).matches(&format!("<a href=\"{STD_PAGE}\">")).count(), 1);
    }
    println!("check5: both {STD_PAGE} byte-same to the toolchain file ({} bytes, SHA-256 {sha}); rustc {} built all four .wasm files and is the version in std_1", notice.len(), src.toolchain.version);
}

#[test]
fn check6_the_riot_notice_and_the_art_line() {
    for lang in LANGS {
        let page = page(lang);
        assert_eq!(page.matches(&escape(RIOT)).count(), 1, "{}: the Riot Games notice once", lang.set());
        assert_eq!(page.matches(&escape(ART_LINE)).count(), 1, "{}: the art line once", lang.set());
        if lang == Lang::Ko {
            assert!(page.contains(&format!("<p class=\"notice\" lang=\"en\">{}</p>", escape(RIOT))));
            assert!(page.contains(&format!("<p lang=\"en\">{}</p>", escape(ART_LINE))));
        }
    }
    assert_eq!(read("README.md").matches(ART_LINE).count(), 1, "the art line of the README");
    println!("check6: the Riot Games notice and the art line are once on each page, letter for letter; the art line is the one in README.md");
}

#[test]
fn check7_no_hold_and_no_placeholder() {
    for lang in LANGS {
        let page = page(lang);
        let hold = page.match_indices("HOLD").filter(|(at, _)| {
            let before = page[..*at].chars().next_back().is_some_and(|c| c.is_alphanumeric());
            let after = page[at + 4..].chars().next().is_some_and(|c| c.is_alphanumeric());
            !before && !after
        });
        assert_eq!(hold.count(), 0, "{}: the word HOLD", lang.set());
        let own = own_part(&page);
        assert!(!own.contains('{') && !own.contains('}'), "{}: a placeholder is left", lang.set());
        assert!(!own.contains("<script"), "no JavaScript");
    }
    // G36 F4: `air_line` is the line of the block of G36 F4, two sentences; the README has the
    // first sentence once and the second not at all; each page has the whole text of its language
    // once (the Korean text from its word file).
    let g36 = read("docs/spec/G36_frontline_swap_clip_and_outside_words.md");
    let air_en = g36.split_once("### F4 ").unwrap().1.split_once("```\n").unwrap().1.split_once("\n```").unwrap().0;
    assert_eq!(word(Lang::En, "air_line"), air_en);
    let (first, second) = air_en.split_once(". ").expect("two sentences");
    let readme = read("README.md");
    assert_eq!(readme.matches(&format!("{first}.")).count(), 1, "README: the first sentence of air_line once");
    assert_eq!(readme.matches(second).count(), 0, "README: the second sentence of air_line not at all");
    for lang in LANGS {
        let text = word(lang, "air_line");
        assert_eq!(unescape(&page(lang)).matches(text.as_str()).count(), 1, "{}: the air_line text once", lang.set());
    }
    println!("check7: the word HOLD is on neither page (HOLDERS in license texts is another word); no {{ or }} outside the style and the license texts; air_line is the line of G36 F4, its first sentence once in the README and its second not there, its whole text once on each page");
}

#[test]
fn check8_mail_address_comments() {
    for lang in LANGS {
        let page = page(lang);
        let open = page.matches("<!--email_off-->").count();
        let close = page.matches("<!--/email_off-->").count();
        let with_mail = details(&page).iter().filter(|(_, t)| has_mail(t)).count();
        assert_eq!((open, close), (with_mail, with_mail), "{}", lang.set());
        assert_eq!(page.matches("<!--email_off-->\n<pre>").count(), open, "right before the block");
        assert_eq!(page.matches("</pre>\n<!--/email_off-->").count(), close, "right after the block");
        println!("check8: {}: {open} opening comments, {close} closing comments, {with_mail} <pre> blocks with a mail address", lang.set());
    }
}

#[test]
fn check9_every_provenance_row_is_covered_once() {
    let text = read("materials/licenses/provenance.tsv");
    let rows: Vec<Vec<&str>> = text.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    let of_kind = |k: &str| rows.iter().filter(|r| r[1] == k).count();
    for lang in LANGS {
        let page = page(lang);
        let art: Vec<String> = table_rows(&page, "art").into_iter().map(|r| r[0].clone()).collect();
        let sound: Vec<String> = table_rows(&page, "sound").into_iter().map(|r| r[0].clone()).collect();
        let data = of_kind("frame data");
        assert!(page.contains(&escape(&word(lang, "art_data").replace("{count}", &data.to_string()))), "art_data with {data}");
        let font: Vec<&str> = rows.iter().filter(|r| r[1] == "font").map(|r| r[0]).collect();
        assert_eq!(font.len(), 1);
        assert_eq!(page.matches(&format!("<code>{}</code>", font[0])).count(), 1, "the font row in font_noto");
        let captures = of_kind("screen capture");
        let mut seen = BTreeSet::new();
        for path in art.iter().chain(&sound) {
            assert!(seen.insert(path.clone()), "{path} twice");
        }
        for r in &rows {
            let covered = match r[1] {
                "picture" | "frame sheet" => art.contains(&r[0].to_string()),
                "sound" => sound.contains(&r[0].to_string()),
                "frame data" | "font" | "screen capture" => true,
                other => panic!("unknown kind {other}"),
            };
            assert!(covered, "{} ({}) is covered", r[0], r[1]);
        }
        assert_eq!(art.len() + sound.len() + data + font.len() + captures, rows.len());
        println!(
            "check9: {}: {} rows: art table {}, sound table {}, art_data {data}, font 1, screen captures in art_caps {captures}",
            lang.set(),
            rows.len(),
            art.len(),
            sound.len()
        );
    }
    let made_up = format!("{text}materials/x/new.bin\tnew kind\tboth\tby hand\tnone\n");
    let error = read_provenance(&made_up).expect_err("an unknown kind makes the writer fail");
    println!("check9: a made-up row of an unknown kind: {error}");
    let known = format!("{text}materials/x/cover.png\tscreen capture\tboth\tscreen capture\tours\n");
    assert_eq!(read_provenance(&known).unwrap().captures, captures_plus_one(&text));
}

fn captures_plus_one(text: &str) -> usize {
    text.lines().filter(|l| l.split('\t').nth(1) == Some("screen capture")).count() + 1
}

#[test]
fn check10_the_two_word_files() {
    let en = word_rows(WORDS_EN).unwrap();
    let ko = word_rows(WORDS_KO).unwrap();
    let keys = |rows: &[(String, String)]| rows.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>();
    assert_eq!(keys(&en), keys(&ko), "the same keys in the same order");
    assert_eq!(WORDS_KO.as_bytes(), std::fs::read(repo().join("docs/spec/G16_licenses_ko.tsv")).unwrap(), "the Korean file is byte-same to docs/spec/");
    let spec = read("docs/spec/G16_licenses.md");
    let section = spec.split_once("## 3. Words").unwrap().1.split_once("## 4.").unwrap().0;
    let rows_of = |section: &str| -> Vec<(String, String)> {
        section
            .lines()
            .filter(|l| l.starts_with("| ") && !l.starts_with("| Key") && !l.starts_with("|---"))
            .map(|l| {
                let inner = l.trim_start_matches("| ").trim_end_matches(" |");
                let (k, t) = inner.split_once(" | ").unwrap();
                (k.to_string(), t.to_string())
            })
            .collect()
    };
    let mut table = rows_of(section);
    // G30 section 1 and 2.3: the rows `sound_1` and `loader_swap` come from the table of G30 2.3,
    // the others from G16 section 3.
    let g30 = read("docs/spec/G30_sound_never_blocks.md");
    let g30_section = g30.split_once("### 2.3 The licenses pages").unwrap().1.split_once("### 2.4").unwrap().0;
    let g30_rows = rows_of(g30_section);
    assert_eq!(keys(&g30_rows), ["sound_1", "loader_swap"], "the two rows of G30 2.3");
    for (k, t) in g30_rows {
        let at = table.iter().position(|(key, _)| *key == k).expect("a G30 row has its key in G16 section 3");
        table[at].1 = t;
    }
    // G36 F4: the row `air_line` comes from the block of G36 F4 (G16 section 3 holds HOLD there).
    let g36 = read("docs/spec/G36_frontline_swap_clip_and_outside_words.md");
    let air = g36.split_once("### F4 ").unwrap().1.split_once("```\n").unwrap().1.split_once("\n```").unwrap().0;
    let at = table.iter().position(|(key, _)| key == "air_line").expect("air_line in G16 section 3");
    table[at].1 = air.to_string();
    // G47 2.3: the rows `intro` and `sound_wind` come from the table of G47 2.3.
    let g47 = read("docs/spec/G47_english_name.md");
    let g47_section = g47.split_once("### 2.3 The words of the licenses pages").unwrap().1.split_once("### 2.4").unwrap().0;
    let g47_rows = rows_of(g47_section);
    assert_eq!(keys(&g47_rows), ["intro", "sound_wind"], "the two rows of G47 2.3");
    for (k, t) in g47_rows {
        let at = table.iter().position(|(key, _)| *key == k).expect("a G47 row has its key in G16 section 3");
        table[at].1 = t;
    }
    assert_eq!(en, table, "the English file is the table of G16 section 3, with the two rows of G30 2.3, air_line of G36 F4 and the two rows of G47 2.3");
    println!("check10: {} keys in both files, the same order; the Korean file is byte-same to docs/spec/G16_licenses_ko.tsv; the English file is the table of G16 section 3 with the rows sound_1 and loader_swap of G30 2.3, air_line of G36 F4 and intro and sound_wind of G47 2.3", en.len());
}
