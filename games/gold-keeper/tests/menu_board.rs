//! G13 acceptance check 6 (docs/spec/G13_menu_board.md, section 8) for the menu page
//! `web/index.html`, the scoreboard page `web/board.html` and their shared script: the word files,
//! the data blocks, the game names and seeds (Gold Keeper side), the script, the Riot notice.
//! With G28 (docs/spec/G28_set_name_next_player.md): the words of 2.1, the name of the set on both
//! pages, the line under the heading with its button, and the point of the booth guide. With G33
//! (docs/spec/G33_board_day_totals.md): the words of 2.1 and the scoreboard page of 2.2 to 2.6.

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

/// The word table of the two pages, in the order of the word files: the eight rows of G33 2.1 and
/// the five rows of G28 2.1, with their "Used in" column, and the other 23 rows of G13 section 2.
/// The two new keys of G28 stand right after `menu_top`, the seven new keys of G33 right after
/// `board_best`.
fn spec_table() -> Vec<(String, String, String)> {
    let g13 = table_rows("docs/spec/G13_menu_board.md", "## 2. Words (English)", "## 3.");
    let g28 = table_rows("docs/spec/G28_set_name_next_player.md", "### 2.1 The words", "### 2.2");
    let g33 = table_rows("docs/spec/G33_board_day_totals.md", "### 2.1 The words", "### 2.2");
    assert_eq!(g28.len(), 5, "the five rows of G28 2.1");
    assert_eq!(g33.len(), 8, "the eight rows of G33 2.1");
    let added = |fix: &[(String, String, String)]| -> Vec<(String, String, String)> { fix.iter().filter(|new| g13.iter().all(|old| old.0 != new.0)).cloned().collect() };
    let mut table = Vec::new();
    for row in &g13 {
        table.push(g33.iter().chain(&g28).find(|new| new.0 == row.0).unwrap_or(row).clone());
        if row.0 == "menu_top" {
            table.extend(added(&g28));
        }
        if row.0 == "board_best" {
            table.extend(added(&g33));
        }
    }
    assert_eq!(table.len(), 36, "23 rows of G13, the five of G28 and the eight of G33");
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
    assert_eq!(en.len(), 36, "36 keys");
    for ((k, e), (_, o)) in en.iter().zip(&ko) {
        assert_eq!(placeholders(e), placeholders(o), "{k}: the same placeholders");
    }
    assert_eq!(std::fs::read(repo("page_words/menu_board_words_ko.tsv")).unwrap(), std::fs::read(repo("docs/spec/G13_words_ko.tsv")).unwrap(), "the Korean file is byte-same to docs/spec/");
    let table: Vec<(String, String)> = spec_table().into_iter().map(|(k, e, _)| (k, e)).collect();
    assert_eq!(en, table, "the English file is the tables of G33 2.1, G28 2.1 and G13 section 2");
    println!("check6 words: {} keys, same order and placeholders; Korean file byte-same to docs/spec/G13_words_ko.tsv; English file = G33 2.1, G28 2.1 and G13 section 2", en.len());
}

#[test]
fn check6_data_blocks_agree_with_the_korean_file() {
    let ko = word_rows("page_words/menu_board_words_ko.tsv");
    let table = spec_table();
    for (path, page, title) in PAGES {
        let html = read(path);
        let data = page_data(path);
        assert_eq!(data.page, page, "{path}: the page");
        // The keys the page uses: the "Used in" column of G33 2.1, G28 2.1 and G13 section 2, in
        // the order of the file.
        let used: Vec<String> = table
            .iter()
            .filter(|(_, _, u)| u.contains("both pages") || if page == "menu" { u.contains("menu") } else { u.contains("scoreboard") || u.contains("staff page") })
            .map(|(k, _, _)| k.clone())
            .collect();
        let keys: Vec<String> = data.words.iter().map(|(k, _)| k.clone()).collect();
        assert_eq!(keys, used, "{path}: the keys of G33 2.1, G28 2.1 and G13 section 2 for this page");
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

fn board_layout(html: &str, w: f64, h: f64) -> BoardLayout {
    // The unit, and the parts that go, by the media rules that hold for this window.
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
        if w >= min_w && h <= max_h {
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
    // The font sizes of the texts of the page at the commit before, in units of the window width.
    let old = [(".set", 2.2), (".half h1", 3.6), (".today .label", 1.7), (".first .top", 3.2), (".first .none", 2.0), (".half h2", 1.7), (".best .row", 2.4)];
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
