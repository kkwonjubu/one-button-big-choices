//! Checks 1, 2 and 6 of docs/spec/G10b_frontline_swap_web_board.md (section 7): the stored
//! form, parsing, add, rank and rename with stores that work, have no storage, cannot set, or
//! become fully blocked (as G6 check 1); both games on one store; and the byte checks of the
//! web folder with its page file.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use frontline_swap::board::scores::{format, parse, valid_name, Board, Got, MapStore, Mode, Row, Store, HEADER, KEY, NO_NAME};
use frontline_swap::board::view::web_assets;
use frontline_swap::board::words::{has_hangul, Lang, Words, KOREAN};

/// The stored scores of Gold Keeper, the same source file its game builds, so both games can
/// be put on one store here without a new dependency.
#[allow(dead_code)]
#[path = "../../gold-keeper/src/board.rs"]
mod gold_keeper_board;

fn row(name: &str, mm: u64, seed: u64, ms: u64) -> Row {
    Row { name: name.to_string(), mm, seed, ms }
}

/// How the test store answers a get.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Getting {
    Works,
    /// Returns "no such key" whatever is stored.
    None,
    /// Returns "could not get".
    Fails,
}

/// A store whose getting and setting can each be made to fail.
#[derive(Clone, Debug)]
struct TestStore {
    value: Option<String>,
    getting: Getting,
    setting: bool,
}

impl TestStore {
    fn new(value: Option<&str>) -> Self {
        TestStore { value: value.map(str::to_string), getting: Getting::Works, setting: true }
    }
}

impl Store for TestStore {
    fn get(&mut self, key: &str) -> Got {
        assert_eq!(key, KEY, "one key only");
        match self.getting {
            Getting::Works => self.value.clone().map_or(Got::NoKey, Got::Value),
            Getting::None => Got::NoKey,
            Getting::Fails => Got::Failed,
        }
    }

    fn set(&mut self, key: &str, value: &str) {
        assert_eq!(key, KEY, "one key only");
        if self.setting {
            self.value = Some(value.to_string());
        }
    }
}

#[test]
fn check1_exact_key_header_and_lf_form() {
    assert_eq!(HEADER, "name\tmm\tseed\tms");
    assert_eq!(KEY, "frontline-swap.v1.board");
    assert_eq!(format(&[]), "name\tmm\tseed\tms\n");
    let v = format(&[row("ANNA", 123456, 2026, 1765000000123), row(NO_NAME, 0, 4242, 5)]);
    assert_eq!(v, "name\tmm\tseed\tms\nANNA\t123456\t2026\t1765000000123\n---\t0\t4242\t5\n");
    assert!(!v.contains('\r') && !v.contains("\n\n") && v.ends_with('\n'));
    assert_eq!(v.matches('\n').count(), 3, "one LF per line, the header too");
    println!("check1: key {KEY}, header name/mm/seed/ms; header and rows each end with one LF; no CR, no blank lines");
}

#[test]
fn check1_empty_header_only_and_bad_lines() {
    assert!(parse("").is_empty());
    assert!(parse("name\tmm\tseed\tms\n").is_empty());
    assert!(Board::open(&mut TestStore::new(None)).rows().is_empty(), "no key: empty list");
    assert!(Board::open(&mut TestStore::new(Some(""))).rows().is_empty(), "empty value: empty list");
    let messy = "name\tmm\tseed\tms\n\
                 ANNA\t10\t2026\t1\n\
                 \t5\t2026\t2\n\
                 BEN\tx\t2026\t3\n\
                 CAT\t5\t-1\t4\n\
                 DAN\t5\t2026\n\
                 EVE\t5\t2026\t6\textra\n\
                 FAY\t5.5\t2026\t7\n\
                 GUS\t7\t2026\t8\r\n\
                 \n\
                 HAL\t9\t2026\t9";
    let rows = parse(messy);
    assert_eq!(rows, vec![row("ANNA", 10, 2026, 1), row("HAL", 9, 2026, 9)]);
    // Skipped lines are not written back.
    let mut s = TestStore::new(Some(messy));
    let mut b = Board::open(&mut s);
    b.match_end(&mut s, row(NO_NAME, 3, 2026, 10));
    assert_eq!(s.value.as_deref(), Some("name\tmm\tseed\tms\nANNA\t10\t2026\t1\nHAL\t9\t2026\t9\n---\t3\t2026\t10\n"));
    assert!(valid_name("A") && valid_name("ABCD1234") && !valid_name("") && !valid_name("ABCDE12345") && !valid_name("ab") && !valid_name("A-B"));
    println!("check1: empty and header-only values are empty lists; 8 bad lines skipped and not written back");
}

#[test]
fn check1_add_rank_and_rename() {
    let mut s = TestStore::new(None);
    let mut b = Board::open(&mut s);
    b.match_end(&mut s, row("A", 50_000, 2026, 1));
    b.match_end(&mut s, row("B", 80_000, 2026, 2));
    b.match_end(&mut s, row("OTHER", 999_000, 4242, 3));
    b.match_end(&mut s, row("C", 80_000, 2026, 4));
    let d = row(NO_NAME, 50_000, 2026, 5);
    b.match_end(&mut s, d.clone());
    let names: Vec<&str> = b.rank(2026).iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["B", "C", "A", NO_NAME], "high to low; equal distances keep the earlier row higher; other seeds left out");
    assert_eq!(b.place(&d), Some(4));
    // Rename this row only (another row with the same name and distance stays).
    let e = row(NO_NAME, 50_000, 2026, 6);
    b.match_end(&mut s, e.clone());
    let renamed = b.rename(&mut s, &d, "DORA").unwrap();
    assert_eq!(renamed, row("DORA", 50_000, 2026, 5));
    assert!(b.rows().contains(&e), "the other --- row is unchanged");
    assert_eq!(parse(s.value.as_deref().unwrap()), b.rows());
    assert_eq!(b.mode(), Mode::Storage);
    // A row that is gone is not added back.
    let gone = row("GONE", 1, 2026, 99);
    let before = b.rows().to_vec();
    assert_eq!(b.rename(&mut s, &gone, "X"), None);
    assert_eq!(b.rows(), before);
    println!("check1: add, rank (ties keep the earlier row higher, other seeds left out), rename of this row only");
}

#[test]
fn check1_storage_mode_keeps_rows_removed_by_another_writer_removed() {
    let mut s = MapStore::new();
    s.put(KEY, &format(&[row("A", 1, 2026, 1), row("B", 2, 2026, 2)]));
    let mut b = Board::open(&mut s);
    // Another tab removes B and adds Z.
    s.put(KEY, &format(&[row("A", 1, 2026, 1), row("Z", 3, 2026, 3)]));
    b.match_end(&mut s, row(NO_NAME, 4, 2026, 4));
    let stored = parse(s.value(KEY).unwrap());
    assert_eq!(stored, vec![row("A", 1, 2026, 1), row("Z", 3, 2026, 3), row(NO_NAME, 4, 2026, 4)]);
    // The whole key is taken away; a rename then finds nothing to rename.
    s.remove(KEY);
    assert_eq!(b.rename(&mut s, &row(NO_NAME, 4, 2026, 4), "ANNA"), None);
    assert!(b.rows().is_empty() && s.value(KEY).is_none());
    println!("check1: in storage mode a row removed by another writer is not brought back");
}

/// First match, then a name, then a second match, as the page does it.
fn first_name_second(s: &mut TestStore, b: &mut Board) -> (Row, Row) {
    let first = row(NO_NAME, 40_000, 2026, 100);
    b.match_end(s, first.clone());
    let first = b.rename(s, &first, "ANNA").expect("the row is there");
    let second = row("ANNA", 70_000, 2026, 200);
    b.match_end(s, second.clone());
    (first, second)
}

#[test]
fn check1_case_a_normal_storage() {
    let mut s = TestStore::new(None);
    let mut b = Board::open(&mut s);
    let (first, second) = first_name_second(&mut s, &mut b);
    assert_eq!(b.rank(2026), vec![&second, &first]);
    assert_eq!(b.mode(), Mode::Storage);
    assert_eq!(parse(s.value.as_deref().unwrap()), vec![first.clone(), second.clone()]);
    println!("check1 (a): board and stored value hold both rows with the name; storage mode");
}

#[test]
fn check1_case_b_no_storage() {
    for getting in [Getting::None, Getting::Fails] {
        let mut s = TestStore::new(None);
        s.getting = getting;
        s.setting = false;
        let mut b = Board::open(&mut s);
        let (first, second) = first_name_second(&mut s, &mut b);
        assert_eq!(b.rank(2026), vec![&second, &first], "{getting:?}");
        assert_eq!(b.mode(), Mode::Memory, "{getting:?}");
        assert_eq!(s.value, None, "{getting:?}: the stored value is unchanged");
    }
    println!("check1 (b): no storage (getting gives none or fails, setting does nothing): board holds both named rows, memory mode, stored value unchanged");
}

#[test]
fn check1_case_c_setting_fails_then_works_again() {
    let old = format(&[row("OLD", 10_000, 2026, 1)]);
    let mut s = TestStore::new(Some(&old));
    s.setting = false;
    let mut b = Board::open(&mut s);
    let (first, second) = first_name_second(&mut s, &mut b);
    assert_eq!(b.rank(2026), vec![&second, &first, &row("OLD", 10_000, 2026, 1)]);
    assert_eq!(b.mode(), Mode::Memory);
    assert_eq!(s.value.as_deref(), Some(old.as_str()), "the stored value is unchanged");
    // Setting works again: the next match end writes the memory list and storage mode comes back.
    s.setting = true;
    let third = row("ANNA", 5_000, 2026, 300);
    b.match_end(&mut s, third.clone());
    assert_eq!(b.mode(), Mode::Storage);
    assert_eq!(parse(s.value.as_deref().unwrap()), vec![row("OLD", 10_000, 2026, 1), first, second, third]);
    println!("check1 (c): getting works, setting fails: memory mode, stored value unchanged; when setting works again the next match end writes the memory list and storage mode comes back");
}

#[test]
fn check1_case_d_old_list_then_fully_blocked() {
    let old = format(&[row("OLD", 10_000, 2026, 1), row("TWO", 20_000, 4242, 2)]);
    let mut s = TestStore::new(Some(&old));
    let mut b = Board::open(&mut s);
    assert_eq!(b.mode(), Mode::Storage);
    s.getting = Getting::Fails;
    s.setting = false;
    // The next match and a name.
    let new = row(NO_NAME, 40_000, 2026, 100);
    b.match_end(&mut s, new.clone());
    let new = b.rename(&mut s, &new, "ANNA").expect("the row is there");
    assert_eq!(b.rows(), [row("OLD", 10_000, 2026, 1), row("TWO", 20_000, 4242, 2), new.clone()]);
    assert_eq!(b.rank(2026), vec![&new, &row("OLD", 10_000, 2026, 1)]);
    assert_eq!(b.mode(), Mode::Memory);
    assert_eq!(s.value.as_deref().map(str::as_bytes), Some(old.as_bytes()), "OLD byte for byte");
    // And a second match keeps it so.
    let second = row("ANNA", 70_000, 2026, 200);
    b.match_end(&mut s, second.clone());
    assert_eq!(b.rows(), [row("OLD", 10_000, 2026, 1), row("TWO", 20_000, 4242, 2), new, second]);
    assert_eq!(b.mode(), Mode::Memory);
    assert_eq!(s.value.as_deref().map(str::as_bytes), Some(old.as_bytes()), "OLD byte for byte");
    println!("check1 (d): OLD loaded, then fully blocked: board OLD plus the new rows, memory mode, stored value OLD byte for byte");
}

/// One local storage shared by both games.
#[derive(Clone, Debug, Default)]
struct Shared {
    map: BTreeMap<String, String>,
}

impl Store for Shared {
    fn get(&mut self, key: &str) -> Got {
        self.map.get(key).map_or(Got::NoKey, |v| Got::Value(v.clone()))
    }

    fn set(&mut self, key: &str, value: &str) {
        self.map.insert(key.to_string(), value.to_string());
    }
}

impl gold_keeper_board::Store for Shared {
    fn get(&mut self, key: &str) -> gold_keeper_board::Got {
        self.map.get(key).map_or(gold_keeper_board::Got::NoKey, |v| gold_keeper_board::Got::Value(v.clone()))
    }

    fn set(&mut self, key: &str, value: &str) {
        self.map.insert(key.to_string(), value.to_string());
    }
}

#[test]
fn check2_both_games_on_one_store() {
    let mut s = Shared::default();
    let mut fs = Board::open(&mut s);
    let mut gk = gold_keeper_board::Board::open(&mut s);
    assert_ne!(KEY, gold_keeper_board::KEY);
    let mut fs_rows = Vec::new();
    let mut gk_rows = Vec::new();
    // Three matches of each, taking turns, each renamed after its end (the first ones only
    // after the other game played in between).
    for i in 0..3u64 {
        let f = row(NO_NAME, 30_000 + i * 1000, 2026, 10 + i);
        fs.match_end(&mut s, f.clone());
        let g = gold_keeper_board::Row { name: NO_NAME.to_string(), score: 40 + i, seed: 1207, ms: 20 + i };
        gk.match_end(&mut s, g.clone());
        let f = fs.rename(&mut s, &f, &format!("FS{i}")).expect("its own row");
        let g = gk.rename(&mut s, &g, &format!("GK{i}")).expect("its own row");
        fs_rows.push(f);
        gk_rows.push(g);
    }
    assert_eq!(parse(s.map.get(KEY).unwrap()), fs_rows);
    assert_eq!(gold_keeper_board::parse(s.map.get(gold_keeper_board::KEY).unwrap()), gk_rows);
    assert_eq!(s.map.len(), 2, "two keys and nothing else");
    assert_eq!((fs.mode(), gk.mode()), (Mode::Storage, gold_keeper_board::Mode::Storage));
    // Taking away one key does not change the other, both ways.
    let gk_value = s.map.get(gold_keeper_board::KEY).cloned().unwrap();
    let fs_value = s.map.get(KEY).cloned().unwrap();
    let mut without_fs = s.clone();
    without_fs.map.remove(KEY);
    assert_eq!(without_fs.map.get(gold_keeper_board::KEY), Some(&gk_value));
    assert!(Board::open(&mut without_fs).rows().is_empty());
    assert_eq!(gold_keeper_board::Board::open(&mut without_fs).rows(), gk_rows);
    let mut without_gk = s.clone();
    without_gk.map.remove(gold_keeper_board::KEY);
    assert_eq!(without_gk.map.get(KEY), Some(&fs_value));
    assert_eq!(Board::open(&mut without_gk).rows(), fs_rows);
    println!(
        "check2: 3 matches of each game with renames in between: {KEY} holds {} rows, {} holds {} rows; taking away either key leaves the other byte-same",
        fs_rows.len(),
        gold_keeper_board::KEY,
        gk_rows.len()
    );
}

fn repo(p: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(p)
}

fn sha_of(p: &Path) -> String {
    let out = std::process::Command::new("shasum").args(["-a", "256"]).arg(p).output().unwrap();
    String::from_utf8(out.stdout).unwrap().split_whitespace().next().unwrap().to_string()
}

/// The version of a package in Cargo.lock.
fn locked(name: &str) -> String {
    let lock = std::fs::read_to_string(repo("Cargo.lock")).unwrap();
    let at = lock.find(&format!("name = \"{name}\"\n")).unwrap_or_else(|| panic!("{name} in Cargo.lock"));
    let v = lock[at..].lines().nth(1).unwrap();
    v.trim_start_matches("version = \"").trim_end_matches('"').to_string()
}

/// The folder of a crate in the local registry, at a version.
fn crate_dir(name: &str, version: &str) -> PathBuf {
    let home = std::env::var("CARGO_HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap()).join(".cargo"));
    for e in std::fs::read_dir(home.join("registry/src")).unwrap() {
        let p = e.unwrap().path().join(format!("{name}-{version}"));
        if p.is_dir() {
            return p;
        }
    }
    panic!("{name} {version} not in the registry");
}

fn files_under(dir: &Path, base: &Path, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            files_under(&p, base, out);
        } else {
            out.push(p.strip_prefix(base).unwrap().to_string_lossy().into_owned());
        }
    }
}

#[test]
fn check6_loader_files_are_the_engine_files_and_listed() {
    let table = std::fs::read_to_string(repo("docs/third-party.tsv")).unwrap();
    let mut lines = table.lines();
    assert_eq!(lines.next(), Some("path\tsha256\tsource\tpath_in_crate\tlicense"));
    let rows: Vec<Vec<&str>> = lines.map(|l| l.split('\t').collect()).collect();
    assert_eq!(rows.iter().map(|r| r[0]).collect::<Vec<_>>(), ["web/shared/gl.js", "web/shared/audio.js", "web/licenses-rust-std.html", "web_en/licenses-rust-std.html"], "the two rows of the shared folder and the two rows of the Rust standard library notices");
    assert_eq!(rows.iter().filter(|r| r[0].starts_with("web/shared/")).count(), 2);
    for (file, krate, inner) in [("gl.js", "miniquad", "js/gl.js"), ("audio.js", "quad-snd", "js/audio.js")] {
        let version = locked(krate);
        let ours = repo("web/shared").join(file);
        let theirs = crate_dir(krate, &version).join(inner);
        assert_eq!(std::fs::read(&ours).unwrap(), std::fs::read(&theirs).unwrap(), "{file} is byte-same to {krate} {version} {inner}");
        let row = rows.iter().find(|r| r[0] == format!("web/shared/{file}")).expect("a row");
        assert_eq!(row.len(), 5);
        assert_eq!(row[1], sha_of(&ours));
        assert_eq!(row[2], format!("{krate} {version}"));
        assert_eq!(row[3], inner);
        assert!(row[4].contains("MIT") && row[4].contains("Apache-2.0"));
        println!("check6: {file} = {krate} {version} {inner}, SHA-256 {}", row[1]);
    }
}

#[test]
fn check6_small_scripts_and_assets_are_byte_same() {
    for js in ["sound_wake.js", "local_store.js"] {
        assert!(repo("web/shared").join(js).is_file() && !repo("web/frontline-swap").join(js).exists() && !repo("web/gold-and-gone").join(js).exists(), "{js} is one file, in web/shared/");
        println!("check6: {js} is one file for both pages, web/shared/{js}, SHA-256 {}", sha_of(&repo("web/shared").join(js)));
    }
    let base = repo("web/frontline-swap/assets");
    let mut found = Vec::new();
    files_under(&base, &base, &mut found);
    // The cover picture of G18 is no loaded file: byte-same to its file under materials/captures/.
    found.retain(|f| f != "cover.jpg");
    assert_eq!(std::fs::read(base.join("cover.jpg")).unwrap(), std::fs::read(repo("materials/captures/ko/frontline-swap_cover.jpg")).unwrap(), "assets/cover.jpg = materials/captures/ko/frontline-swap_cover.jpg");
    found.sort();
    let mut wanted: Vec<String> = web_assets().into_iter().map(|(a, _)| a).collect();
    wanted.sort();
    assert_eq!(found, wanted, "assets/ holds exactly the files the game loads and their license texts");
    for (a, m) in web_assets() {
        let ours = std::fs::read(base.join(&a)).unwrap();
        let theirs = std::fs::read(repo("materials").join(&m)).unwrap();
        assert_eq!(ours, theirs, "assets/{a} = materials/{m}");
    }
    println!("check6: {} files under assets/, each byte-same to its file under materials/ (font, 28 pictures, 8 sounds, 3 license texts)", found.len());
}

#[test]
fn check6_web_folder_holds_the_named_files() {
    let base = repo("web/frontline-swap");
    let mut top: Vec<String> = std::fs::read_dir(&base).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    top.sort();
    // The built `.wasm` comes from the web build, which runs after the tests of this crate; its
    // bytes are checked by the build check (check 5).
    top.retain(|f| f != "frontline_swap.wasm");
    assert_eq!(top, ["assets", "index.html"]);
    println!("check6: web/frontline-swap/ holds {top:?} besides the .wasm");
}

#[test]
fn page_file_follows_section_1() {
    let html = std::fs::read_to_string(repo("web/frontline-swap/index.html")).unwrap();
    assert!(html.contains("<html lang=\"ko\">"));
    assert!(html.contains("<meta charset=\"utf-8\">"));
    assert!(html.contains("user-scalable=no") && html.contains("maximum-scale=1"));
    assert!(html.contains("overflow: hidden") && html.contains("user-select: none") && html.contains("touch-action: none"));
    let korean = Words::parse(Lang::Korean, KOREAN).unwrap();
    let title_line = format!("<title>{}</title>", korean.text("title", &[]));
    let hangul: Vec<&str> = html.lines().filter(|l| has_hangul(l)).collect();
    let page_words: Vec<String> = std::fs::read_to_string(repo("docs/spec/G12_words_ko.tsv")).unwrap().lines().skip(1).map(|l| l.split_once('\t').map(|(k, t)| format!("\"{k}\": \"{t}\"")).unwrap()).collect();
    assert_eq!(hangul[0], title_line.as_str(), "the title line is the first Hangul");
    assert!(hangul[1..].iter().all(|l| page_words.iter().any(|w| l.trim_end_matches(',') == w)), "the other Hangul lines are the words of G12_words_ko.tsv in the data block");
    let head = &html[html.find("<head>").expect("head")..html.find("</head>").expect("end of head")];
    assert!(head.lines().any(|l| l.trim() == "<link rel=\"icon\" href=\"data:,\">"), "the icon line in the head");
    // The page is #14161c, the canvas element #000000.
    let body_css = &html[html.find("html, body {").unwrap()..];
    let body_css = &body_css[..body_css.find('}').unwrap()];
    assert!(body_css.contains("background: #14161c;"));
    let canvas_css = &html[html.find("canvas {").unwrap()..];
    let canvas_css = &canvas_css[..canvas_css.find('}').unwrap()];
    assert!(canvas_css.contains("background: #000000;"));
    let order = ["\"wasm\": \"frontline_swap.wasm\"", "src=\"../shared/shell.js\"", "src=\"../shared/gl.js\"", "src=\"../shared/audio.js\"", "src=\"../shared/sound_wake.js\"", "src=\"../shared/local_store.js\""];
    let at: Vec<usize> = order.iter().map(|s| html.find(s).unwrap_or_else(|| panic!("{s}"))).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "script order {at:?}");
    println!("page: lang ko, UTF-8, no zoom, no scroll or selection or touch gestures, page #14161c, canvas #000000, script order kept, title line {title_line}, icon line data:, in the head");
}
