//! G13 acceptance check 6 (docs/spec/G13_menu_board.md, section 8) for the menu page
//! `web/index.html`, the scoreboard page `web/board.html` and their shared script: the word files,
//! the data blocks, the game names and seeds (Gold Keeper side), the script, the Riot notice.
//! With G28 (docs/spec/G28_set_name_next_player.md): the words of 2.1, the name of the set on both
//! pages, the line under the heading with its button, and the point of the booth guide. With G33
//! (docs/spec/G33_board_day_totals.md): the words of 2.1 and the scoreboard page of 2.2 to 2.6. With
//! G39 (docs/spec/G39_board_pictures_first.md): today's first, the pictures and the colours of the
//! scoreboard page (checks 1 to 3, and the light of the pictures behind the texts).
//! With G43 (docs/spec/G43_menu_riot_line.md): the colour and the font size of the Riot Games line
//! of the menu page (check 1).
//! With G47 (docs/spec/G47_english_name.md): the row `name_gk` of 2.2 (check 1), and the ids of the
//! games in the menu and the scoreboard of both sets (check 4).

use std::path::PathBuf;

use macroquad::prelude::{Image, ImageFormat};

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

/// The rows of a word table of a spec, between two headings: key, English, used in.
fn table_rows(path: &str, from: &str, to: &str) -> Vec<(String, String, String)> {
    let spec = read(path);
    let start = spec.find(from).unwrap_or_else(|| panic!("{path}: {from}"));
    let end = start + spec[start..].find(to).unwrap_or_else(|| panic!("{path}: {to}"));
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

/// The word table of the two pages, in the order of the word files: the row of G47 2.2, the two
/// rows of G41 2.1, the eight rows of G33 2.1 and the five rows of G28 2.1, with their "Used in"
/// column, and the other 22 rows of G13 section 2. The row of G47 takes the place of the row of
/// the same key in G13. The two new keys of G28 stand right after `menu_top`, the two keys of
/// G41 right after `licenses`, the seven new keys of G33 right after `board_best`.
fn spec_table() -> Vec<(String, String, String)> {
    let g13 = table_rows("docs/spec/G13_menu_board.md", "## 2. Words (English)", "## 3.");
    let g28 = table_rows("docs/spec/G28_set_name_next_player.md", "### 2.1 The words", "### 2.2");
    let g33 = table_rows("docs/spec/G33_board_day_totals.md", "### 2.1 The words", "### 2.2");
    let g41 = table_rows("docs/spec/G41_missing_script.md", "### 2.1 The words", "### 2.2");
    let g47 = table_rows("docs/spec/G47_english_name.md", "### 2.2 The words of the menu and the scoreboard", "### 2.3");
    assert_eq!(g28.len(), 5, "the five rows of G28 2.1");
    assert_eq!(g33.len(), 8, "the eight rows of G33 2.1");
    assert_eq!(g41.len(), 2, "the two rows of G41 2.1");
    assert_eq!(g47.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["name_gk"], "the one row of G47 2.2");
    assert!(g13.iter().any(|old| old.0 == g47[0].0), "the key of G47 2.2 is a key of G13 section 2");
    let added = |fix: &[(String, String, String)]| -> Vec<(String, String, String)> { fix.iter().filter(|new| g13.iter().all(|old| old.0 != new.0)).cloned().collect() };
    let mut table = Vec::new();
    for row in &g13 {
        table.push(g47.iter().chain(&g33).chain(&g28).find(|new| new.0 == row.0).unwrap_or(row).clone());
        if row.0 == "menu_top" {
            table.extend(added(&g28));
        }
        if row.0 == "licenses" {
            table.extend(added(&g41));
        }
        if row.0 == "board_best" {
            table.extend(added(&g33));
        }
    }
    assert_eq!(table.len(), 38, "the row of G47, 22 rows of G13, the five of G28, the eight of G33 and the two of G41");
    table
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
    assert_eq!(en.len(), 38, "38 keys");
    for ((k, e), (_, o)) in en.iter().zip(&ko) {
        assert_eq!(placeholders(e), placeholders(o), "{k}: the same placeholders");
    }
    assert_eq!(std::fs::read(repo("page_words/menu_board_words_ko.tsv")).unwrap(), std::fs::read(repo("docs/spec/G13_words_ko.tsv")).unwrap(), "the Korean file is byte-same to docs/spec/");
    let table: Vec<(String, String)> = spec_table().into_iter().map(|(k, e, _)| (k, e)).collect();
    assert_eq!(en, table, "the English file is the tables of G47 2.2, G41 2.1, G33 2.1, G28 2.1 and G13 section 2");
    println!("check6 words: {} keys, same order and placeholders; Korean file byte-same to docs/spec/G13_words_ko.tsv; English file = G47 2.2, G41 2.1, G33 2.1, G28 2.1 and G13 section 2", en.len());
}

#[test]
fn check6_data_blocks_agree_with_the_korean_file() {
    let ko = word_rows("page_words/menu_board_words_ko.tsv");
    let table = spec_table();
    for (path, page, title) in PAGES {
        let html = read(path);
        let data = page_data(path);
        assert_eq!(data.page, page, "{path}: the page");
        // The keys the page uses: the "Used in" column of G41 2.1, G33 2.1, G28 2.1 and G13
        // section 2, in the order of the file.
        let used: Vec<String> = table
            .iter()
            .filter(|(_, _, u)| u.contains("both pages") || if page == "menu" { u.contains("menu") } else { u.contains("scoreboard") || u.contains("staff page") })
            .map(|(k, _, _)| k.clone())
            .collect();
        let keys: Vec<String> = data.words.iter().map(|(k, _)| k.clone()).collect();
        assert_eq!(keys, used, "{path}: the keys of G41 2.1, G33 2.1, G28 2.1 and G13 section 2 for this page");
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
        // Three script elements: the data block, the script text of G41 F1 and the shared script.
        // The one script element without attributes is that script text, and no other.
        assert_eq!(html.matches("<script").count(), 3, "{path}: three script elements");
        assert_eq!(html.matches("<script>\n").count(), 1, "{path}: one script text");
        assert!(html.contains("\n<script>\n(function () {\n  \"use strict\";\n  // G41 F1: this page looks after its main script") && html.contains(&format!("\n  var KEY = \"booth.v1.reopens.{page}\";\n")), "{path}: the script text is that of G41 F1");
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

// ---- G28 (docs/spec/G28_set_name_next_player.md): the name of the set and the NEXT PLAYER line.

const SETS: [&str; 2] = ["web", "web_en"];

/// The menu line under the heading, as both menu pages write it: the menu_top words, and the
/// button, hidden until a name is stored, out of the tab order.
const MENU_LINE: &str = "<div class=\"line\"><span class=\"text\" data-w=\"menu_top\"></span><button type=\"button\" class=\"next\" data-w=\"menu_next\" tabindex=\"-1\" hidden></button></div>";

#[test]
fn g28_the_pages_carry_the_set_name_and_the_line_under_the_heading() {
    for set in SETS {
        let path = format!("{set}/index.html");
        let html = read(&path);
        let lines: Vec<&str> = html.lines().collect();
        let at = |l: &str| lines.iter().position(|x| *x == l).unwrap_or_else(|| panic!("{path}: no line {l}"));
        // The heading is the name of the set; the line follows it, outside the cards, before them.
        let heading = at("<h1 data-w=\"menu_title\"></h1>");
        assert_eq!(at(MENU_LINE), heading + 1, "{path}: the line right under the heading");
        assert_eq!(at("<div class=\"cards\">"), heading + 2, "{path}: then the cards");
        assert_eq!(html.matches("data-w=\"menu_top\"").count(), 1, "{path}: menu_top only in the line");
        assert_eq!(html.matches("<h1").count(), 1, "{path}: one heading");
        assert_eq!(html.matches("<button").count(), 1, "{path}: one button");
        let path = format!("{set}/board.html");
        let html = read(&path);
        let lines: Vec<&str> = html.lines().collect();
        let board = lines.iter().position(|l| *l == "<div id=\"board\">").unwrap_or_else(|| panic!("{path}: the board"));
        assert_eq!(&lines[board + 1..board + 4], ["<p class=\"set\" data-w=\"board_title\"></p>", "<div class=\"halves\">", "<section class=\"half\" data-game=\"gold-keeper\">"], "{path}: one line with board_title above the two halves");
        assert_eq!(html.matches("data-w=\"board_title\"").count(), 1, "{path}: board_title once");
        println!("G28 {set}: the menu heading is menu_title, the line under it holds menu_top and the hidden menu_next button, before the cards; the scoreboard has board_title in one line above the halves");
    }
}

#[test]
fn g28_the_script_cleans_the_name_and_clears_it_as_the_staff_page_does() {
    let script = read(SCRIPT);
    let at = |s: &str| script.find(s).unwrap_or_else(|| panic!("{SCRIPT}: no {s}"));
    // G11 section 1, in this order: other characters go, small letters become capitals, the first 8 stay.
    let clean = at("var name = got.value.replace(/[^A-Za-z0-9]/g, \"\").toUpperCase().slice(0, 8);");
    assert!(at("function storedName()") < clean, "the cleaning is in storedName");
    // One function for the staff page and the menu page; the staff page keeps its messages.
    assert_eq!(script.matches("function clearPlayer()").count(), 1, "one function that clears the player");
    assert_eq!(script.matches("clearPlayer()").count(), 3, "the function and its two calls");
    assert!(script.contains("say(clearPlayer() ? word(\"next_done\") : word(\"store_fail\"));"), "the staff page keeps its messages");
    // The reset value always differs from the one before.
    assert!(script.contains("if (old.ok && old.value === String(stamp)) {\n      stamp += 1;"), "a new reset value");
    // N without Ctrl, Alt or Cmd and not held; key clicks on the button do nothing; the focus does not stay.
    assert!(script.contains("e.code === \"KeyN\"") && script.contains("if (!e.repeat) {\n          nextPlayer();"), "the key N, not held");
    assert!(script.contains("if (e.detail === 0) {\n        return;\n      }\n      nextPlayer();"), "a click made by a key does nothing");
    assert!(script.contains("nextButton.blur();"), "the button gives the focus back");
    // The line is drawn from the storage when the page opens, comes back, the storage changes, after the idle time.
    assert_eq!(script.matches("showLine();").count(), 5, "showLine: after a press, after the idle time, on a storage change, on pageshow, at the start");
    println!("G28 script: storedName cleans as G11 section 1; one clearPlayer for both pages; key N not held; key clicks on the button do nothing; the line is drawn from the storage 5 places");
}

/// A CSS rule of a page: the lines between `selector {` and `}`.
fn css_rule<'a>(html: &'a str, selector: &str) -> &'a str {
    let open = format!("\n{selector} {{\n");
    let start = html.find(&open).unwrap_or_else(|| panic!("no rule {selector}")) + open.len();
    &html[start..start + html[start..].find("\n}").unwrap()]
}

fn css_value<'a>(rule: &'a str, property: &str) -> &'a str {
    let prefix = format!("  {property}: ");
    rule.lines().find_map(|l| l.strip_prefix(prefix.as_str())).and_then(|v| v.strip_suffix(';')).unwrap_or_else(|| panic!("no {property} in {rule}"))
}

/// A length of the styles in px for a window: a number with px, vh or vw, min(...) or clamp(...).
fn length(expr: &str, w: f64, h: f64) -> f64 {
    let expr = expr.trim();
    let args = |inner: &str| -> Vec<f64> {
        let (mut depth, mut from, mut out) = (0, 0, Vec::new());
        for (i, c) in inner.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(length(&inner[from..i], w, h));
                    from = i + 1;
                }
                _ => {}
            }
        }
        out.push(length(&inner[from..], w, h));
        out
    };
    if let Some(inner) = expr.strip_prefix("clamp(").and_then(|e| e.strip_suffix(')')) {
        let a = args(inner);
        a[0].max(a[1].min(a[2]))
    } else if let Some(inner) = expr.strip_prefix("min(").and_then(|e| e.strip_suffix(')')) {
        args(inner).into_iter().fold(f64::INFINITY, f64::min)
    } else if let Some(n) = expr.strip_suffix("px") {
        n.parse().unwrap()
    } else if let Some(n) = expr.strip_suffix("vh") {
        n.parse::<f64>().unwrap() * h / 100.0
    } else if let Some(n) = expr.strip_suffix("vw") {
        n.parse::<f64>().unwrap() * w / 100.0
    } else {
        panic!("a length: {expr}")
    }
}

#[test]
fn g28_the_line_and_the_button_keep_their_limits_at_the_four_sizes() {
    for set in SETS {
        let path = format!("{set}/index.html");
        let html = read(&path);
        let line = css_rule(&html, ".line");
        let button = css_rule(&html, ".line .next");
        assert_eq!(css_value(button, "height"), "100%", "{path}: the button is as high as the line");
        assert_eq!(css_value(button, "min-width"), "120px", "{path}: at least 120 px wide");
        let (top, sides, bottom) = {
            let m: Vec<&str> = css_value(line, "margin").splitn(3, ' ').collect();
            (m[0], m[1], m[2])
        };
        assert_eq!((top, sides), ("6px", "100px"), "{path}: 6 px under the heading, the free sides of the heading");
        for (w, h) in [(1280.0, 720.0), (1920.0, 1080.0), (844.0, 390.0), (667.0, 375.0)] {
            let high = length(css_value(line, "height"), w, h);
            let below = length(bottom, w, h);
            let heading = length(css_value(css_rule(&html, "h1"), "font-size"), w, h);
            let name = length(css_value(css_rule(&html, ".name"), "font-size"), w, h);
            // G28 2.3: at least 44 px at 1280 x 720 and 36 px at 844 x 390; 36 px is held at the
            // other two sizes too.
            let least = if (w, h) == (1280.0, 720.0) { 44.0 } else { 36.0 };
            assert!(high >= least, "{path} {w}x{h}: the button is {high} px high, at least {least}");
            assert!(below >= 6.0, "{path} {w}x{h}: {below} px from the button to the cards");
            assert!(name > heading, "{path} {w}x{h}: the names of the games ({name} px) larger than the heading ({heading} px)");
            println!("G28 {path} {w}x{h}: line and button {high:.2} px high, 6 px under the heading, {below:.2} px above the cards; heading {heading:.2} px, game names {name:.2} px");
        }
    }
}

#[test]
fn g28_the_booth_guide_has_the_new_point_after_the_games_button() {
    let spec = read("docs/spec/G28_set_name_next_player.md");
    let part = &spec[spec.find("### 2.4").expect("2.4")..];
    let open = part.find("```\n").unwrap() + 4;
    let point = &part[open..open + part[open..].find("```").unwrap()];
    assert_eq!(point.lines().count(), 2, "the two lines of the point");
    let guide = read("BOOTH.md");
    let games = "- The GAMES button (or Esc) goes back to the menu. After a match, 20 s without input also goes\n  back to the menu and forgets the player's name.\n";
    assert_eq!(guide.matches(point).count(), 1, "BOOTH.md: the point once, letter for letter");
    assert!(guide.contains(&format!("{games}{point}")), "BOOTH.md: right after the point on the GAMES button");
    println!("G28 BOOTH.md: the two lines of 2.4 once, letter for letter, right after the point on the GAMES button");
}

// ---- G33 (docs/spec/G33_board_day_totals.md): what all matches of today add up to, the line on
// what to look for, and the sizes in flat windows, on the scoreboard page.

#[test]
fn g33_each_half_holds_its_parts_in_the_order_of_2_6() {
    for set in SETS {
        let path = format!("{set}/board.html");
        let html = read(&path);
        for (game, name, total, ask) in [("gold-keeper", "name_gk", "total_gk", "watch_gk"), ("frontline-swap", "name_fs", "total_fs", "watch_fs")] {
            let open = format!("<section class=\"half\" data-game=\"{game}\">\n");
            let start = html.find(&open).unwrap_or_else(|| panic!("{path}: the half of {game}")) + open.len();
            let body = &html[start..start + html[start..].find("</section>").unwrap()];
            let expected = [
                format!("<h1 data-w=\"{name}\"></h1>"),
                "<div class=\"today\"><span class=\"label\" data-w=\"today\"></span><div class=\"first\"></div></div>".to_string(),
                format!("<div class=\"sum\"><span class=\"label\" data-w=\"{total}\"></span><div class=\"num\"><span class=\"total\"></span><span class=\"add\"><span class=\"plus\"></span><span class=\"by\"></span></span></div><div class=\"note\"></div></div>"),
                "<hr>".to_string(),
                "<h2 data-w=\"board_best\"></h2>".to_string(),
                "<div class=\"best\"></div>".to_string(),
                format!("<div class=\"watch\"><p class=\"head\" data-w=\"watch_head\"></p><p class=\"ask\" data-w=\"{ask}\"></p></div>"),
            ];
            assert_eq!(body.lines().collect::<Vec<_>>(), expected, "{path}: the parts of the half of {game} in the order of G33 2.6");
        }
        println!("G33 {set}/board.html: each half holds the name, today with today's first, the block of the total, the line, board_best with its rows and the two lines of 2.5, in this order");
    }
}

/// The scoreboard part of the shared script that works out 2.2 to 2.4.
fn day_totals_part(script: &str) -> &str {
    let from = script.find("// ---- What all matches of today add up to").expect("the part of G33");
    let to = from + script[from..].find("// One look at both boards").expect("the end of the part of G33");
    &script[from..to]
}

#[test]
fn g33_the_script_adds_up_from_the_rows_and_stores_nothing_new() {
    let script = read(SCRIPT);
    let part = day_totals_part(&script);
    // One place works the totals and the new match out, at every look, from the rows of that look.
    assert_eq!(script.matches("function follow(").count(), 1, "one place for 2.2 to 2.4");
    assert!(script.contains("follow(k, read, new Date(t));\n        showSum(k);"), "every look follows both games and shows both blocks");
    // A match is value, seed and ms; the name does not count.
    assert!(part.contains("return row.value + \"\\t\" + row.seed + \"\\t\" + row.ms;"), "the key of a match leaves the name out");
    // The rows of the default seed whose time is today, as the board ranks them.
    assert!(part.contains("return row.seed === seed && sameDay(row.ms, now);"), "today's rows of the default seed");
    // A failed look keeps what was seen before it.
    assert!(part.contains("if (!read.ok) {\n        todays[k] = [];\n        return;\n      }"), "a failed look changes nothing that was seen");
    // The 8 s end by their own timer.
    assert!(part.contains("}, NEW_MS);") && script.contains("var NEW_MS = 8000;"), "the 8 s of the new match, by its own timer");
    // The distance game adds the tenths that the page shows; the sum stops at the exact whole numbers.
    assert!(part.contains("return game.metres ? tenthsOf(row.value) : Number(row.value);"), "the tenths that the page shows");
    assert!(script.contains("var tenths = tenthsOf(value);"), "the rows take their tenths from the same place");
    assert!(script.contains("var SAFE_MAX = \"9007199254740991\";"), "the limit of 2.2");
    assert!(script.contains("return digits.replace(/\\B(?=([0-9]{3})+$)/g, \",\");"), "a comma between groups of three digits, not the computer's own form");
    // Nothing new is stored, in no kind of browser storage, and the texts go in as text. The
    // storage helpers of the script are `set(` and `remove(`; `classList.remove(` is not one.
    for helper in ["set(", "remove("] {
        for (at, _) in part.match_indices(helper) {
            let before = part[..at].chars().last().unwrap_or(' ');
            assert!(before == '.' || before.is_ascii_alphanumeric(), "the part of G33 calls the storage helper {helper}");
        }
    }
    for stored in ["localStorage", "sessionStorage", "indexedDB", "cookie", "caches"] {
        assert!(!part.contains(stored), "the part of G33 uses {stored}");
    }
    for markup in ["innerHTML", "outerHTML", "insertAdjacentHTML", "document.write"] {
        assert!(!script.contains(markup), "the script reads text as markup: {markup}");
    }
    println!("G33 script: one place (follow) at every look; a match is value, seed and ms; today's rows of the default seed; a failed look keeps what was seen; 8 s by a timer; tenths as shown; limit 9007199254740991; commas by hand; nothing stored; no markup from text");
}

/// A length of the styles of the scoreboard in px for a window with the unit `u`: px, vw, vh, a
/// plain number, var(--u), min(...), and calc(a * b) or calc(a / b).
fn css_len(expr: &str, w: f64, h: f64, u: f64) -> f64 {
    let expr = expr.trim();
    let args = |inner: &str| -> Vec<String> {
        let (mut depth, mut from, mut out) = (0, 0, Vec::new());
        for (i, c) in inner.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(inner[from..i].to_string());
                    from = i + 1;
                }
                _ => {}
            }
        }
        out.push(inner[from..].to_string());
        out
    };
    if expr == "var(--u)" {
        u
    } else if let Some(inner) = expr.strip_prefix("min(").and_then(|e| e.strip_suffix(')')) {
        args(inner).iter().map(|a| css_len(a, w, h, u)).fold(f64::INFINITY, f64::min)
    } else if let Some(inner) = expr.strip_prefix("calc(").and_then(|e| e.strip_suffix(')')) {
        if let Some((a, b)) = inner.split_once(" * ") {
            css_len(a, w, h, u) * css_len(b, w, h, u)
        } else if let Some((a, b)) = inner.split_once(" / ") {
            css_len(a, w, h, u) / css_len(b, w, h, u)
        } else {
            panic!("a calc: {expr}")
        }
    } else if let Some(n) = expr.strip_suffix("px") {
        n.parse().unwrap()
    } else if let Some(n) = expr.strip_suffix("vw") {
        n.parse::<f64>().unwrap() * w / 100.0
    } else if let Some(n) = expr.strip_suffix("vh") {
        n.parse::<f64>().unwrap() * h / 100.0
    } else {
        expr.parse().unwrap_or_else(|_| panic!("a length: {expr}"))
    }
}

/// The parts of a shorthand such as `margin`, split at the spaces outside brackets.
fn css_parts(value: &str) -> Vec<&str> {
    let (mut depth, mut from, mut out) = (0, 0, Vec::new());
    for (i, c) in value.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ' ' if depth == 0 => {
                out.push(&value[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    out.push(&value[from..]);
    out
}

/// What the styles of a scoreboard page give in one window: the unit, the parts that are gone, the
/// heights from top to bottom and the font sizes of the texts that show.
struct BoardLayout {
    u: f64,
    gone: Vec<&'static str>,
    parts: Vec<(&'static str, f64)>,
    fonts: Vec<(&'static str, f64)>,
    free: f64,
}

/// The texts of a half: their rule, the part they belong to, and whether they came with G33.
const BOARD_TEXTS: [(&str, &str, bool); 12] = [
    (".set", "", false),
    (".half h1", "", false),
    (".today .label", "", false),
    (".first .top", "", false),
    (".first .none", "", false),
    (".sum .label", ".sum", true),
    (".sum .num", ".sum", true),
    (".sum .add", ".sum", true),
    (".sum .note", ".sum", true),
    (".half h2", "", false),
    (".best .row", "", false),
    (".watch .head", ".watch", true),
];

/// What `board_layout` would not see in the media blocks of a page, each named with its block and
/// the line where the block begins. `board_layout` reads only the blocks that set the unit and
/// begin with min-width; every other media block, whatever its condition, may hold only what G39
/// put there: the rule of `.half::before` with its top and height, and the rule of the Frontline
/// Swap half with its background-position and background-size (255m2.go (1)). A block that sets
/// the unit and does not begin with min-width is not read either, so it is a fault too.
fn unread_media_faults(html: &str) -> Vec<String> {
    let allowed: [(&str, [&str; 2]); 2] = [(".half::before", ["top", "height"]), (".half[data-game=\"frontline-swap\"]", ["background-position", "background-size"])];
    let mut faults = Vec::new();
    let mut rest = html;
    while let Some(at) = rest.find("\n@media ") {
        let media = &rest[at + 1..];
        let head = &media[..media.find(" {\n").unwrap()];
        let block = &media[..media.find("\n}\n").unwrap()];
        let name = format!("the block `{head}` of line {}", html[..html.len() - media.len()].matches('\n').count() + 1);
        if block.contains("\n  :root {\n") {
            if !head.starts_with("@media (min-width: ") {
                faults.push(format!("{name}: it sets the unit and does not begin with min-width"));
            }
        } else {
            // The rule that is open, and the properties that it may hold (None: a rule that may not stand here).
            let mut open: Option<(&str, Option<[&str; 2]>)> = None;
            for line in block.lines().skip(1) {
                if let Some(selector) = line.strip_prefix("  ").and_then(|l| l.strip_suffix(" {")).filter(|s| !s.starts_with(' ')) {
                    let may = allowed.iter().find(|(s, _)| *s == selector).map(|(_, p)| *p);
                    if may.is_none() {
                        faults.push(format!("{name}: the rule {selector}"));
                    }
                    open = Some((selector, may));
                } else if line == "  }" && open.is_some() {
                    open = None;
                } else {
                    match (open, line.strip_prefix("    ").and_then(|l| l.split_once(": "))) {
                        (Some((_, None)), Some(_)) => {}
                        (Some((selector, Some(may))), Some((property, _))) if !may.contains(&property) => faults.push(format!("{name}: {property} in {selector}")),
                        (Some((_, Some(_))), Some(_)) => {}
                        _ => faults.push(format!("{name}: the line {line:?}")),
                    }
                }
            }
        }
        rest = &media[head.len()..];
    }
    faults
}

fn board_layout(html: &str, w: f64, h: f64) -> BoardLayout {
    // The unit, and the parts that go, by the media rules that hold for this window: those that
    // set the unit (the others, after the darker ground of the rows of G39, only move that ground
    // or the background of Frontline Swap, and `unread_media_faults` holds them to that).
    let unread = unread_media_faults(html);
    assert!(unread.is_empty(), "media blocks that board_layout does not read hold more than G39 put there: {}", unread.join("; "));
    let root = css_rule(html, ":root");
    let mut u = css_len(css_value(root, "--u"), w, h, 0.0);
    let mut gone = Vec::new();
    let mut rest = html;
    while let Some(at) = rest.find("@media (min-width: ") {
        let media = &rest[at..];
        let head = &media[..media.find(" {\n").unwrap()];
        let min_w: f64 = head["@media (min-width: ".len()..head.find("px)").unwrap()].parse().unwrap();
        let max_h: f64 = head[head.find("(max-height: ").unwrap() + "(max-height: ".len()..head.rfind("px)").unwrap()].parse().unwrap();
        let body = &media[..media.find("\n}\n").unwrap()];
        if w >= min_w && h <= max_h && body.contains("\n  :root {\n") {
            let value = body.lines().find_map(|l| l.trim().strip_prefix("--u: ")).unwrap().trim_end_matches(';');
            u = css_len(value, w, h, 0.0);
            let hidden = body.lines().map(str::trim).collect::<Vec<_>>();
            let at = hidden.iter().position(|l| *l == "display: none;").unwrap();
            gone.push(if hidden[at - 1] == ".watch {" { ".watch" } else { ".sum" });
        }
        rest = &media[head.len()..];
    }
    let len = |rule: &str, property: &str| -> f64 { css_len(css_value(css_rule(html, rule), property), w, h, u) };
    let part = |rule: &str, property: &str, i: usize| -> f64 {
        let value = css_value(css_rule(html, rule), property);
        let parts = css_parts(value);
        let pick = match (parts.len(), i) {
            (1, _) => 0,
            (2, 0 | 2) => 0,
            (3, 3) => 1,
            (n, i) => i.min(n - 1),
        };
        css_len(parts[pick], w, h, u)
    };
    let line = |rule: &str| -> f64 { len(rule, "font-size") * css_value(css_rule(html, rule), "line-height").parse::<f64>().unwrap() };
    let mut parts: Vec<(&'static str, f64)> = vec![
        ("board_title with its space above", part(".set", "padding", 0) + line(".set")),
        ("space at the top and bottom of a half", 2.0 * part(".half", "padding", 0)),
        ("name of the game with the space under it", line(".half h1") + part(".half h1", "margin", 2)),
        ("today", line(".today .label")),
        ("today's first with its space", part(".first", "margin", 0) + len(".first", "min-height")),
    ];
    if !gone.contains(&".sum") {
        parts.push(("block of the total", part(".sum", "margin", 0) + len(".sum .label", "height") + len(".sum .num", "height") + len(".sum .note", "height")));
    }
    parts.push(("the line with its spaces", 2.0 * part(".half hr", "margin", 0) + 2.0));
    parts.push(("board_best with its space", line(".half h2") + part(".half h2", "margin", 2)));
    parts.push(("three rows", 3.0 * (2.0 * part(".best .row", "padding", 0) + line(".best .row"))));
    if !gone.contains(&".watch") {
        parts.push(("the two lines of 2.5", part(".watch", "margin", 0) + line(".watch .head") + line(".watch .ask")));
    }
    let free = h - parts.iter().map(|(_, v)| v).sum::<f64>();
    let mut fonts: Vec<(&'static str, f64)> = BOARD_TEXTS.iter().filter(|(_, p, _)| p.is_empty() || !gone.contains(p)).map(|(r, _, _)| (*r, len(r, "font-size"))).collect();
    if !gone.contains(&".watch") {
        fonts.push((".watch .ask", len(".watch .ask", "font-size")));
    }
    BoardLayout { u, gone, parts, fonts, free }
}

#[test]
fn g33_the_styles_keep_the_limits_of_2_6_in_the_windows_of_check_5() {
    // The font sizes of the texts of the page at the commit before G33, in units of the window
    // width; today's first has the 6.4 units of G39 F1 in place of its 3.2.
    let old = [(".set", 2.2), (".half h1", 3.6), (".today .label", 1.7), (".first .top", 6.4), (".first .none", 2.0), (".half h2", 1.7), (".best .row", 2.4)];
    for set in SETS {
        let path = format!("{set}/board.html");
        let html = read(&path);
        let font = |rule: &str| css_value(css_rule(&html, rule), "font-size").to_string();
        // Today's first stays the largest number; the digits of the total are at most 0.8 times
        // as high and not gold; the question is not larger than the number of the total.
        let factor = |rule: &str| -> f64 { css_len(&font(rule), 0.0, 0.0, 1.0) };
        assert!(factor(".sum .num") <= 0.8 * factor(".first .top"), "{path}: the digits of the total");
        assert!(factor(".best .row") <= factor(".first .top") && factor(".sum .num") < factor(".first .top"), "{path}: today's first is the largest number");
        assert!(factor(".watch .ask") <= factor(".sum .num"), "{path}: the question is not larger than the total");
        assert!(!css_rule(&html, ".sum .num").contains("#ffc83c") && !css_rule(&html, ".sum .total").contains("#ffc83c"), "{path}: the total is not gold");
        assert!(!css_rule(&html, ".watch .ask").contains("color"), "{path}: the question has the white of the names");
        // watch_head has the grey of the other small labels of a half (the word of the team at the
        // middle stop of part 39).
        assert_eq!(css_value(css_rule(&html, ".watch .head"), "color"), css_value(css_rule(&html, ".today .label"), "color"), "{path}: watch_head has the grey of the label of today");
        // A match without a name ends at the right edge of the half too: the script leaves the
        // name empty for `---`, and an empty name keeps no space before it.
        assert_eq!(css_value(css_rule(&html, ".sum .by:empty"), "margin-left"), "0", "{path}: no space for a name that is not there");
        assert!(read(SCRIPT).contains("add.querySelector(\".by\").textContent = shown.name === \"---\" ? \"\" : shown.name;"), "the name of a match without a name is left empty");
        for (rule, f) in old {
            assert_eq!(factor(rule), f, "{path}: {rule} keeps its size");
        }
        for (w, h) in [(1280.0, 720.0), (1920.0, 1080.0), (1920.0, 940.0), (1440.0, 780.0), (1366.0, 650.0), (1280.0, 600.0), (1366.0, 768.0), (1280.0, 1024.0)] {
            let l = board_layout(&html, w, h);
            let smallest = l.fonts.iter().map(|(_, f)| *f).fold(f64::INFINITY, f64::min);
            assert!(l.free >= 0.0, "{path} {w}x{h}: {:.1} px too high", -l.free);
            // 16:9 and taller (1366 x 768 counts as 16:9): the unit is the old one, 1 % of the width.
            if w / h <= 1366.0 / 768.0 {
                assert_eq!(l.u, w / 100.0, "{path} {w}x{h}: the old sizes");
                assert!(l.gone.is_empty(), "{path} {w}x{h}: everything shows");
            }
            match (w as u32, h as u32) {
                (1280, 720) => {
                    assert!(l.free >= 8.0, "{path}: {:.2} px free at the bottom at 1280 x 720", l.free);
                    for (rule, _, new) in BOARD_TEXTS {
                        if new {
                            assert!(l.fonts.iter().any(|(r, f)| *r == rule && *f >= 20.0), "{path}: {rule} at least 20 px at 1280 x 720");
                        }
                    }
                    assert!(l.fonts.iter().any(|(r, f)| *r == ".watch .ask" && *f >= 20.0), "{path}: the question at least 20 px");
                }
                (1920, 940) | (1440, 780) => {
                    assert!(l.gone.is_empty() && smallest >= 20.0, "{path} {w}x{h}: everything shows, the smallest text {smallest:.2} px");
                }
                (1366, 650) => {
                    assert!(!l.gone.contains(&".sum") && smallest >= 20.0, "{path} {w}x{h}: the block shows, the smallest text {smallest:.2} px");
                }
                (1280, 600) => {
                    assert!(smallest >= 20.0, "{path} {w}x{h}: the smallest text {smallest:.2} px");
                }
                _ => {}
            }
            let parts: Vec<String> = l.parts.iter().map(|(n, v)| format!("{n} {v:.2}")).collect();
            println!("G33 {path} {w}x{h}: unit {:.3} px, gone {:?}, smallest text {smallest:.2} px, free at the bottom {:.2} px; {}", l.u, l.gone, l.free, parts.join(", "));
        }
    }
}

#[test]
fn g33_the_booth_guide_has_the_two_points_of_2_6() {
    let spec = read("docs/spec/G33_board_day_totals.md");
    let part = &spec[spec.find("### 2.6").expect("2.6")..];
    let open = part.find("```\n").unwrap() + 4;
    let points = &part[open..open + part[open..].find("```").unwrap()];
    assert_eq!(points.lines().count(), 4, "the four lines of the two points");
    let guide = read("BOOTH.md");
    assert_eq!(guide.matches(points).count(), 1, "BOOTH.md: the two points once, letter for letter");
    let pages = &guide[guide.find("## 4. Pages\n").expect("section 4")..guide.find("## 5.").expect("section 5")];
    assert!(pages.contains(points), "BOOTH.md: in section 4");
    assert!(!guide.contains("of the same browser, on the second monitor:"), "BOOTH.md: the old point gave way");
    let lines = guide.lines().count();
    assert!(lines <= 100, "BOOTH.md: {lines} lines, at most 100");
    println!("G33 BOOTH.md: the two points of 2.6 once, letter for letter, in section 4; {lines} lines");
}

// ---- G39 (docs/spec/G39_board_pictures_first.md): today's first up to twice as large, a dark
// picture of each game behind its half with the figures of the game, and three colours. Every
// check below works out a list of the limits that a page breaks; the page of the web set must
// break none, and a copy of it changed in memory in one place must break that one limit and no
// other, so each limit is shown once to be able to fail.

/// The eight windows of G33 check 5 and the three more of G39 check 1.
const G39_WINDOWS: [(f64, f64); 11] = [
    (1280.0, 720.0),
    (1920.0, 1080.0),
    (1920.0, 940.0),
    (1440.0, 780.0),
    (1366.0, 650.0),
    (1280.0, 600.0),
    (1366.0, 768.0),
    (1280.0, 1024.0),
    (1280.0, 599.0),
    (1280.0, 577.0),
    (1280.0, 560.0),
];

/// The windows of G39 check 4, in which the team measures the contrast in a browser.
const CHECK4_WINDOWS: [(f64, f64); 7] = [(1280.0, 720.0), (1366.0, 768.0), (1920.0, 1080.0), (1280.0, 600.0), (1366.0, 600.0), (1280.0, 560.0), (1024.0, 768.0)];

/// The font size of every text of the scoreboard at the commit before G39, in units.
const SIZES_BEFORE: [(&str, f64); 13] = [
    (".set", 2.2),
    (".half h1", 3.6),
    (".today .label", 1.7),
    (".first .top", 3.2),
    (".first .none", 2.0),
    (".sum .label", 1.7),
    (".sum .num", 2.4),
    (".sum .add", 2.0),
    (".sum .note", 1.7),
    (".half h2", 1.7),
    (".best .row", 2.4),
    (".watch .head", 1.6),
    (".watch .ask", 2.0),
];

/// A length of the styles in units of the page (`calc(n * var(--u))`, or 0).
fn in_units(expr: &str) -> f64 {
    css_len(expr, 0.0, 0.0, 1.0)
}

/// A copy of a text changed in one place, for a check that must then fail. The place stands there once.
fn changed(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "the place to change stands once: {from:?}");
    text.replacen(from, to, 1)
}

/// The limits that some faults break, each once, without their details.
fn broken(faults: &[(&'static str, String)]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = faults.iter().map(|(limit, _)| *limit).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The parts of a list value such as `background-image`, split at the commas outside brackets.
fn css_list(value: &str) -> Vec<&str> {
    let (mut depth, mut from, mut out) = (0, 0, Vec::new());
    for (i, c) in value.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(value[from..i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    out.push(value[from..].trim());
    out
}

/// One side of a shorthand such as `margin` or `padding`: 0 top, 1 right, 2 bottom, 3 left.
fn css_side(value: &str, side: usize, w: f64, h: f64, u: f64) -> f64 {
    let parts = css_parts(value);
    let i = match (parts.len(), side) {
        (1, _) => 0,
        (2, s) => s % 2,
        (3, 3) => 1,
        (_, s) => s,
    };
    css_len(parts[i], w, h, u)
}

/// The style sheet of a page.
fn style_sheet(html: &str) -> &str {
    let from = html.find("<style>\n").expect("a style sheet") + "<style>\n".len();
    &html[from..from + html[from..].find("</style>").expect("the end of the style sheet")]
}

fn hex(s: &str) -> [f64; 3] {
    let s = s.strip_prefix('#').filter(|s| s.len() == 6).unwrap_or_else(|| panic!("a colour #rrggbb: {s}"));
    let at = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).unwrap() as f64;
    [at(0), at(2), at(4)]
}

/// `rgba(r, g, b, a)`: the colour and how much of it covers what is under it.
fn rgba(s: &str) -> ([f64; 3], f64) {
    let inner = s.strip_prefix("rgba(").and_then(|s| s.strip_suffix(')')).unwrap_or_else(|| panic!("rgba(...): {s}"));
    let v: Vec<f64> = inner.split(", ").map(|x| x.parse().unwrap()).collect();
    ([v[0], v[1], v[2]], v[3])
}

/// The relative luminance of a colour, as WCAG 2 counts it.
fn luminance(c: [f64; 3]) -> f64 {
    let lin = |v: f64| {
        let v = v / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}

/// The grey (0 to 255) that has a luminance.
fn grey_of(l: f64) -> f64 {
    255.0 * if l <= 0.0031308 { 12.92 * l } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 }
}

/// The contrast of two luminances, as WCAG 2 counts it.
fn contrast(a: f64, b: f64) -> f64 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

// ---- G39 F1: today's first.

/// The limits of G39 F1 and check 1 that a scoreboard page and the script break, as (limit, detail).
fn g39_first_faults(html: &str, script: &str) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let units = |rule: &str, property: &str| in_units(css_value(css_rule(html, rule), property));
    let size = units(".first .top", "font-size");
    let height = units(".first", "min-height");
    let line: f64 = css_value(css_rule(html, ".first .top"), "line-height").parse().unwrap();
    if size != 6.4 {
        out.push(("today's first is 6.4 units", format!("{size} units")));
    }
    if height != 7.62 {
        out.push(("its box is 7.62 units", format!("{height} units")));
    }
    if line != 1.19 {
        out.push(("its line height is 1.19", format!("{line}")));
    }
    for (rule, before) in SIZES_BEFORE.iter().filter(|(r, _)| *r != ".first .top") {
        let now = units(rule, "font-size");
        if now != *before {
            out.push(("every other text keeps its size", format!("{rule}: {now} units, before {before}")));
        }
    }
    for (w, h) in G39_WINDOWS {
        let l = board_layout(html, w, h);
        let smallest = l.fonts.iter().map(|(_, f)| *f).fold(f64::INFINITY, f64::min);
        if l.free < 0.0 {
            out.push(("nothing is higher than the window", format!("{w}x{h}: {:.2} px too high", -l.free)));
        }
        if smallest < 20.0 {
            out.push(("the smallest text is at least 20 px", format!("{w}x{h}: {smallest:.2} px")));
        }
        if (w, h) == (1280.0, 720.0) && l.free < 8.0 {
            out.push(("at least 8 px are free at 1280 x 720", format!("{:.2} px", l.free)));
        }
    }
    // The script sets the size at once: after a new first, a first that gets its name and a row
    // that goes away (each makes the half new), and after a change of the window size. It starts
    // from the size of the style sheet each time and goes no lower than half of it (3.2 units).
    let fit = script.find("function fitFirst(first) {").map(|at| &script[at..at + script[at..].find("\n    }\n").unwrap()]);
    let resize = script.find("window.addEventListener(\"resize\", function () {").map(|at| &script[at..at + script[at..].find("\n    });").unwrap()]);
    let made = script.contains("first.appendChild(rowLine(game, \"top\", null, s.today, t));\n          fitFirst(first);");
    match (fit, resize) {
        (Some(fit), Some(resize)) if made && resize.contains("fitFirst(") && fit.contains("top.style.fontSize = \"\";") && fit.contains("full / 2") => {}
        _ => out.push(("the script fits the line at once", "fitFirst is missing, or a call of it".to_string())),
    }
    out
}

#[test]
fn g39_f1_todays_first_is_twice_as_large_and_the_page_still_fits() {
    let script = read(SCRIPT);
    for set in SETS {
        let path = format!("{set}/board.html");
        let html = read(&path);
        // What the test is about is there: each of the 13 texts has a font size in units.
        for (rule, _) in SIZES_BEFORE {
            assert!(css_value(css_rule(&html, rule), "font-size").ends_with("* var(--u))"), "{path}: {rule} has a size in units");
        }
        let faults = g39_first_faults(&html, &script);
        assert!(faults.is_empty(), "{path}: {faults:?}");
        for (w, h) in G39_WINDOWS {
            let l = board_layout(&html, w, h);
            let smallest = l.fonts.iter().map(|(_, f)| *f).fold(f64::INFINITY, f64::min);
            let first = css_len(css_value(css_rule(&html, ".first .top"), "font-size"), w, h, l.u);
            let parts: Vec<String> = l.parts.iter().map(|(n, v)| format!("{n} {v:.2}")).collect();
            println!("G39 F1 {path} {w}x{h}: unit {:.3} px, gone {:?}, today's first {first:.2} px (at least {:.2}), smallest text {smallest:.2} px, free at the bottom {:.2} px; {}", l.u, l.gone, first / 2.0, l.free, parts.join(", "));
        }
        // Each limit can fail.
        let cases = [
            ("font-size: calc(6.4 * var(--u));", "font-size: calc(3.2 * var(--u));", "today's first is 6.4 units"),
            ("line-height: 1.19;", "line-height: 1.18;", "its line height is 1.19"),
            ("min-height: calc(7.62 * var(--u));", "min-height: calc(7.625 * var(--u));", "its box is 7.62 units"),
            ("height: calc(2.04 * var(--u));\n  font-size: calc(1.7 * var(--u));\n  line-height: 1.2;\n  color: #96a0b4;\n  white-space: nowrap;\n}\n.sum .note.new", "height: calc(2.04 * var(--u));\n  font-size: calc(1.8 * var(--u));\n  line-height: 1.2;\n  color: #96a0b4;\n  white-space: nowrap;\n}\n.sum .note.new", "every other text keeps its size"),
            ("calc(100vh / 51)", "calc(100vh / 49)", "nothing is higher than the window"),
            ("(max-height: 599px) {\n  :root {", "(max-height: 576px) {\n  :root {", "the smallest text is at least 20 px"),
            ("margin: calc(1.2 * var(--u)) 0;", "margin: calc(1.3 * var(--u)) 0;", "at least 8 px are free at 1280 x 720"),
        ];
        for (from, to, limit) in cases {
            let faults = g39_first_faults(&changed(&html, from, to), &script);
            assert_eq!(broken(&faults), [limit], "{path}: {from:?} made {to:?} breaks this limit and no other: {faults:?}");
        }
        let resize = "      showSum(1);\n      GAMES.forEach(function (game) {\n        fitFirst(document.querySelector(\".half[data-game=\\\"\" + game.id + \"\\\"] .first\"));\n      });\n";
        let faults = g39_first_faults(&html, &changed(&script, resize, "      showSum(1);\n"));
        assert_eq!(broken(&faults), ["the script fits the line at once"], "{path}: a script without the call on a new window size: {faults:?}");
        println!("G39 F1 {path}: today's first 6.4 units, box 7.62, line height 1.19; the 12 other texts keep their sizes; {} windows; each of the 8 limits fails on a copy changed for it", G39_WINDOWS.len());
    }
}

/// The guard of the G33 helper `board_layout` (255m2.go (1)): the media blocks that it does not
/// read hold only what G39 put there, and a text size in one of them makes the helper fail.
#[test]
fn g39_the_media_blocks_that_board_layout_does_not_read_hold_only_what_g39_put_there() {
    let size = "  .today .label {\n    font-size: calc(1.2 * var(--u));\n  }\n";
    for set in SETS {
        let path = format!("{set}/board.html");
        let html = read(&path);
        let faults = unread_media_faults(&html);
        assert!(faults.is_empty(), "{path}: {faults:?}");
        // What the test is about is there: three media blocks that do not set the unit, one of
        // them without min-width.
        let blocks = html.split("\n@media ").skip(1).map(|b| &b[..b.find("\n}").unwrap()]).collect::<Vec<_>>();
        let unread = blocks.iter().filter(|b| !b.contains("\n  :root {\n")).collect::<Vec<_>>();
        assert_eq!((blocks.len(), unread.len(), unread.iter().filter(|b| !b.starts_with("(min-width: ")).count()), (5, 3, 1), "{path}: the media blocks");
        // A text size put into a block of `.half::before` and into the block of max-aspect-ratio:
        // each is the one fault, names its block, and makes `board_layout` fail; the rule of the
        // text at the top of the style sheet, which the rest of the helper reads, stays as it is.
        let places = [
            ("    height: calc(13.88 * var(--u) + 4px);\n  }\n", "(min-width: 1250px) and (max-height: 702px)`"),
            ("    background-size: auto, calc(192 * var(--u)) calc(88 * var(--u)), calc(192 * var(--u)) calc(88 * var(--u)), auto, auto calc(88 * var(--u));\n  }\n", "(max-aspect-ratio: 3/2)`"),
        ];
        for (after, block) in places {
            let copy = changed(&html, after, &format!("{after}{size}"));
            let faults = unread_media_faults(&copy);
            assert!(faults.len() == 1 && faults[0].contains(block) && faults[0].contains("the rule .today .label"), "{path}: a text size in the block {block}: {faults:?}");
            assert_eq!(css_rule(&copy, ".today .label"), css_rule(&html, ".today .label"), "{path}: the rule that the helper reads stays");
            let failed = std::panic::catch_unwind(|| board_layout(&copy, 1280.0, 720.0)).is_err();
            assert!(failed, "{path}: board_layout fails on the copy with a text size in the block {block}");
            println!("G39 {path}: board_layout fails on a text size in the block {block}: {}", faults[0]);
        }
        println!("G39 {path}: {} media blocks, {} of them do not set the unit and hold only what G39 put there", blocks.len(), unread.len());
    }
}

// ---- G39 F2: the pictures.

/// The five pictures of G39 F2: the rule that names each, and its path from the folder of the web set.
const PICTURES: [(&str, &str); 5] = [
    (".half[data-game=\"gold-keeper\"]", "gold-and-gone/assets/gold-keeper/art/bg.png"),
    (".half[data-game=\"gold-keeper\"]::after", "gold-and-gone/assets/gold-keeper/art/scout_look.png"),
    (".half[data-game=\"frontline-swap\"]", "frontline-swap/assets/frontline-swap/art/bg8_wall.png"),
    (".half[data-game=\"frontline-swap\"]::after", "frontline-swap/assets/frontline-swap/art/small_stand.png"),
    (".half[data-game=\"frontline-swap\"]::after", "frontline-swap/assets/frontline-swap/art/big_stand.png"),
];

/// A sheet of figures: the size of a cell, the columns and the number of cells, from the text file
/// beside the sheet, and the size of the sheet in px, from the file itself.
struct Sheet {
    cell: (f64, f64),
    cols: usize,
    cells: usize,
    size: (f64, f64),
}

fn sheet(set: &str, picture: &str) -> Sheet {
    let txt_path = format!("{set}/{}.txt", picture.strip_suffix(".png").expect("a PNG"));
    let txt = read(&txt_path);
    let field = |key: &str| -> Vec<f64> {
        let prefix = format!("{key} ");
        let line = txt.lines().find_map(|l| l.strip_prefix(prefix.as_str())).unwrap_or_else(|| panic!("{txt_path}: no line {key}"));
        line.split_whitespace().map(|v| v.parse().unwrap()).collect()
    };
    let cell = field("CELL");
    let (w, h) = gold_keeper::sheet::png_size(&std::fs::read(repo(&format!("{set}/{picture}"))).unwrap()).expect("a PNG");
    Sheet { cell: (cell[0], cell[1]), cols: field("COLS")[0] as usize, cells: field("N")[0] as usize, size: (w as f64, h as f64) }
}

/// The top of the box of today's first, from the top of a half, in units.
fn first_top(html: &str) -> f64 {
    let rule = |r: &str| css_rule(html, r);
    let line = |r: &str| in_units(css_value(rule(r), "font-size")) * css_value(rule(r), "line-height").parse::<f64>().unwrap();
    css_side(css_value(rule(".half"), "padding"), 0, 0.0, 0.0, 1.0) + line(".half h1") + css_side(css_value(rule(".half h1"), "margin"), 2, 0.0, 0.0, 1.0) + line(".today .label") + css_side(css_value(rule(".first"), "margin"), 0, 0.0, 0.0, 1.0)
}

/// One figure: its file, and the cell that stands in the box, in units from the top left of the box.
struct Figure {
    file: String,
    scale: f64,
    cell: (f64, f64, f64, f64),
    index: usize,
}

/// The limits of G39 F2 and check 3 that a scoreboard page breaks with the pictures of a web set.
fn g39_picture_faults(html: &str, set: &str) -> (Vec<(&'static str, String)>, Vec<Figure>) {
    let mut out = Vec::new();
    let style = style_sheet(html);
    // The pictures that the style sheet names, each with the rule it stands in.
    let mut named: Vec<(String, String)> = Vec::new();
    for (at, _) in style.match_indices("url(") {
        let before = &style[..at];
        let open = before.rfind(" {\n").expect("a rule");
        let selector = &before[before[..open].rfind('\n').map_or(0, |i| i + 1)..open];
        let url = &style[at + 4..at + style[at..].find(')').unwrap()];
        named.push((selector.to_string(), url.to_string()));
    }
    named.sort();
    let mut five: Vec<(String, String)> = PICTURES.iter().map(|(r, p)| (r.to_string(), p.to_string())).collect();
    five.sort();
    if named != five {
        out.push(("the style sheet names the five pictures of F2 and no other", format!("{named:?}")));
        return (out, Vec::new());
    }
    let missing: Vec<&str> = PICTURES.iter().map(|(_, p)| *p).filter(|p| !repo(&format!("{set}/{p}")).is_file()).collect();
    if !missing.is_empty() {
        out.push(("each picture is a file of the web set", format!("{set}: {missing:?}")));
    }
    // The ground of the page stays, and every layer over a picture has its colour (each stop of
    // each gradient of the halves, and the darker ground of the rows), so without the picture the
    // half is the plain ground.
    let ground = css_value(css_rule(html, "html, body"), "background");
    let mut layers = Vec::new();
    for game in ["gold-keeper", "frontline-swap"] {
        for image in css_list(css_value(css_rule(html, &format!(".half[data-game=\"{game}\"]")), "background-image")) {
            if let Some((_, stops)) = gradient(image, 1.0, 1.0, 1.0) {
                layers.push(stops.iter().all(|s| s.1 == hex("#101218")));
            }
        }
    }
    if html.contains("\n.half::before {\n") {
        layers.push(rgba(css_value(css_rule(html, ".half::before"), "background")).0 == hex("#101218"));
    }
    if ground != "#101218" || layers.contains(&false) {
        out.push(("the ground #101218 stays under the pictures", format!("ground {ground}, layers of the ground colour {layers:?}")));
    }
    let figures = css_rule(html, ".half::after");
    let filters = PICTURES.iter().filter(|(r, _)| r.ends_with("::after")).filter(|(r, _)| css_rule(html, r).contains("filter")).count();
    if css_value(figures, "filter") != "brightness(0.85)" || filters > 0 {
        out.push(("each figure has 0.85 times the brightness of its sheet", css_value(figures, "filter").to_string()));
    }
    // No element comes into a half: no picture element in the page, and each half has the 18
    // elements of G33 2.6.
    let elements = ["<img", "<picture", "<canvas", "<svg", "<video", "<iframe", "<object", "<embed"].iter().filter(|t| html.contains(**t)).count();
    let mut counts = Vec::new();
    for game in ["gold-keeper", "frontline-swap"] {
        let open = format!("<section class=\"half\" data-game=\"{game}\">\n");
        let start = html.find(&open).unwrap() + open.len();
        let body = &html[start..start + html[start..].find("</section>").unwrap()];
        counts.push(body.match_indices('<').filter(|(i, _)| body.as_bytes()[i + 1].is_ascii_alphabetic()).count());
    }
    if elements > 0 || counts != [18, 18] {
        out.push(("no element is added to a half", format!("{elements} picture elements, elements in the halves {counts:?}")));
    }
    // Nothing moves or changes a picture in time: no animation or transition in a rule with a
    // picture, and no keyframes that touch a picture, a place, a filter or the light.
    let mut timed: Vec<String> = [".half", ".half::after"].iter().chain(PICTURES.iter().map(|(r, _)| r)).filter(|r| css_rule(html, r).contains("animation") || css_rule(html, r).contains("transition")).map(|r| r.to_string()).collect();
    for (at, _) in style.match_indices("@keyframes ") {
        let frames = &style[at..at + style[at..].find("\n}").unwrap()];
        if ["url(", "background-image", "background-position", "background-size", "transform", "filter", "opacity", "content"].iter().any(|p| frames.contains(p)) {
            timed.push(frames.lines().next().unwrap().to_string());
        }
    }
    if !timed.is_empty() {
        out.push(("no rule moves or changes a picture in time", format!("{timed:?}")));
    }
    // The figures: one whole cell of its sheet each, in its own proportions, the cell of the scout
    // and of BIG 8.4 units high, SMALL at the scale of BIG and at the left of it, the feet on one
    // line at the bottom of the box. The cells beside the one shown lie outside the box.
    let mut found = Vec::new();
    if missing.is_empty() {
        let height = in_units(css_value(figures, "height"));
        let mut wrong = Vec::new();
        for game in ["gold-keeper", "frontline-swap"] {
            let rule = css_rule(html, &format!(".half[data-game=\"{game}\"]::after"));
            let width = in_units(css_value(rule, "width"));
            let images = css_list(css_value(rule, "background-image"));
            let places = css_list(css_value(rule, "background-position"));
            let sizes = css_list(css_value(rule, "background-size"));
            assert!(images.len() == places.len() && images.len() == sizes.len(), "{game}: a place and a size for each picture");
            for ((image, place), size) in images.iter().zip(&places).zip(&sizes) {
                let file = image.strip_prefix("url(").and_then(|u| u.strip_suffix(')')).unwrap().to_string();
                let s = sheet(set, &file);
                let rows = s.cells.div_ceil(s.cols);
                assert_eq!((s.size.0, s.size.1), (s.cols as f64 * s.cell.0, rows as f64 * s.cell.1), "{file}: the sheet is its cells");
                let (x, y) = { let p = css_parts(place); (in_units(p[0]), in_units(p[1])) };
                let (sw, sh) = { let p = css_parts(size); (in_units(p[0]), in_units(p[1])) };
                let scale = sh / s.size.1;
                if (sw / s.size.0 - scale).abs() > 1e-6 {
                    wrong.push(format!("{file}: not in its own proportions"));
                }
                let (cw, ch) = (s.cell.0 * scale, s.cell.1 * scale);
                let inside: Vec<usize> = (0..s.cells)
                    .filter(|i| {
                        let (l, t) = (x + (i % s.cols) as f64 * cw, y + (i / s.cols) as f64 * ch);
                        (l + cw).min(width) - l.max(0.0) > 1e-3 && (t + ch).min(height) - t.max(0.0) > 1e-3
                    })
                    .collect();
                if inside.len() != 1 {
                    wrong.push(format!("{file}: {} cells in the box", inside.len()));
                    continue;
                }
                let i = inside[0];
                let cell = (x + (i % s.cols) as f64 * cw, y + (i / s.cols) as f64 * ch, cw, ch);
                if cell.0 < -1e-3 || cell.1 < -1e-3 || cell.0 + cw > width + 1e-3 || (cell.1 + ch - height).abs() > 1e-3 {
                    wrong.push(format!("{file}: cell {i} is not whole in the box with its feet at the bottom"));
                }
                found.push(Figure { file, scale, cell, index: i });
            }
        }
        let scale_of = |name: &str| found.iter().find(|f| f.file.ends_with(name)).map(|f| f.scale);
        for name in ["scout_look.png", "big_stand.png"] {
            if let Some(f) = found.iter().find(|f| f.file.ends_with(name)) {
                if (f.cell.3 - 8.4).abs() > 1e-3 {
                    wrong.push(format!("{name}: the cell is {:.4} units high", f.cell.3));
                }
            }
        }
        if scale_of("small_stand.png").zip(scale_of("big_stand.png")).is_none_or(|(a, b)| (a - b).abs() > 1e-6) {
            wrong.push("SMALL is not at the scale of BIG".to_string());
        }
        let left_of = |name: &str| found.iter().find(|f| f.file.ends_with(name)).map(|f| (f.cell.0, f.cell.0 + f.cell.2));
        if left_of("small_stand.png").zip(left_of("big_stand.png")).is_none_or(|(a, b)| a.1 > b.0 + 1e-3) {
            wrong.push("SMALL is not at the left of BIG".to_string());
        }
        if !wrong.is_empty() {
            out.push(("each figure is one whole cell at the height of F2, the feet on one line", format!("{wrong:?}")));
        }
        // The place: at the right edge of the values of the half, the feet just above the box of
        // today's first (at most 0.5 units), the top under the line board_title (the top of the half).
        let top = in_units(css_value(figures, "top"));
        let right = in_units(css_value(figures, "right"));
        let edge = css_side(css_value(css_rule(html, ".half"), "padding"), 1, 0.0, 0.0, 1.0);
        let gap = first_top(html) - (top + height);
        if right != edge || top < 0.0 || !(0.0..=0.5).contains(&gap) {
            out.push(("the figures stand under board_title, just above today's first, at the right edge", format!("top {top}, right {right} (edge {edge}), gap {gap:.3} units")));
        }
    }
    (out, found)
}

#[test]
fn g39_f2_the_pictures_are_the_five_files_and_the_figures_stand_still_above_todays_first() {
    for set in SETS {
        let path = format!("{set}/board.html");
        let html = read(&path);
        let (faults, figures) = g39_picture_faults(&html, set);
        assert!(faults.is_empty(), "{path}: {faults:?}");
        // What the test is about is there: three figures, each a cell of its sheet.
        assert_eq!(figures.len(), 3, "{path}: the scout, SMALL and BIG");
        let after = css_rule(&html, ".half::after");
        let (top, height) = (in_units(css_value(after, "top")), in_units(css_value(after, "height")));
        let edge = css_side(css_value(css_rule(&html, ".half"), "padding"), 1, 0.0, 0.0, 1.0);
        for f in &figures {
            let game = if f.file.starts_with("gold-and-gone/") { "gold-keeper" } else { "frontline-swap" };
            let width = in_units(css_value(css_rule(&html, &format!(".half[data-game=\"{game}\"]::after")), "width"));
            println!(
                "G39 F2 {path} {}: cell {} of its sheet, {:.4} x {:.4} units, its left {:.4} units from the left of the figure box ({width:.4} x {height} units, top {top}, its right edge {edge} units from the right of the half)",
                f.file, f.index, f.cell.2, f.cell.3, f.cell.0
            );
        }
        let gap = first_top(&html) - (top + height);
        for (w, h) in CHECK4_WINDOWS {
            let l = board_layout(&html, w, h);
            let half = (w - 2.0) / 2.0;
            let content = half - 2.0 * edge * l.u;
            for game in ["gold-keeper", "frontline-swap"] {
                let width = in_units(css_value(css_rule(&html, &format!(".half[data-game=\"{game}\"]::after")), "width")) * l.u;
                println!(
                    "G39 F2 {path} {w}x{h} {game}: figures {width:.1} x {:.1} px, top {:.1} px under board_title, feet {:.2} px above today's first; room left of them for the name of the game {:.1} px of the {content:.1} px of the values",
                    height * l.u,
                    top * l.u,
                    gap * l.u,
                    content - width
                );
            }
        }
        // Each limit can fail.
        let cases = [
            ("  background: #101218;\n  color: #eef0f6;\n", "  background: #101218;\n  color: #eef0f6;\n  background-image: url(gold-and-gone/assets/cover.jpg);\n", "the style sheet names the five pictures of F2 and no other"),
            ("  background: #101218;\n  color: #eef0f6;\n", "  background: #14161c;\n  color: #eef0f6;\n", "the ground #101218 stays under the pictures"),
            ("filter: brightness(0.85);", "filter: brightness(0.9);", "each figure has 0.85 times the brightness of its sheet"),
            ("<h1 data-w=\"name_gk\"></h1>\n", "<h1 data-w=\"name_gk\"></h1><span></span>\n", "no element is added to a half"),
            ("  filter: brightness(0.85);\n  pointer-events: none;\n}", "  filter: brightness(0.85);\n  pointer-events: none;\n  animation: blink 1s step-end 8;\n}", "no rule moves or changes a picture in time"),
            ("calc(-19.0703 * var(--u)) calc(2.3459 * var(--u))", "calc(-16.3459 * var(--u)) calc(2.3459 * var(--u))", "each figure is one whole cell at the height of F2, the feet on one line"),
            // The scout at 0.9 of its height, its feet still at the bottom of the box (255m.go (3)).
            ("  background-position: 0 0;\n  background-size: calc(38.9165 * var(--u)) calc(16.8 * var(--u));", "  background-position: 0 calc(0.84 * var(--u));\n  background-size: calc(35.02485 * var(--u)) calc(15.12 * var(--u));", "each figure is one whole cell at the height of F2, the feet on one line"),
            // SMALL at 1.1 times the scale of BIG, cell 7 whole at the left of the box, its feet on the line.
            ("calc(-19.0703 * var(--u)) calc(2.3459 * var(--u)), calc(3.3243 * var(--u)) 0;\n  background-size: calc(21.7946 * var(--u)) calc(36.3243 * var(--u))", "calc(-20.97711 * var(--u)) calc(1.74054 * var(--u)), calc(3.3243 * var(--u)) 0;\n  background-size: calc(23.97406 * var(--u)) calc(39.95673 * var(--u))", "each figure is one whole cell at the height of F2, the feet on one line"),
            ("top: calc(1.98 * var(--u));", "top: calc(2.4 * var(--u));", "the figures stand under board_title, just above today's first, at the right edge"),
        ];
        for (from, to, limit) in cases {
            let (faults, _) = g39_picture_faults(&changed(&html, from, to), set);
            assert_eq!(broken(&faults), [limit], "{path}: {from:?} made {to:?} breaks this limit and no other: {faults:?}");
        }
        let (faults, _) = g39_picture_faults(&html, "docs");
        assert_eq!(broken(&faults), ["each picture is a file of the web set"], "{path}: with a folder that does not hold the pictures: {faults:?}");
        println!("G39 F2 {path}: the five pictures of F2 and no other, each a file of {set}; the ground #101218 under them; the figures at 0.85; no element added; nothing in time; the gap from the feet to today's first {gap:.2} units; each of the 8 limits fails on a copy changed for it");
    }
}

/// A part of a half that is measured: from its left to its right and from its top to its bottom
/// in px, the colours of its texts, and the limit of grey 40 that it keeps if it lies on the
/// darker ground of the rows.
struct TextBand {
    name: &'static str,
    x0: f64,
    x1: f64,
    top: f64,
    bottom: f64,
    colours: Vec<(&'static str, [f64; 3])>,
    dark: Option<&'static str>,
}

const ROWS_DARK: &str = "behind the rows and the two lines of 2.5 no pixel is lighter than grey 40";
const STRIP_DARK: &str = "between the rows and the two lines of 2.5 no pixel is lighter than grey 40";

/// The widths in units of the short grey texts: the widest that the team measured in a browser,
/// in the two languages and in several windows (255m.go (1)); the number of matches with four
/// digits (with one digit it is 12.0). The test measures each of these texts over 1.25 times its
/// width from the left edge of the values; every other text over the whole width of the values.
const TEAM_WIDTHS: [(&str, f64); 6] = [
    ("today", 9.7),
    ("label of the total, gold-keeper", 16.1),
    ("label of the total, frontline-swap", 26.6),
    ("number of matches", 15.2),
    ("board_best", 13.8),
    ("board_none", 21.5),
];

/// The parts of a half that are measured in a window, from the styles, with the left and right
/// edge of the values, the unit, and the place right of the block of the total (top and bottom).
fn text_bands(html: &str, game: &str, w: f64, h: f64) -> (f64, f64, f64, Vec<TextBand>, (f64, f64)) {
    let l = board_layout(html, w, h);
    let u = l.u;
    let rule = |r: &str| css_rule(html, r);
    let len = |r: &str, p: &str| css_len(css_value(rule(r), p), w, h, u);
    let side = |r: &str, p: &str, s: usize| css_side(css_value(rule(r), p), s, w, h, u);
    let line = |r: &str| len(r, "font-size") * css_value(rule(r), "line-height").parse::<f64>().unwrap();
    let colour = |r: &str| hex(css_value(rule(r), "color"));
    let frames = rule("@keyframes blink");
    let blink = hex(frames.lines().find_map(|l| l.trim().strip_prefix("color: ")).unwrap().trim_end_matches(';'));
    let white = colour("html, body");
    let (left, right) = (side(".half", "padding", 3), (w - 2.0) / 2.0 - side(".half", "padding", 1));
    let short = |name: &str| left + 1.25 * TEAM_WIDTHS.iter().find(|(n, _)| *n == name).unwrap().1 * u;
    let mut bands = Vec::new();
    let mut y = side(".half", "padding", 0);
    let mut add = |name: &'static str, y: &mut f64, height: f64, x1: f64, colours: Vec<(&'static str, [f64; 3])>, dark: Option<&'static str>| {
        bands.push(TextBand { name, x0: left, x1, top: *y, bottom: *y + height, colours, dark });
        *y += height;
    };
    add("name of the game", &mut y, line(".half h1"), right, vec![("white", white)], None);
    y += side(".half h1", "margin", 2);
    add("today", &mut y, line(".today .label"), short("today"), vec![("grey", colour(".today .label"))], None);
    y += side(".first", "margin", 0);
    let first = y;
    add("board_none", &mut y, len(".first", "min-height"), short("board_none"), vec![("grey", colour(".first .none"))], None);
    y = first;
    add("today's first", &mut y, len(".first", "min-height"), right, vec![("gold", colour(".first .top"))], None);
    let below_first = y;
    if !l.gone.contains(&".sum") {
        y += side(".sum", "margin", 0);
        add("label of the total", &mut y, len(".sum .label", "height"), short(&format!("label of the total, {game}")), vec![("grey", colour(".sum .label"))], None);
        add("total and added value", &mut y, len(".sum .num", "height"), right, vec![("white", white), ("gold", colour(".sum .add"))], None);
        add("number of matches", &mut y, len(".sum .note", "height"), short("number of matches"), vec![("grey", colour(".sum .note")), ("gold", colour(".sum .note.new"))], None);
    }
    y += side(".half hr", "margin", 0);
    let above_line = y;
    y += 2.0 + side(".half hr", "margin", 2);
    add("board_best", &mut y, line(".half h2"), short("board_best"), vec![("grey", colour(".half h2"))], None);
    y += side(".half h2", "margin", 2);
    let row = 2.0 * side(".best .row", "padding", 0) + line(".best .row");
    add("three rows", &mut y, 3.0 * row, right, vec![("grey of the rank", colour(".rank")), ("white", white), ("gold while it blinks", blink)], Some(ROWS_DARK));
    if !l.gone.contains(&".watch") {
        add("the strip between the rows and the two lines", &mut y, side(".watch", "margin", 0), right, vec![], Some(STRIP_DARK));
        add("the two lines of 2.5", &mut y, line(".watch .head") + line(".watch .ask"), right, vec![("grey", colour(".watch .head")), ("white", white)], Some(ROWS_DARK));
    }
    (left, right, u, bands, (below_first, above_line))
}

/// The luminances of the pixels of the picture of a half behind a box of the half (px from the
/// top left of its padding box), each under every layer over it at that place.
///
/// Without `inner`: the box is first made whole px outward, as a pixel that a text covers only
/// in part counts as covered; each pixel of the file that reaches into it, and one more on every
/// side for the smoothing of a browser, is counted with the least that the layers cover anywhere
/// in its reach within the box, so at the most light that it can show there. With `inner`: only
/// the pixels of the file that stand whole inside the box, each with the most that the layers
/// cover over it, so at the least light that it surely shows.
fn light_behind(pic: &Image, s: &Scene, ground: [f64; 3], (x0, x1, y0, y1): (f64, f64, f64, f64), inner: bool) -> Result<Vec<f64>, (&'static str, String)> {
    let (pw, ph) = (pic.width as usize, pic.height as usize);
    let p = s.picture;
    // The box as the caller gives it: it has a size, and the picture covers all of it.
    if !(x1 > x0 && y1 > y0) || x0 < p.0 || x1 > p.1 || y0 < p.2 || y1 > p.3 {
        return Err((COVERED, format!("box {x0:.2} to {x1:.2} x {y0:.2} to {y1:.2} px, picture {:.2} to {:.2} x {:.2} to {:.2} px", p.0, p.1, p.2, p.3)));
    }
    assert!(s.covers.iter().all(|c| c.colour == ground), "every layer over the picture has the ground colour");
    let k = (p.1 - p.0) / pw as f64;
    let r = if inner { (x0, x1, y0, y1) } else { (x0.floor(), x1.ceil(), y0.floor(), y1.ceil()) };
    let range = |a: f64, b: f64, o: f64, n: usize| -> (usize, usize) {
        let (a, b) = ((a - o) / k, (b - o) / k);
        let (a, b) = if inner { (a.ceil(), b.floor()) } else { (a.floor() - 1.0, b.ceil() + 1.0) };
        (a.max(0.0) as usize, (b.max(0.0) as usize).min(n))
    };
    let ((ax, bx), (ay, by)) = (range(r.0, r.1, p.0, pw), range(r.2, r.3, p.2, ph));
    // The reach of each column and each row of the file in the box, and what each layer covers
    // along it at least and at most.
    let reach = |i: usize, o: f64, lo: f64, hi: f64| -> (f64, f64) {
        if inner {
            (o + i as f64 * k, o + (i + 1) as f64 * k)
        } else {
            ((o + (i as f64 - 1.0) * k).max(lo), (o + (i as f64 + 2.0) * k).min(hi))
        }
    };
    let columns: Vec<(f64, f64)> = (ax..bx).map(|i| reach(i, p.0, r.0, r.1)).collect();
    let rows: Vec<(f64, f64)> = (ay..by).map(|i| reach(i, p.2, r.2, r.3)).collect();
    let across: Vec<Vec<(f64, f64)>> = s.covers.iter().map(|c| columns.iter().map(|&(a, b)| c.along(true, a, b)).collect()).collect();
    let down: Vec<Vec<(f64, f64)>> = s.covers.iter().map(|c| rows.iter().map(|&(a, b)| c.along(false, a, b)).collect()).collect();
    let mut out = Vec::new();
    for (j, py) in (ay..by).enumerate() {
        for (i, px) in (ax..bx).enumerate() {
            if columns[i].1 <= columns[i].0 || rows[j].1 <= rows[j].0 {
                continue;
            }
            let (mut t_least, mut t_most) = (1.0, 1.0);
            for (n, c) in s.covers.iter().enumerate() {
                let ((la, ma), (ld, md)) = (across[n][i], down[n][j]);
                t_most *= 1.0 - c.alpha * la * ld;
                t_least *= 1.0 - c.alpha * ma * md;
            }
            let i = 4 * (py * pw + px);
            let c = [0, 1, 2].map(|j| {
                let v = pic.bytes[i + j] as f64;
                let lighter = v > ground[j];
                let t = if lighter != inner { t_most } else { t_least };
                ground[j] + (v - ground[j]) * t
            });
            out.push(luminance(c));
        }
    }
    if out.is_empty() {
        return Err((COVERED, format!("box {x0:.2} to {x1:.2} x {y0:.2} to {y1:.2} px: no pixel of the picture read")));
    }
    Ok(out)
}

const DARK_REACH: &str = "the darker ground is at its full darkness from 1 px beyond the rows and the two lines on every side";

/// The box in which the darker ground of the rows has its full darkness: where both of its masks
/// are whole.
fn full_dark(c: &Cover) -> Option<(f64, f64, f64, f64)> {
    let whole = |stops: &Option<Vec<(f64, [f64; 3], f64)>>| -> Option<(f64, f64)> {
        let s = stops.as_ref()?;
        let at: Vec<f64> = s.iter().filter(|s| s.2 >= 1.0).map(|s| s.0).collect();
        Some((*at.first()?, *at.last()?))
    };
    let ((a0, a1), (d0, d1)) = (whole(&c.across)?, whole(&c.down)?);
    Some((c.rect.0 + a0, c.rect.0 + a1, c.rect.2 + d0, c.rect.2 + d1))
}

/// The limit of every measurement of the light (255m.go (0)): the box has a width and a height,
/// the picture covers all of it, and at least one pixel was read.
const COVERED: &str = "each part that is measured has a size, lies whole on the picture and has pixels";

/// The windows of the test on the light: those of check 4, and three more that are higher, wider
/// and much wider for their height (255m.go (1)).
const LIGHT_WINDOWS: [(f64, f64); 10] = [(1280.0, 720.0), (1366.0, 768.0), (1920.0, 1080.0), (1280.0, 600.0), (1366.0, 600.0), (1280.0, 560.0), (1024.0, 768.0), (1280.0, 1024.0), (2560.0, 1080.0), (3440.0, 1440.0)];

/// The limits of G39 F2 on the light of the pictures that a scoreboard page breaks, worked out from
/// its styles and the picture files of a web set, and the numbers found, as lines.
fn g39_light_faults(html: &str, set: &str, pictures: &mut Vec<(String, Image)>) -> (Vec<(&'static str, String)>, Vec<String>) {
    let mut out = Vec::new();
    let mut lines = Vec::new();
    let ground = hex(css_value(css_rule(html, "html, body"), "background"));
    for (game, least) in [("gold-keeper", 45.0), ("frontline-swap", 35.0)] {
        for (w, h) in LIGHT_WINDOWS {
            let s = scene(html, set, game, w, h);
            let path = format!("{set}/{}", s.file);
            if !pictures.iter().any(|(p, _)| *p == path) {
                let pic = Image::from_file_with_format(&std::fs::read(repo(&path)).unwrap(), Some(ImageFormat::Png)).unwrap_or_else(|e| panic!("{path}: {e:?}"));
                pictures.push((path.clone(), pic));
            }
            let pic = &pictures.iter().find(|(p, _)| *p == path).unwrap().1;
            let (left, right, _, bands, (below_first, above_line)) = text_bands(html, game, w, h);
            for band in &bands {
                let light = match light_behind(pic, &s, ground, (band.x0, band.x1, band.top, band.bottom), false) {
                    Ok(found) => found,
                    Err((limit, detail)) => {
                        out.push((limit, format!("{game} {w}x{h} {}: {detail}", band.name)));
                        continue;
                    }
                };
                let (read, light) = (light.len(), light.iter().cloned().fold(0.0, f64::max));
                let mut ratios = Vec::new();
                for (name, colour) in &band.colours {
                    let r = contrast(luminance(*colour), light);
                    if r < 4.5 {
                        out.push(("every text has 4.5 to 1 with the lightest pixel behind it", format!("{game} {w}x{h} {}: {name} {r:.2}", band.name)));
                    }
                    ratios.push(format!("{name} {r:.2}"));
                }
                if let Some(limit) = band.dark {
                    if grey_of(light) > 40.0 {
                        out.push((limit, format!("{game} {w}x{h} {}: grey {:.1}", band.name, grey_of(light))));
                    }
                }
                lines.push(format!("{game} {w}x{h} {} ({:.1} to {:.1} x {:.1} to {:.1} px): lightest grey {:.1} of {read} pixels{}{}", band.name, band.x0, band.x1, band.top, band.bottom, grey_of(light), if ratios.is_empty() { "" } else { "; " }, ratios.join(", ")));
            }
            // The darker ground of the rows at its full darkness 1 px or more beyond the rows and
            // the two lines on every side, these made whole px outward.
            let full = s.covers.iter().find(|c| c.across.is_some() && c.down.is_some()).and_then(full_dark);
            let mut reach = Vec::new();
            for band in bands.iter().filter(|b| b.dark == Some(ROWS_DARK)) {
                match full {
                    Some(f) => reach.extend([("left", band.x0.floor() - f.0), ("right", f.1 - band.x1.ceil()), ("top", band.top.floor() - f.2), ("bottom", f.3 - band.bottom.ceil())].map(|(e, d)| (band.name, e, d))),
                    None => reach.push((band.name, "all", f64::NEG_INFINITY)),
                }
            }
            let (name, edge, d) = reach.iter().cloned().fold(("", "", f64::INFINITY), |a, b| if b.2 < a.2 { b } else { a });
            if d < 1.0 {
                out.push((DARK_REACH, format!("{game} {w}x{h} {name}: {d:.2} px at the {edge}")));
            }
            lines.push(format!("{game} {w}x{h}: the full darkness of the darker ground reaches at least {d:.2} px beyond the rows and the two lines (at the {edge} of {name})"));
            if (w, h) == (1280.0, 720.0) {
                // Where no text stands: right of the block of the total, under today's first and
                // above the line. Its left end depends on the width of the widest text of the
                // block, which only a browser knows; here the right quarter of the values.
                let from = left + 0.75 * (right - left);
                let lights = match light_behind(pic, &s, ground, (from, right, below_first, above_line), true) {
                    Ok(found) => found,
                    Err((limit, detail)) => {
                        out.push((limit, format!("{game} {w}x{h} right of the total: {detail}")));
                        continue;
                    }
                };
                let light = grey_of(lights.iter().cloned().fold(0.0, f64::max));
                let reaching = lights.iter().filter(|l| grey_of(**l) >= least).count();
                if light < least {
                    out.push(("the picture shows right of the total: grey 45 for Gold Keeper, 35 for Frontline Swap", format!("{game}: grey {light:.1}")));
                }
                lines.push(format!(
                    "{game} {w}x{h} right of the total ({from:.1} to {right:.1} px, {below_first:.1} to {above_line:.1} px): lightest grey {light:.1}, at least {least}; {reaching} of the {} pixels of the file that stand whole inside reach grey {least}",
                    lights.len()
                ));
            }
        }
    }
    (out, lines)
}

#[test]
fn g39_f2_every_text_wins_over_the_picture_behind_it() {
    let mut pictures = Vec::new();
    for set in SETS {
        let path = format!("{set}/board.html");
        let html = read(&path);
        let (faults, lines) = g39_light_faults(&html, set, &mut pictures);
        for line in &lines {
            println!("G39 light {path} {line}");
        }
        assert!(faults.is_empty(), "{path}: {faults:?}");
        // What the test is about is there: the two pictures, read, and every part in the 10 windows.
        assert_eq!(pictures.len(), 2 * (SETS.iter().position(|s| *s == set).unwrap() + 1), "{path}: both backgrounds read from {set}");
        assert!(lines.len() >= 2 * 10 * 10, "{path}: {} parts measured", lines.len());
        // A box that is empty, beside the picture or half over its edge is a fault of its own.
        let ground = hex(css_value(css_rule(&html, "html, body"), "background"));
        let s = scene(&html, set, "gold-keeper", 1280.0, 720.0);
        let pic = &pictures.iter().find(|(p, _)| *p == format!("{set}/{}", s.file)).unwrap().1;
        let p = s.picture;
        for (what, b) in [("an empty box", (100.0, 100.0, 100.0, 140.0)), ("a box beside the picture", (p.1 + 10.0, p.1 + 50.0, 100.0, 140.0)), ("a box half over the edge of the picture", (p.0 - 20.0, p.0 + 20.0, 100.0, 140.0))] {
            match light_behind(pic, &s, ground, b, false) {
                Err((limit, _)) => assert_eq!(limit, COVERED, "{path}: {what}"),
                Ok(_) => panic!("{path}: {what} is measured"),
            }
        }
        // Each limit can fail.
        let rows_mask = "linear-gradient(transparent, #000 calc(1 * var(--u)), #000 calc(100% - 1 * var(--u)), transparent)";
        let cases = [
            (".today .label {\n  display: block;\n  font-size: calc(1.7 * var(--u));\n  line-height: 1.2;\n  color: #96a0b4;", ".today .label {\n  display: block;\n  font-size: calc(1.7 * var(--u));\n  line-height: 1.2;\n  color: #5a6070;", "every text has 4.5 to 1 with the lightest pixel behind it"),
            // The darker ground lighter in the middle of the rows.
            (rows_mask, "linear-gradient(transparent, #000 calc(1 * var(--u)), #000 calc(5 * var(--u)), rgba(0, 0, 0, 0.4) calc(6 * var(--u)), #000 calc(7 * var(--u)), #000 calc(100% - 1 * var(--u)), transparent)", ROWS_DARK),
            // The darker ground lighter between the rows and the two lines.
            (rows_mask, "linear-gradient(transparent, #000 calc(1 * var(--u)), #000 calc(13 * var(--u) + 2px), rgba(0, 0, 0, 0) calc(13.38 * var(--u) + 2px), #000 calc(13.76 * var(--u) + 2px), #000 calc(100% - 1 * var(--u)), transparent)", STRIP_DARK),
            // The darker ground 2 px lower, so that its fade ends at the top of the rows.
            ("  top: calc(30.12 * var(--u));\n", "  top: calc(30.12 * var(--u) + 2px);\n", DARK_REACH),
            ("rgba(16, 18, 24, 0.84), rgba(16, 18, 24, 0.84)", "rgba(16, 18, 24, 0.9), rgba(16, 18, 24, 0.9)", "the picture shows right of the total: grey 45 for Gold Keeper, 35 for Frontline Swap"),
            ("rgba(16, 18, 24, 0) calc(27 * var(--u))", "rgba(16, 18, 24, 0.45) calc(27 * var(--u))", "the picture shows right of the total: grey 45 for Gold Keeper, 35 for Frontline Swap"),
        ];
        for (from, to, limit) in cases {
            let html = changed(&html, from, to);
            let (faults, _) = g39_light_faults(&html, set, &mut pictures);
            assert_eq!(broken(&faults), [limit], "{path}: {from:?} made {to:?} breaks this limit and no other: {faults:?}");
            println!("G39 light {path}: the copy for {limit:?} breaks it with {}", faults.iter().map(|f| f.1.as_str()).collect::<Vec<_>>().join("; "));
        }
        println!("G39 light {path}: every text 4.5 to 1 or more with the lightest pixel that can stand behind it, in the 10 windows; the rows, the strip and the two lines of 2.5 at most grey 40; the darker ground full 1 px or more beyond them; an empty box, a box beside the picture and one half over its edge each a fault of its own; each of the 5 limits fails on a copy changed for it, the grey 45 and grey 35 of the place right of the total each on its own");
    }
}

// ---- G39 after the middle stop (255m.go (1) and (4)): the layers of each half, how far each
// background reaches, and the parts of each picture that a visitor is to see.

/// A length of these styles in px for the unit `u`: `0`, `Npx`, `N%` of `full`, `var(--u)`,
/// `a * var(--u)`, sums and differences of these in `calc(...)`, and `max(...)` of such lengths.
fn g39_len(expr: &str, u: f64, full: f64) -> f64 {
    let expr = expr.trim();
    if let Some(inner) = expr.strip_prefix("max(").and_then(|e| e.strip_suffix(')')) {
        return css_list(inner).iter().map(|a| g39_len(a, u, full)).fold(f64::NEG_INFINITY, f64::max);
    }
    let body = expr.strip_prefix("calc(").and_then(|e| e.strip_suffix(')')).unwrap_or(expr);
    let (mut total, mut sign, mut term, mut times) = (0.0, 1.0, None::<f64>, false);
    for token in body.split_whitespace() {
        match token {
            "+" | "-" => {
                total += sign * term.take().unwrap_or_else(|| panic!("a length: {expr}"));
                sign = if token == "-" { -1.0 } else { 1.0 };
            }
            "*" => times = true,
            t => {
                let v = if t == "var(--u)" {
                    u
                } else if let Some(n) = t.strip_suffix('%') {
                    n.parse::<f64>().unwrap() / 100.0 * full
                } else if let Some(n) = t.strip_suffix("px") {
                    n.parse().unwrap()
                } else {
                    t.parse().unwrap_or_else(|_| panic!("a length: {expr}"))
                };
                term = Some(match (term, times) {
                    (Some(a), true) => a * v,
                    (None, false) => v,
                    _ => panic!("a length: {expr}"),
                });
                times = false;
            }
        }
    }
    total + sign * term.unwrap_or_else(|| panic!("a length: {expr}"))
}

/// Whether a media condition of the style sheet holds in a window: `(min-width: Npx)`,
/// `(max-height: Npx)` and `(max-aspect-ratio: a/b)`, joined by `and`; "" always holds.
fn media_holds(condition: &str, w: f64, h: f64) -> bool {
    condition.is_empty()
        || condition.split(" and ").all(|c| {
            let c = c.trim().strip_prefix('(').and_then(|c| c.strip_suffix(')')).unwrap_or_else(|| panic!("a condition: {condition}"));
            let (key, value) = c.split_once(": ").unwrap();
            let px = || value.strip_suffix("px").unwrap().parse::<f64>().unwrap();
            match key {
                "min-width" => w >= px(),
                "max-height" => h <= px(),
                "max-aspect-ratio" => {
                    let (a, b) = value.split_once('/').unwrap();
                    w / h <= a.trim().parse::<f64>().unwrap() / b.trim().parse::<f64>().unwrap()
                }
                _ => panic!("a condition: {condition}"),
            }
        })
}

/// The value of a property of a rule in a window: its last declaration in the style sheet, at the
/// top or in a media block that holds there.
fn css_in(html: &str, selector: &str, property: &str, w: f64, h: f64) -> Option<String> {
    let (mut media, mut current, mut comment, mut found) = (String::new(), String::new(), false, None);
    for line in style_sheet(html).lines() {
        let t = line.trim();
        if comment || t.starts_with("/*") {
            comment = !t.contains("*/");
            continue;
        }
        if let Some(c) = line.strip_prefix("@media ").and_then(|l| l.strip_suffix(" {")) {
            media = c.to_string();
        } else if t == "}" {
            if line == "}" && current.is_empty() {
                media.clear();
            }
            current.clear();
        } else if let Some(s) = t.strip_suffix(" {") {
            current = s.to_string();
        } else if let Some((p, v)) = t.split_once(": ") {
            if current == selector && p == property && media_holds(&media, w, h) {
                found = Some(v.trim_end_matches(';').to_string());
            }
        }
    }
    found
}

/// A colour of a gradient or a mask: red, green, blue, and how much it covers.
fn stop_colour(s: &str) -> ([f64; 3], f64) {
    match s {
        "transparent" => ([0.0; 3], 0.0),
        _ if s.starts_with("rgba(") => rgba(s),
        _ if s.len() == 4 => (hex(&format!("#{0}{0}{1}{1}{2}{2}", &s[1..2], &s[2..3], &s[3..4])), 1.0),
        _ => (hex(s), 1.0),
    }
}

/// A gradient: whether it runs across (to the right) or down, and its stops as (place in px from
/// its start, colour, how much it covers). A first stop without a place is at the start, a last
/// one at the end; a stop placed before the one ahead of it is moved to that one, as in CSS.
fn gradient(image: &str, across_len: f64, down_len: f64, u: f64) -> Option<(bool, Vec<(f64, [f64; 3], f64)>)> {
    let inner = image.strip_prefix("linear-gradient(")?.strip_suffix(')')?;
    let mut args = css_list(inner);
    let across = args[0] == "to right";
    if args[0].starts_with("to ") {
        assert!(args[0] == "to right" || args[0] == "to bottom", "a direction: {image}");
        args.remove(0);
    }
    let len = if across { across_len } else { down_len };
    let n = args.len();
    let mut ahead = f64::NEG_INFINITY;
    let stops = args
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let (colour, place) = match a.strip_prefix("rgba(") {
                Some(_) => a.split_at(a.find(')').unwrap() + 1),
                None => a.split_at(a.find(' ').unwrap_or(a.len())),
            };
            let at = match place.trim() {
                "" if i == 0 => 0.0,
                "" if i == n - 1 => len,
                "" => panic!("a stop without a place in the middle: {image}"),
                p => g39_len(p, u, len),
            }
            .max(ahead);
            ahead = at;
            let (c, cover) = stop_colour(colour);
            (at, c, cover)
        })
        .collect();
    Some((across, stops))
}

/// How much a gradient covers at a place from its start: between two stops on the straight line
/// between them, before the first and after the last as these.
fn cover_at(stops: &[(f64, [f64; 3], f64)], p: f64) -> f64 {
    if p <= stops[0].0 {
        return stops[0].2;
    }
    for pair in stops.windows(2) {
        let ((a, _, ca), (b, _, cb)) = (pair[0], pair[1]);
        if p <= b {
            return if b > a { ca + (cb - ca) * (p - a) / (b - a) } else { cb };
        }
    }
    stops[stops.len() - 1].2
}

/// The least and the most that a gradient covers between two places from its start.
fn cover_between(stops: &[(f64, [f64; 3], f64)], p0: f64, p1: f64) -> (f64, f64) {
    let (a, b) = (cover_at(stops, p0), cover_at(stops, p1));
    stops.iter().filter(|s| s.0 > p0 && s.0 < p1).fold((a.min(b), a.max(b)), |(l, m), s| (l.min(s.2), m.max(s.2)))
}

/// A layer of the ground colour over the picture of a half: its box in px from the top left of the
/// padding box of the half, how much it covers at most, and the gradients across and down that
/// scale this (none: the same everywhere). Outside its box it covers nothing.
#[derive(Clone)]
struct Cover {
    rect: (f64, f64, f64, f64),
    alpha: f64,
    across: Option<Vec<(f64, [f64; 3], f64)>>,
    down: Option<Vec<(f64, [f64; 3], f64)>>,
    colour: [f64; 3],
}

impl Cover {
    /// The least and the most of the part of this layer across (or down) between two places; as
    /// the layer is the product of the two parts and its alpha, these give it anywhere in a box.
    fn along(&self, across: bool, a: f64, b: f64) -> (f64, f64) {
        let (stops, r0, r1) = if across { (&self.across, self.rect.0, self.rect.1) } else { (&self.down, self.rect.2, self.rect.3) };
        if b <= r0 || a >= r1 {
            return (0.0, 0.0);
        }
        let (least, most) = match stops {
            Some(s) => cover_between(s, a.max(r0) - r0, b.min(r1) - r0),
            None => (1.0, 1.0),
        };
        (if a < r0 || b > r1 { 0.0 } else { least }, most)
    }
}

/// The unit of a window, and the width and the height in px of the padding box of a half.
fn half_box(html: &str, w: f64, h: f64) -> (f64, f64, f64) {
    let u = board_layout(html, w, h).u;
    let set = css_rule(html, ".set");
    let title = css_side(css_value(set, "padding"), 0, w, h, u) + css_len(css_value(set, "font-size"), w, h, u) * css_value(set, "line-height").parse::<f64>().unwrap();
    (u, (w - 2.0) / 2.0, h - title)
}

/// The picture behind a half in a window, and every layer over it, from the styles: the file, its
/// box in px from the top left of the padding box of the half, and the layers.
struct Scene {
    file: String,
    picture: (f64, f64, f64, f64),
    covers: Vec<Cover>,
    /// The gradients of the half with their boxes, in the order of the style sheet: (box, across, stops).
    gradients: Vec<((f64, f64, f64, f64), bool, Vec<(f64, [f64; 3], f64)>)>,
}

fn scene(html: &str, set: &str, game: &str, w: f64, h: f64) -> Scene {
    let (u, wp, hp) = half_box(html, w, h);
    let rule = format!(".half[data-game=\"{game}\"]");
    let get = |p: &str| css_in(html, &rule, p, w, h).unwrap_or_else(|| panic!("{rule}: no {p}"));
    let (images, places, sizes) = (get("background-image"), get("background-position"), get("background-size"));
    let (images, places, sizes) = (css_list(&images), css_list(&places), css_list(&sizes));
    assert!(images.len() == places.len() && images.len() == sizes.len(), "{game}: a place and a size for each layer");
    let mut picture = None;
    let mut gradients = Vec::new();
    for ((image, place), size) in images.iter().zip(&places).zip(&sizes) {
        let place = css_parts(place);
        let (x, y) = (g39_len(place[0], u, wp), g39_len(place[1], u, hp));
        let size = css_parts(size);
        if let Some(file) = image.strip_prefix("url(").and_then(|i| i.strip_suffix(')')) {
            assert_eq!(size[0], "auto", "{game}: the picture keeps its proportions");
            let (pw, ph) = gold_keeper::sheet::png_size(&std::fs::read(repo(&format!("{set}/{file}"))).unwrap()).expect("a PNG");
            let height = g39_len(size[1], u, hp);
            picture = Some((file.to_string(), (x, x + height * pw as f64 / ph as f64, y, y + height)));
        } else {
            let (bw, bh) = if size == ["auto"] { (wp, hp) } else { (g39_len(size[0], u, wp), g39_len(size[1], u, hp)) };
            let (across, stops) = gradient(image, bw, bh, u).unwrap_or_else(|| panic!("{game}: a layer {image}"));
            gradients.push(((x, x + bw, y, y + bh), across, stops));
        }
    }
    let (file, picture) = picture.unwrap_or_else(|| panic!("{game}: no picture"));
    let mut covers: Vec<Cover> = gradients
        .iter()
        .map(|(rect, across, stops)| Cover {
            rect: *rect,
            alpha: 1.0,
            across: if *across { Some(stops.clone()) } else { None },
            down: if *across { None } else { Some(stops.clone()) },
            colour: stops[0].1,
        })
        .collect();
    // The darker ground of the rows and the two lines of G33 2.5, if the page has it.
    if html.contains("\n.half::before {\n") {
        let get = |p: &str| css_in(html, ".half::before", p, w, h).unwrap_or_else(|| panic!(".half::before: no {p}"));
        let (left, right, top, height) = (g39_len(&get("left"), u, wp), g39_len(&get("right"), u, wp), g39_len(&get("top"), u, hp), g39_len(&get("height"), u, hp));
        let rect = (left, wp - right, top, top + height);
        let (colour, alpha) = rgba(&get("background"));
        assert_eq!(get("mask-composite"), "intersect", "the two masks of the darker ground multiply");
        let masks = css_list(&get("mask-image")).iter().map(|m| gradient(m, rect.1 - rect.0, rect.3 - rect.2, u).expect("a mask")).collect::<Vec<_>>();
        assert!(masks.len() == 2 && masks[0].0 && !masks[1].0, "one mask across and one down");
        covers.push(Cover { rect, alpha, across: Some(masks[0].1.clone()), down: Some(masks[1].1.clone()), colour });
    }
    Scene { file, picture, covers, gradients }
}

/// The parts of each picture that a visitor is to see, as boxes in px of the file (left, top,
/// right, bottom), each read from the picture with the file reading tool (255m.go (1)).
const NAMED_PARTS: [(&str, &str, (f64, f64, f64, f64)); 4] = [
    ("gold-keeper", "the broken stone arch without its topmost stones, from file y 38 down, at the left edge of the round arena", (628.0, 38.0, 828.0, 252.0)),
    ("gold-keeper", "the stone floor with the glowing cracks along its edge", (560.0, 160.0, 965.0, 360.0)),
    ("frontline-swap", "the far blurred ruins with their pillars", (800.0, 185.0, 960.0, 300.0)),
    ("frontline-swap", "the haze under the ruins and the top of the low stone edge in front of them", (760.0, 335.0, 960.0, 375.0)),
];

/// Windows much wider or much higher than those of the tests, where a background may end inside
/// its half if it fades into the ground there (255m.go (1)).
const FAR_WINDOWS: [(f64, f64); 2] = [(5120.0, 1440.0), (1080.0, 1920.0)];

const TOP_GROUND: &str = "at the very top of each half only the ground is left";
const FADES: &str = "each background fades into the ground before it ends";
const EDGES: &str = "each background reaches the four edges of its half";
const NAMED: &str = "the named parts of each picture lie whole inside their half";

/// The limits on the backgrounds of 255m.go (1) that a page breaks with the pictures of a web set,
/// and lines with the numbers found.
fn g39_edge_faults(html: &str, set: &str) -> (Vec<(&'static str, String)>, Vec<String>) {
    let (mut out, mut lines) = (Vec::new(), Vec::new());
    let ground = stop_colour(css_value(css_rule(html, "html, body"), "background"));
    for game in ["gold-keeper", "frontline-swap"] {
        let mut least: Option<(f64, String)> = None;
        for (w, h) in LIGHT_WINDOWS.iter().chain(FAR_WINDOWS.iter()).cloned() {
            let (u, wp, hp) = half_box(html, w, h);
            let s = scene(html, set, game, w, h);
            let p = s.picture;
            let same = |a: (f64, f64, f64, f64)| (a.0 - p.0).abs() < 0.01 && (a.1 - p.1).abs() < 0.01 && (a.2 - p.2).abs() < 0.01 && (a.3 - p.3).abs() < 0.01;
            let full_at_ends = |stops: &[(f64, [f64; 3], f64)], len: f64| stops.iter().all(|s| s.1 == ground.0) && stops[0].0 <= 0.01 && stops[0].2 == 1.0 && stops[stops.len() - 1].0 >= len - 0.01 && stops[stops.len() - 1].2 == 1.0;
            // The top of the half: a layer over the whole half that starts as the ground.
            let top = s.gradients.iter().any(|(r, across, stops)| !across && r.0 <= 0.0 && r.2 <= 0.0 && r.1 >= wp && r.3 >= hp && stops.iter().all(|s| s.1 == ground.0) && cover_at(stops, -r.2) == 1.0);
            if !top {
                out.push((TOP_GROUND, format!("{game} {w}x{h}: no layer of the ground over the top of the half")));
            }
            // The fades of the picture: one across and one down, with its box, the ground at both ends.
            let fade = |across: bool| s.gradients.iter().find(|(r, a, stops)| *a == across && same(*r) && full_at_ends(stops, if across { p.1 - p.0 } else { p.3 - p.2 }));
            let (fa, fd) = (fade(true), fade(false));
            if fa.is_none() || fd.is_none() {
                out.push((FADES, format!("{game} {w}x{h}: fade across {}, fade down {}", fa.is_some(), fd.is_some())));
            }
            // Where the picture shows whole: inside the fades, where they cover nothing.
            let clear = |f: Option<&((f64, f64, f64, f64), bool, Vec<(f64, [f64; 3], f64)>)>, len: f64| -> (f64, f64) {
                match f {
                    Some((_, _, stops)) => {
                        let zero: Vec<f64> = stops.iter().filter(|s| s.2 == 0.0).map(|s| s.0).collect();
                        (zero.iter().cloned().fold(f64::INFINITY, f64::min), len - zero.iter().cloned().fold(f64::NEG_INFINITY, f64::max))
                    }
                    None => (0.0, 0.0),
                }
            };
            let (cl, cr) = clear(fa, p.1 - p.0);
            let (ct, cb) = clear(fd, p.3 - p.2);
            let beyond = [("left", -(p.0 + cl)), ("right", p.1 - cr - wp), ("top", -(p.2 + ct)), ("bottom", p.3 - cb - hp)];
            let far = FAR_WINDOWS.contains(&(w, h));
            for (edge, d) in beyond {
                if !far {
                    if d < 0.0 {
                        out.push((EDGES, format!("{game} {w}x{h}: {:.2} px short of the {edge} edge", -d)));
                    }
                    if least.as_ref().is_none_or(|(l, _)| d < *l) {
                        least = Some((d, format!("{w}x{h} {edge}")));
                    }
                }
            }
            lines.push(format!(
                "{game} {w}x{h}{}: picture {} from {:.1}, {:.1} px, {:.1} x {:.1} px; the whole picture reaches beyond the half by {} px",
                if far { " (no limit on the edges here)" } else { "" },
                s.file,
                p.0,
                p.2,
                p.1 - p.0,
                p.3 - p.2,
                beyond.iter().map(|(e, d)| format!("{e} {d:.1}")).collect::<Vec<_>>().join(", ")
            ));
            // The named parts, in the windows of check 4.
            if CHECK4_WINDOWS.contains(&(w, h)) {
                let (pw, ph) = gold_keeper::sheet::png_size(&std::fs::read(repo(&format!("{set}/{}", s.file))).unwrap()).unwrap();
                let k = (p.1 - p.0) / pw as f64;
                assert!(((p.3 - p.2) / ph as f64 - k).abs() < 1e-9);
                for (g, name, b) in NAMED_PARTS.iter().filter(|(g, _, _)| *g == game) {
                    let r = (p.0 + b.0 * k, p.0 + b.2 * k, p.2 + b.1 * k, p.2 + b.3 * k);
                    if r.0 < 0.0 || r.1 > wp || r.2 < 0.0 || r.3 > hp {
                        out.push((NAMED, format!("{g} {w}x{h} {name}: {:.1} to {:.1} x {:.1} to {:.1} px in a half of {wp:.1} x {hp:.1}", r.0, r.1, r.2, r.3)));
                    }
                    if (w, h) == (1280.0, 720.0) {
                        lines.push(format!("{g} {w}x{h} {name} (file px {} to {} x {} to {}): {:.1} to {:.1} x {:.1} to {:.1} px of the half, {:.2} to {:.2} x {:.2} to {:.2} units", b.0, b.2, b.1, b.3, r.0, r.1, r.2, r.3, r.0 / u, r.1 / u, r.2 / u, r.3 / u));
                    }
                }
            }
        }
        if let Some((d, at)) = least {
            lines.push(format!("{game}: the least that the whole picture reaches beyond an edge: {d:.1} px, at {at}"));
        }
    }
    (out, lines)
}

#[test]
fn g39_f2_each_background_reaches_the_edges_of_its_half_and_fades_into_the_ground() {
    for set in SETS {
        let path = format!("{set}/board.html");
        let html = read(&path);
        let (faults, lines) = g39_edge_faults(&html, set);
        for line in &lines {
            println!("G39 edges {path} {line}");
        }
        assert!(faults.is_empty(), "{path}: {faults:?}");
        // Each limit can fail, on a copy changed for it alone.
        let fade_across = "linear-gradient(to right, #101218, rgba(16, 18, 24, 0) 3%, rgba(16, 18, 24, 0) 97%, #101218)";
        let fade_down = "linear-gradient(#101218, rgba(16, 18, 24, 0) 3%, rgba(16, 18, 24, 0) 97%, #101218)";
        let top = "linear-gradient(#101218, rgba(16, 18, 24, 0) calc(3 * var(--u)))";
        let clear = "linear-gradient(rgba(16, 18, 24, 0), rgba(16, 18, 24, 0))";
        let every = |text: &str, from: &str, to: &str| -> String {
            assert_eq!(text.matches(from).count(), 2, "the place to change stands once in each half: {from:?}");
            text.replace(from, to)
        };
        let cases = [
            // Gold Keeper 2 units to the right: the floor with the cracks leaves its half at the right.
            (changed(&html, "calc(-57.9 * var(--u)) calc(-2.9 * var(--u)), calc(-57.9 * var(--u)) calc(-2.9 * var(--u)), 0 0, calc(-57.9 * var(--u)) calc(-2.9 * var(--u))", "calc(-55.9 * var(--u)) calc(-2.9 * var(--u)), calc(-55.9 * var(--u)) calc(-2.9 * var(--u)), 0 0, calc(-55.9 * var(--u)) calc(-2.9 * var(--u))"), NAMED, "Gold Keeper moved 2 units to the right"),
            // Frontline Swap 5.35 units to the left in a window flatter than 3:2: its right end falls short.
            (changed(&html, "calc(-56.15 * var(--u)) calc(-4 * var(--u)), calc(-56.15 * var(--u)) calc(-4 * var(--u)), 0 0, calc(-56.15 * var(--u)) calc(-4 * var(--u))", "calc(-61.5 * var(--u)) calc(-4 * var(--u)), calc(-61.5 * var(--u)) calc(-4 * var(--u)), 0 0, calc(-61.5 * var(--u)) calc(-4 * var(--u))"), EDGES, "Frontline Swap moved 5.35 units to the left"),
            (every(&every(&html, fade_across, clear), fade_down, clear), FADES, "both pictures without their fades into the ground"),
            (every(&html, top, clear), TOP_GROUND, "both halves without the ground at their top"),
        ];
        for (copy, limit, what) in cases {
            let (faults, _) = g39_edge_faults(&copy, set);
            assert_eq!(broken(&faults), [limit], "{path}: {what} breaks this limit and no other: {faults:?}");
            println!("G39 edges {path}: {what} breaks {limit:?} with {}", faults.iter().map(|f| f.1.as_str()).collect::<Vec<_>>().join("; "));
        }
        println!("G39 edges {path}: both backgrounds reach the four edges of their half in the 10 windows, fade into the ground before they end, leave only the ground at the top of the halves, and hold the named parts whole in the 7 windows of check 4; each of the 4 limits fails on a copy changed for it");
    }
}

// ---- G39 F3: three colours.

/// The colours of the staff page at the commit before G39, rule by rule.
const STAFF_COLOURS: [&str; 12] = [
    "#staff | background: #101218",
    "#staff button | border: 2px solid #4a5064",
    "#staff button | background: #1d2029",
    "#staff button | color: #eef0f6",
    "#staff button.sure | border-color: #ff5a50",
    "#staff button.sure | background: #b42d28",
    "#message | color: #ffc83c",
    "#staff .head | border-bottom: 2px solid #2c3140",
    "#staff .count | color: #96a0b4",
    "#staff .line | border-bottom: 1px solid #22262f",
    "#staff .line .when | color: #96a0b4",
    "#staff .empty | color: #6c7180",
];

/// Every line with a colour in the rules of the staff page, which stand at the end of the style sheet.
fn staff_colours(html: &str) -> Vec<String> {
    let style = style_sheet(html);
    let from = style.find("\n#staff {\n").expect("the staff page") + 1;
    let mut selector = "";
    let mut out = Vec::new();
    for line in style[from..].lines() {
        if let Some(s) = line.strip_suffix(" {") {
            selector = s;
        } else if line.starts_with("  ") && line.contains('#') {
            out.push(format!("{selector} | {}", line.trim().trim_end_matches(';')));
        }
    }
    out
}

/// The limits of G39 F3 and check 2 that a scoreboard page breaks.
fn g39_colour_faults(html: &str) -> (Vec<(&'static str, String)>, Vec<String>) {
    let mut out = Vec::new();
    let mut lines = Vec::new();
    let ground = hex(css_value(css_rule(html, "html, body"), "background"));
    let none = hex(css_value(css_rule(html, ".first .none"), "color"));
    let r = contrast(luminance(none), luminance(ground));
    if r < 4.5 {
        out.push(("board_none has 4.5 to 1 on the ground of the page", format!("{r:.2}")));
    }
    lines.push(format!("board_none on the ground of the page {r:.2}"));
    // The gold moment of the blink: the first step of the keyframes.
    let frames = css_rule(html, "@keyframes blink");
    let step = &frames[..frames.find("\n  50% {").expect("the step at 50%")];
    let value = |p: &str| step.lines().find_map(|l| l.trim().strip_prefix(&format!("{p}: ")).map(|v| v.trim_end_matches(';').to_string())).unwrap();
    let back = value("background");
    let gold = hex(&value("color"));
    let gold_ground = if back.starts_with('#') {
        hex(&back)
    } else {
        out.push(("the ground of a blinking row is not see-through", back.clone()));
        let (c, a) = rgba(&back);
        [0, 1, 2].map(|k| a * c[k] + (1.0 - a) * ground[k])
    };
    // The rank takes the animation of its row only by a rule of its own.
    let rank = if html.contains("\n.blink .rank {\n") && css_value(css_rule(html, ".blink .rank"), "animation") == "inherit" { gold } else { hex(css_value(css_rule(html, ".rank"), "color")) };
    for (what, colour) in [("the gold texts", gold), ("the rank", rank)] {
        let r = contrast(luminance(colour), luminance(gold_ground));
        if r < 4.5 {
            out.push(("a blinking row has 4.5 to 1 on its gold ground", format!("{what} {r:.2}")));
        }
        lines.push(format!("{what} of a blinking row on {back} {r:.2}"));
    }
    if staff_colours(html) != STAFF_COLOURS {
        out.push(("the colours of the staff page stay", format!("{:?}", staff_colours(html))));
    }
    (out, lines)
}

#[test]
fn g39_f3_board_none_and_a_blinking_row_have_4_5_to_1_and_the_staff_page_keeps_its_colours() {
    for set in SETS {
        let path = format!("{set}/board.html");
        let html = read(&path);
        let (faults, lines) = g39_colour_faults(&html);
        assert!(faults.is_empty(), "{path}: {faults:?}");
        assert_eq!(staff_colours(&html).len(), STAFF_COLOURS.len(), "{path}: the 12 colours of the staff page were read");
        // Each limit can fail.
        let cases = [
            ("  line-height: 2.6;\n  color: #96a0b4;", "  line-height: 2.6;\n  color: #6c7180;", "board_none has 4.5 to 1 on the ground of the page"),
            ("background: #534522;", "background: rgba(255, 200, 60, 0.28);", "the ground of a blinking row is not see-through"),
            (".blink .rank {\n  animation: inherit;\n}\n", "", "a blinking row has 4.5 to 1 on its gold ground"),
            ("#staff .empty {\n  color: #6c7180;", "#staff .empty {\n  color: #96a0b4;", "the colours of the staff page stay"),
        ];
        for (from, to, limit) in cases {
            let (faults, _) = g39_colour_faults(&changed(&html, from, to));
            assert_eq!(broken(&faults), [limit], "{path}: {from:?} made {to:?} breaks this limit and no other: {faults:?}");
        }
        println!("G39 F3 {path}: {}; the 12 colours of the staff page as before; each of the 4 limits fails on a copy changed for it", lines.join("; "));
    }
}

// ---- G43 (docs/spec/G43_menu_riot_line.md): the colour and the font size of the Riot Games line
// at the bottom of the menu page, the rule `.notice` of the style sheet. The layer that the script
// text of G41 calls a notice is not read here. Check 1: four limits, read from the text of the
// style sheets; each is shown once to be able to fail.

/// The six windows of G43 F2, each with the least font size of the Riot Games line in px.
const G43_WINDOWS: [(f64, f64, f64); 6] = [(1280.0, 720.0, 15.8), (1920.0, 1080.0, 17.0), (1280.0, 600.0, 13.3), (844.0, 390.0, 8.6), (667.0, 375.0, 8.2), (2560.0, 1080.0, 17.0)];

/// The other four lines of the rule of the Riot Games line at the commit before G43, in order.
const RIOT_LINE_KEPT: [&str; 4] = ["  flex: none;", "  margin: min(1.4vh, 1vw) 0 0;", "  text-align: center;", "  line-height: 1.3;"];

const RIOT_A: &str = "a: the Riot Games line has at least 4.5 to 1 on the ground of the page";
const RIOT_B: &str = "b: the font size of the Riot Games line is at least that of F2 in each of the six windows";
const RIOT_C: &str = "c: the rule of the Riot Games line is the same in both sets";
const RIOT_D: &str = "d: the other four values of the rule of the Riot Games line are those of the commit before";

/// The limits of G43 check 1 that the two menu pages break, as (limit, detail), and the values
/// of each page in one line.
fn riot_line_faults(pages: [(&str, &str); 2]) -> (Vec<(&'static str, String)>, Vec<String>) {
    let mut out = Vec::new();
    let mut lines = Vec::new();
    for (path, html) in pages {
        let rule = css_rule(html, ".notice");
        // The ground is that of the page, read from its style sheet.
        let ground = css_value(css_rule(html, "html, body"), "background");
        let colour = css_value(rule, "color");
        let r = contrast(luminance(hex(colour)), luminance(hex(ground)));
        if r < 4.5 {
            out.push((RIOT_A, format!("{path}: {colour} on {ground}, {r:.2} to 1")));
        }
        let size = css_value(rule, "font-size");
        let mut sizes = Vec::new();
        for (w, h, least) in G43_WINDOWS {
            let px = length(size, w, h);
            // A size that is not a finite number (NaN or infinite) breaks the limit too.
            if !px.is_finite() || px < least {
                out.push((RIOT_B, format!("{path} {w}x{h}: {px:.2} px, at least {least} px")));
            }
            sizes.push(format!("{w}x{h} {px:.2} px (at least {least})"));
        }
        let kept: Vec<&str> = rule.lines().filter(|l| !l.starts_with("  color: ") && !l.starts_with("  font-size: ")).collect();
        if kept != RIOT_LINE_KEPT {
            out.push((RIOT_D, format!("{path}: {kept:?}")));
        }
        lines.push(format!("{path}: {colour} on {ground}, {r:.2} to 1; font size {size}: {}", sizes.join(", ")));
    }
    let (first, second) = (css_rule(pages[0].1, ".notice"), css_rule(pages[1].1, ".notice"));
    if first != second {
        out.push((RIOT_C, format!("{}: {first:?}; {}: {second:?}", pages[0].0, pages[1].0)));
    }
    (out, lines)
}

#[test]
fn g43_the_riot_games_line_has_4_5_to_1_and_the_sizes_of_f2_in_both_sets() {
    let (ko, en) = (read("web/index.html"), read("web_en/index.html"));
    for (path, html) in [("web/index.html", &ko), ("web_en/index.html", &en)] {
        assert_eq!(html.matches("\n.notice {\n").count(), 1, "{path}: one rule .notice, that of the Riot Games line");
        assert_eq!(html.matches("class=\"notice\"").count(), 1, "{path}: one element of that class");
        assert_eq!(html.matches("<p class=\"notice\" lang=\"en\">This game bundle isn't endorsed by Riot Games").count(), 1, "{path}: the element is the Riot Games line");
    }
    // All faults first, so that one run names each limit that the pages break.
    let (faults, lines) = riot_line_faults([("web/index.html", &ko), ("web_en/index.html", &en)]);
    assert!(faults.is_empty(), "the menu pages break the limits {:?}: {faults:#?}", broken(&faults));
    // Each limit can fail: a copy changed in memory breaks it and no other. `changed` asks that
    // the text to be changed stands there, once.
    let both = |from: &str, to: &str| (changed(&ko, from, to), changed(&en, from, to));
    let cases = [
        (both("  color: #b8bdc9;", "  color: #6c7180;"), RIOT_A, "both pages with the old colour #6c7180"),
        (both("  font-size: clamp(8px, min(2.22vh, 1.24vw), 17px);", "  font-size: clamp(8px, min(1.7vh, 0.95vw), 13px);"), RIOT_B, "both pages with the old font size"),
        ((ko.clone(), changed(&en, "  color: #b8bdc9;", "  color: #c8ccd8;")), RIOT_C, "web_en/index.html with the colour #c8ccd8"),
        (both("  line-height: 1.3;\n  color: #b8bdc9;", "  line-height: 1.4;\n  color: #b8bdc9;"), RIOT_D, "both pages with line-height: 1.4"),
        (both("  font-size: clamp(8px, min(2.22vh, 1.24vw), 17px);", "  font-size: NaNpx;"), RIOT_B, "both pages with the font size NaNpx, not a finite number"),
    ];
    let mut shown = Vec::new();
    for ((k, e), limit, what) in &cases {
        let (faults, _) = riot_line_faults([("web/index.html", k), ("web_en/index.html", e)]);
        assert_eq!(broken(&faults), [*limit], "{what}: breaks this limit and no other: {faults:?}");
        shown.push(format!("{what}: {} fault(s), all of limit {}", faults.len(), &limit[..1]));
    }
    println!("G43 the Riot Games line: {}; the rule is the same in both sets; flex, margin, text-align and line-height as before", lines.join("; "));
    println!("G43 each limit fails on a copy changed for it alone: {}", shown.join("; "));
}

// ---- G47 check 4: the ids of the games in the menu and the scoreboard.

/// The ids of the games in `shared/menu_board.js` of a set, in their order.
fn script_game_ids(set: &str) -> Vec<String> {
    read(&format!("{set}/shared/menu_board.js")).lines().filter_map(|l| l.trim_start().strip_prefix("{ id: \"")).map(|r| r[..r.find('"').expect("the end of an id")].to_string()).collect()
}

/// The ids of the games in a page: each `data-game` value, in the style sheet and in the page, and
/// each key of the seeds in the data block.
fn page_game_ids(html: &str, page: &str) -> Vec<String> {
    let mut ids: Vec<String> = html.split("data-game=\"").skip(1).map(|r| r[..r.find('"').expect("the end of a data-game value")].to_string()).collect();
    let (text, _, _) = block(html, page);
    let seeds = text.split_once("\"seeds\": {\n").unwrap_or_else(|| panic!("{page}: the seeds")).1.split_once('}').unwrap().0;
    ids.extend(seeds.lines().map(|l| unquote(l.trim().trim_end_matches(',').split_once(": ").unwrap_or_else(|| panic!("{page}: a seed {l}")).0)));
    ids
}

/// The faults of a page: each id that is no id of the script, and each id of the script that no
/// place of the page has.
fn g47_id_faults(html: &str, page: &str, script: &[String]) -> Vec<String> {
    let ids = page_game_ids(html, page);
    let mut out: Vec<String> = ids.iter().filter(|id| !script.contains(id)).map(|id| format!("{page}: {id:?} is no id of shared/menu_board.js")).collect();
    out.extend(script.iter().filter(|id| !ids.contains(id)).map(|id| format!("{page}: no place has the id {id:?}")));
    out
}

#[test]
fn g47_check4_every_id_of_the_games_in_the_menu_and_the_scoreboard_is_that_of_the_script() {
    for set in SETS {
        let script = script_game_ids(set);
        assert_eq!(script, ["gold-keeper", "frontline-swap"], "{set}/shared/menu_board.js: the ids of the two games");
        // The places of the id of this game (G47 2.7, the second table): on the menu two
        // data-game and the seed, on the scoreboard two in the style sheet, two in the page and
        // the seed. The other game has one more rule in the style sheet of the scoreboard.
        for (page, places, other) in [("index.html", 3, 3), ("board.html", 5, 6)] {
            let path = format!("{set}/{page}");
            let html = read(&path);
            let ids = page_game_ids(&html, &path);
            for (id, want) in [("gold-keeper", places), ("frontline-swap", other)] {
                assert_eq!(ids.iter().filter(|i| *i == id).count(), want, "{path}: the places of the id {id}");
            }
            let faults = g47_id_faults(&html, &path, &script);
            assert!(faults.is_empty(), "{faults:?}");
            println!("G47 check 4 {path}: {} ids, each an id of shared/menu_board.js: {places} of gold-keeper, {other} of frontline-swap", ids.len());
            // A copy with the new folder name in one place fails: in the first data-game, and in the seed.
            for (from, to) in [("data-game=\"gold-keeper\"", "data-game=\"gold-and-gone\""), ("\"gold-keeper\": 1207,", "\"gold-and-gone\": 1207,")] {
                assert_eq!(html.matches(from).count(), if from.starts_with("data-game") { places - 1 } else { 1 }, "{path}: {from}");
                let copy = html.replacen(from, to, 1);
                let found = g47_id_faults(&copy, &path, &script);
                assert_eq!(found, [format!("{path}: \"gold-and-gone\" is no id of shared/menu_board.js")], "{path}: the copy with {to}");
                println!("G47 check 4 {path}, the copy with {to} in one place: {found:?}");
            }
        }
    }
}
