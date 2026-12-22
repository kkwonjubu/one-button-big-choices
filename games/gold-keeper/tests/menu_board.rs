//! G13 acceptance check 6 (docs/spec/G13_menu_board.md, section 8) for the menu page
//! `web/index.html`, the scoreboard page `web/board.html` and their shared script: the word files,
//! the data blocks, the game names and seeds (Gold Keeper side), the script, the Riot notice.
//! With G28 (docs/spec/G28_set_name_next_player.md): the words of 2.1, the name of the set on both
//! pages, the line under the heading with its button, and the point of the booth guide.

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

/// The word table of the two pages: the five rows of G28 2.1, with their "Used in" column, and the
/// other 24 rows of G13 section 2, in the order of the word files, the two new keys of G28 right
/// after `menu_top`.
fn spec_table() -> Vec<(String, String, String)> {
    let g13 = table_rows("docs/spec/G13_menu_board.md", "## 2. Words (English)", "## 3.");
    let g28 = table_rows("docs/spec/G28_set_name_next_player.md", "### 2.1 The words", "### 2.2");
    assert_eq!(g28.len(), 5, "the five rows of G28 2.1");
    let mut table = Vec::new();
    for row in &g13 {
        table.push(g28.iter().find(|new| new.0 == row.0).unwrap_or(row).clone());
        if row.0 == "menu_top" {
            table.extend(g28.iter().filter(|new| g13.iter().all(|old| old.0 != new.0)).cloned());
        }
    }
    assert_eq!(table.len(), 29, "24 rows of G13 and the five of G28");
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
    assert_eq!(en.len(), 29, "29 keys");
    for ((k, e), (_, o)) in en.iter().zip(&ko) {
        assert_eq!(placeholders(e), placeholders(o), "{k}: the same placeholders");
    }
    assert_eq!(std::fs::read(repo("page_words/menu_board_words_ko.tsv")).unwrap(), std::fs::read(repo("docs/spec/G13_words_ko.tsv")).unwrap(), "the Korean file is byte-same to docs/spec/");
    let table: Vec<(String, String)> = spec_table().into_iter().map(|(k, e, _)| (k, e)).collect();
    assert_eq!(en, table, "the English file is the table of G28 2.1 and G13 section 2");
    println!("check6 words: {} keys, same order and placeholders; Korean file byte-same to docs/spec/G13_words_ko.tsv; English file = G28 2.1 and G13 section 2", en.len());
}

#[test]
fn check6_data_blocks_agree_with_the_korean_file() {
    let ko = word_rows("page_words/menu_board_words_ko.tsv");
    let table = spec_table();
    for (path, page, title) in PAGES {
        let html = read(path);
        let data = page_data(path);
        assert_eq!(data.page, page, "{path}: the page");
        // The keys the page uses: the "Used in" column of G28 2.1 and G13 section 2, in the order
        // of the file.
        let used: Vec<String> = table
            .iter()
            .filter(|(_, _, u)| u.contains("both pages") || if page == "menu" { u.contains("menu") } else { u.contains("scoreboard") || u.contains("staff page") })
            .map(|(k, _, _)| k.clone())
            .collect();
        let keys: Vec<String> = data.words.iter().map(|(k, _)| k.clone()).collect();
        assert_eq!(keys, used, "{path}: the keys of G28 2.1 and G13 section 2 for this page");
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
