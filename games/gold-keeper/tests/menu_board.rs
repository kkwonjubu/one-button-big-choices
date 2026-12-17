//! G13 acceptance check 6 (docs/spec/G13_menu_board.md, section 8) for the menu page
//! `web/index.html`, the scoreboard page `web/board.html` and their shared script: the word files,
//! the data blocks, the game names and seeds (Gold Keeper side), the script, the Riot notice.

use std::path::PathBuf;

const PAGES: [(&str, &str, &str); 2] = [("web/index.html", "menu", "menu_title"), ("web/board.html", "board", "board_title")];
const SCRIPT: &str = "web/shared/menu_board.js";

fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

fn read(path: &str) -> String {
    std::fs::read_to_string(repo(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// A `key<TAB>text` file: its rows after the header.
fn word_rows(path: &str) -> Vec<(String, String)> {
    let text = read(path);
    assert!(text.ends_with('\n') && !text.contains('\r'), "{path}: LF lines and a final newline");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("key\ttext"), "{path}: the header");
    lines.map(|l| l.split_once('\t').map(|(k, t)| (k.to_string(), t.to_string())).unwrap_or_else(|| panic!("{path}: {l}"))).collect()
}

fn word(rows: &[(String, String)], key: &str) -> String {
    rows.iter().find(|(k, _)| k == key).map(|(_, t)| t.clone()).unwrap_or_else(|| panic!("no word {key}"))
}

/// The placeholders of a text, as `{name}`, in order.
fn placeholders(text: &str) -> Vec<String> {
    text.split('{').skip(1).map(|p| format!("{{{}}}", &p[..p.find('}').expect("a closing brace")])).collect()
}

/// The table of section 2 of the spec: key, English, used in.
fn spec_table() -> Vec<(String, String, String)> {
    let spec = read("docs/spec/G13_menu_board.md");
    let start = spec.find("## 2. Words (English)").expect("section 2");
    let end = start + spec[start..].find("## 3.").expect("section 3");
    spec[start..end]
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Key |"))
        .map(|l| {
            let cells: Vec<&str> = l.trim_matches('|').split(" | ").map(str::trim).collect();
            assert_eq!(cells.len(), 3, "{l}");
            (cells[0].to_string(), cells[1].to_string(), cells[2].to_string())
        })
        .collect()
}

/// The data block of a page, read from the fixed form the pages write it in.
#[derive(Debug, Default)]
struct PageData {
    page: String,
    seeds: Vec<(String, u64)>,
    words: Vec<(String, String)>,
}

fn unquote(s: &str) -> String {
    let inner = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or_else(|| panic!("a quoted string: {s}"));
    assert!(!inner.contains('"') && !inner.contains('\\'), "a plain string: {s}");
    inner.to_string()
}

const OPEN: &str = "<script type=\"application/json\" id=\"page-data\">";

/// The data block of a page as text, and its range of lines in the page.
fn block(html: &str, page: &str) -> (String, usize, usize) {
    assert_eq!(html.matches(OPEN).count(), 1, "{page}: one data block");
    let lines: Vec<&str> = html.lines().collect();
    let first = lines.iter().position(|l| *l == OPEN).unwrap_or_else(|| panic!("{page}: the data block opens on its own line"));
    let last = first + lines[first..].iter().position(|l| *l == "</script>").expect("the end of the data block");
    (lines[first + 1..last].join("\n"), first, last)
}

fn page_data(path: &str) -> PageData {
    let html = read(path);
    let (text, _, _) = block(&html, path);
    let mut data = PageData::default();
    let mut part = "";
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match line {
            "{" => {}
            "\"seeds\": {" => part = "seeds",
            "\"words\": {" => part = "words",
            "}," | "}" => part = "",
            _ => {
                let line = line.strip_suffix(',').unwrap_or(line);
                let (k, v) = line.split_once(": ").unwrap_or_else(|| panic!("{path}: {line}"));
                let k = unquote(k);
                match (part, k.as_str()) {
                    ("seeds", _) => data.seeds.push((k, v.parse().unwrap_or_else(|_| panic!("{path}: a seed {v}")))),
                    ("words", _) => data.words.push((k, unquote(v))),
                    ("", "page") => data.page = unquote(v),
                    _ => panic!("{path}: an unknown line {line}"),
                }
            }
        }
    }
    data
}

fn is_hangul(c: char) -> bool {
    matches!(c, '\u{1100}'..='\u{11FF}' | '\u{3130}'..='\u{318F}' | '\u{AC00}'..='\u{D7AF}')
}

#[test]
fn check6_word_files_of_the_menu_and_scoreboard_pages() {
    let en = word_rows("page_words/menu_board_words_en.tsv");
    let ko = word_rows("page_words/menu_board_words_ko.tsv");
    let keys = |rows: &[(String, String)]| rows.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>();
    assert_eq!(keys(&en), keys(&ko), "the same keys in the same order");
    assert_eq!(en.len(), 27, "27 keys");
    for ((k, e), (_, o)) in en.iter().zip(&ko) {
        assert_eq!(placeholders(e), placeholders(o), "{k}: the same placeholders");
    }
    assert_eq!(std::fs::read(repo("page_words/menu_board_words_ko.tsv")).unwrap(), std::fs::read(repo("docs/spec/G13_words_ko.tsv")).unwrap(), "the Korean file is byte-same to docs/spec/");
    let table: Vec<(String, String)> = spec_table().into_iter().map(|(k, e, _)| (k, e)).collect();
    assert_eq!(en, table, "the English file is the table of section 2");
    println!("check6 words: {} keys, same order and placeholders; Korean file byte-same to docs/spec/G13_words_ko.tsv; English file = section 2", en.len());
}

#[test]
fn check6_data_blocks_agree_with_the_korean_file() {
    let ko = word_rows("page_words/menu_board_words_ko.tsv");
    let table = spec_table();
    for (path, page, title) in PAGES {
        let html = read(path);
        let data = page_data(path);
        assert_eq!(data.page, page, "{path}: the page");
        // The keys the page uses: the "Used in" column of section 2, in the order of the file.
        let used: Vec<String> = table
            .iter()
            .filter(|(_, _, u)| u.contains("both pages") || if page == "menu" { u.contains("menu") } else { u.contains("scoreboard") || u.contains("staff page") })
            .map(|(k, _, _)| k.clone())
            .collect();
        let keys: Vec<String> = data.words.iter().map(|(k, _)| k.clone()).collect();
        assert_eq!(keys, used, "{path}: the keys of section 2 for this page");
        for (k, t) in &data.words {
            assert_eq!(*t, word(&ko, k), "{path}: {k} has the text of the Korean file");
        }
        // The page form of section 1.
        assert!(html.starts_with("<!DOCTYPE html>\n<html lang=\"ko\">\n"), "{path}: lang of the set");
        assert_eq!(html.matches("<meta charset=\"utf-8\">").count(), 1, "{path}: UTF-8");
        assert_eq!(html.matches("<link rel=\"icon\" href=\"data:,\">").count(), 1, "{path}: an empty icon line");
        assert_eq!(html.matches("<meta name=\"robots\" content=\"noindex\">").count(), 1, "{path}: noindex");
        let title_line = format!("<title>{}</title>", word(&ko, title));
        assert_eq!(html.lines().filter(|l| *l == title_line).count(), 1, "{path}: the tab title is {title}");
        // Hangul only in the title line and the data block.
        let (_, first, last) = block(&html, path);
        for (i, line) in html.lines().enumerate() {
            if line.chars().any(is_hangul) {
                assert!(line == title_line || (first < i && i < last), "{path}: Hangul outside the title line and the data block, line {}", i + 1);
            }
        }
        // Two script elements: the data block and the shared script.
        assert_eq!(html.matches("<script").count(), 2, "{path}: two script elements");
        assert_eq!(html.matches("<script src=\"shared/menu_board.js\"></script>").count(), 1, "{path}: the shared script");
        println!("check6 {path}: {} words = the Korean file; title {title}; lang ko, UTF-8, empty icon, noindex; Hangul only in the title line and the data block", data.words.len());
    }
}

#[test]
fn check6_game_names_and_the_gold_keeper_seed() {
    for (lang, page_file) in [("en", "page_words/menu_board_words_en.tsv"), ("ko", "page_words/menu_board_words_ko.tsv")] {
        let words = word_rows(page_file);
        let gk = word_rows(&format!("games/gold-keeper/src/words_{lang}.tsv"));
        let fs = word_rows(&format!("games/frontline-swap/src/words_{lang}.tsv"));
        assert_eq!(word(&words, "name_gk"), word(&gk, "title"), "{lang}: name_gk is the title word of Gold Keeper");
        assert_eq!(word(&words, "name_fs"), word(&fs, "title"), "{lang}: name_fs is the title word of Frontline Swap");
    }
    for (path, _, _) in PAGES {
        let data = page_data(path);
        assert_eq!(data.seeds.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["gold-keeper", "frontline-swap"], "{path}: the two seeds");
        assert_eq!(data.seeds[0].1, gold_keeper::DEFAULT_SEED, "{path}: the seed of Gold Keeper");
    }
    println!("check6 names and seed: name_gk and name_fs = the title words of the games in both languages; gold-keeper seed {} in both pages", gold_keeper::DEFAULT_SEED);
}

#[test]
fn check6_the_shared_script_is_ascii_and_holds_no_screen_words() {
    let bytes = std::fs::read(repo(SCRIPT)).unwrap();
    assert!(bytes.iter().all(|b| b.is_ascii()), "{SCRIPT}: ASCII only");
    let script = String::from_utf8(bytes).unwrap();
    for file in ["page_words/menu_board_words_en.tsv", "page_words/menu_board_words_ko.tsv"] {
        for (k, t) in word_rows(file) {
            assert!(!script.contains(&t), "{SCRIPT}: holds the word {k} of {file}");
        }
    }
    println!("check6 script: {SCRIPT} is ASCII ({} bytes) and holds no text of either word file", script.len());
}

#[test]
fn check6_riot_notice_on_the_menu_once_and_marked_english() {
    let spec = read("docs/spec/G13_menu_board.md");
    let lines: Vec<&str> = spec.lines().collect();
    let fence = lines.iter().position(|l| *l == "```").expect("the notice block");
    let notice = lines[fence + 1];
    assert!(notice.starts_with("This game bundle isn't endorsed by Riot Games") && lines[fence + 2] == "```", "the one line of the notice");
    let html = read("web/index.html");
    assert_eq!(html.matches(notice).count(), 1, "the notice once, letter for letter");
    let line = html.lines().find(|l| l.contains(notice)).unwrap();
    assert!(line.contains(&format!("lang=\"en\">{notice}<")), "the element of the notice is marked lang=\"en\"");
    println!("check6 notice: on web/index.html once, letter for letter, in an element marked lang=\"en\"");
}
