//! G12 acceptance checks 1 to 4 (docs/spec/G12_web_shell.md, section 8) for Gold Keeper and the
//! shared folder: the page word files, the file list of the page, the files of `web/shared/`, the
//! ready signal; and the idle count of the booth held until the ready signal. With G41
//! (docs/spec/G41_missing_script.md): the script text of the four pages that looks after their main
//! script (F1), and the three scripts whose help screen stays (F2).

use std::path::{Path, PathBuf};

use gold_keeper::web::asset_files;
use gold_keeper::web::booth::{micros, Booth, IDLE_MICROS};
use gold_keeper::web::shell::{drawn, page_files, Drawn, ReadySignal};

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

/// The placeholders of a text, as `{name}`, in order.
fn placeholders(text: &str) -> Vec<String> {
    text.split('{').skip(1).map(|p| format!("{{{}}}", &p[..p.find('}').expect("a closing brace")])).collect()
}

/// The data block of a page, read from the fixed form the pages write it in.
#[derive(Debug, Default)]
struct PageData {
    wasm: String,
    cover: String,
    files: Vec<String>,
    words: Vec<(String, String)>,
}

fn unquote(s: &str) -> String {
    let inner = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or_else(|| panic!("a quoted string: {s}"));
    assert!(!inner.contains('"') && !inner.contains('\\'), "a plain string: {s}");
    inner.to_string()
}

fn page_data(page: &str) -> PageData {
    let html = read(&format!("web/{page}/index.html"));
    let open = "<script type=\"application/json\" id=\"page-data\">";
    assert_eq!(html.matches(open).count(), 1, "{page}: one data block");
    let start = html.find(open).unwrap() + open.len();
    let block = &html[start..start + html[start..].find("</script>").unwrap()];
    let mut data = PageData::default();
    let mut part = "";
    for line in block.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match line {
            "{" => {}
            "\"files\": [" => part = "files",
            "\"words\": {" => part = "words",
            "]," | "]" | "}," | "}" => part = "",
            _ => {
                let line = line.strip_suffix(',').unwrap_or(line);
                if part == "files" {
                    data.files.push(unquote(line));
                    continue;
                }
                let (k, v) = line.split_once(": ").unwrap_or_else(|| panic!("{page}: {line}"));
                let (k, v) = (unquote(k), unquote(v));
                match (part, k.as_str()) {
                    ("words", _) => data.words.push((k, v)),
                    ("", "wasm") => data.wasm = v,
                    ("", "cover") => data.cover = v,
                    _ => panic!("{page}: an unknown line {line}"),
                }
            }
        }
    }
    data
}

fn files_under(dir: &Path, base: &Path, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            files_under(&p, base, out);
        } else {
            out.push(p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/"));
        }
    }
}

#[test]
fn check1_page_word_files_and_the_words_of_both_pages() {
    let en = word_rows("page_words/words_en.tsv");
    let ko = word_rows("page_words/words_ko.tsv");
    let keys = |rows: &[(String, String)]| rows.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>();
    assert_eq!(keys(&en), keys(&ko), "the same keys in the same order");
    for ((k, e), (_, o)) in en.iter().zip(&ko) {
        assert_eq!(placeholders(e), placeholders(o), "{k}: the same placeholders");
    }
    assert_eq!(std::fs::read(repo("page_words/words_ko.tsv")).unwrap(), std::fs::read(repo("docs/spec/G12_words_ko.tsv")).unwrap(), "the Korean file is byte-same to docs/spec/");
    // The English file is the table of section 7.
    let spec = read("docs/spec/G12_web_shell.md");
    let table: Vec<(String, String)> = spec
        .lines()
        .filter(|l| l.starts_with("| cover_"))
        .map(|l| {
            let cells: Vec<&str> = l.trim_matches('|').split(" | ").map(str::trim).collect();
            (cells[0].to_string(), cells[1].to_string())
        })
        .collect();
    assert_eq!(en, table, "the English file is the table of section 7");
    for page in ["gold-and-gone", "frontline-swap"] {
        assert_eq!(page_data(page).words, ko, "{page}: the words of the data block are the Korean file");
    }
    println!("check1: {} keys, same order and placeholders; Korean file byte-same to docs/spec/G12_words_ko.tsv; English file = section 7; the words in both pages = the Korean file", en.len());
}

#[test]
fn check2_file_list_of_the_page() {
    let data = page_data("gold-and-gone");
    assert_eq!(data.wasm, "gold_and_gone.wasm");
    assert_eq!(data.cover, "assets/cover.jpg", "the cover picture of G18 section 4");
    let wanted: Vec<String> = page_files();
    assert_eq!(data.files, wanted, "the list is the files the game asks for, in its order");
    // The files the game loads: every material of `asset_files` but the license texts.
    let mut loads: Vec<String> = asset_files().into_iter().map(|(a, _)| format!("assets/{a}")).filter(|a| !a.contains("/LICENSE_")).collect();
    loads.sort();
    let mut listed = data.files.clone();
    listed.sort();
    assert_eq!(listed, loads, "the list is what the game loads");
    let base = repo("web/gold-and-gone");
    let mut found = Vec::new();
    files_under(&base.join("assets"), &base, &mut found);
    found.retain(|f| !f.rsplit('/').next().unwrap().starts_with("LICENSE") && *f != data.cover);
    found.sort();
    assert_eq!(listed, found, "the list is the folder without the license texts and the cover picture");
    println!("check2: web/gold-and-gone/index.html lists {} files (+ the .wasm: total {}), = the game's loads = assets/ without license texts", data.files.len(), data.files.len() + 1);
}

const SHARED: [&str; 6] = ["shell.js", "gl.js", "audio.js", "sound_wake.js", "local_store.js", "booth.js"];

#[test]
fn check3_shared_folder() {
    let base = repo("web/shared");
    let names: Vec<String> = std::fs::read_dir(&base).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    for f in SHARED {
        assert!(names.iter().any(|n| n == f), "{f} in web/shared/");
    }
    for n in &names {
        let bytes = std::fs::read(base.join(n)).unwrap();
        assert!(bytes.is_ascii(), "{n} is ASCII");
    }
    for page in ["gold-and-gone", "frontline-swap"] {
        let mut found = Vec::new();
        files_under(&repo(&format!("web/{page}")), &repo("web"), &mut found);
        assert!(found.iter().all(|f| !f.ends_with(".js")), "no .js in web/{page}/");
    }
    let rows: Vec<String> = read("docs/third-party.tsv").lines().skip(1).map(|l| l.split('\t').next().unwrap().to_string()).collect();
    assert_eq!(rows, ["web/shared/gl.js", "web/shared/audio.js", "web/licenses-rust-std.html", "web_en/licenses-rust-std.html"], "the two loader rows and the two rows of the Rust standard library notices");
    // The shell holds no on-screen words, no game names and no file list.
    let shell = read("web/shared/shell.js");
    for (key, text) in word_rows("page_words/words_en.tsv") {
        if placeholders(&text).is_empty() {
            assert!(!shell.contains(&text), "{key} is not in the shell");
        }
    }
    for name in ["gold", "Gold", "frontline", "Frontline", ".wasm\"", "assets/"] {
        assert!(!shell.contains(name), "{name} is not in the shell");
    }
    // The data block and the script text of G41 F1 are the only script text. That script text
    // does the work of the short handler of G12 section 2, so no script element has a handler.
    for (page, id) in [("gold-and-gone", "gold-keeper"), ("frontline-swap", "frontline-swap")] {
        let html = read(&format!("web/{page}/index.html"));
        assert_eq!(html.matches("<script").count(), 2 + SHARED.len(), "{page}: the data block, the script text of G41 F1 and the six files");
        assert_eq!(html.matches("<script>\n").count(), 1, "{page}: one script text");
        assert!(html.contains("\n<script>\n(function () {\n  \"use strict\";\n  // G41 F1: this page looks after its main script") && html.contains(&format!("\n  var KEY = \"booth.v1.reopens.{id}\";\n")), "{page}: the script text is that of G41 F1");
        for f in SHARED {
            let tag = format!("<script src=\"../shared/{f}\"");
            let at = html.find(&tag).unwrap_or_else(|| panic!("{page}: {tag}"));
            let rest = &html[at..];
            let end = rest.find("</script>").unwrap();
            assert!(rest[..end].ends_with('>') && rest[..end].matches('>').count() == 1, "{page}: no script text in {f}");
            assert!(!rest[..end].contains("onerror="), "{page}: no handler in the element of {f}");
        }
    }
    println!("check3: web/shared/ holds {:?} (all ASCII); no .js in the game folders; third-party rows {rows:?} (byte checks against the crates: web.rs check5 and Frontline Swap scores.rs check6); no words or game names in the shell", names);
}

#[test]
fn check4_ready_signal_once_after_materials_and_the_first_full_frame() {
    const ALL: [Drawn; 4] = [Drawn::Loading, Drawn::Preview, Drawn::Upright, Drawn::Other];
    // The preview, or the upright screen in its place (team decision), each gives it once.
    for first in [Drawn::Preview, Drawn::Upright] {
        let mut ready = ReadySignal::new();
        assert!(!ready.after_frame(false, Drawn::Loading), "not while loading");
        assert!(!ready.after_frame(false, first), "not before all materials");
        assert!(!ready.after_frame(true, Drawn::Loading), "not on the loading words");
        assert!(!ready.after_frame(true, Drawn::Other), "not on another screen");
        assert!(!ready.sent());
        assert!(ready.after_frame(true, first), "at the first {first:?} frame with all materials");
        assert!(ready.sent());
        for d in ALL {
            assert!(!ready.after_frame(true, d) && !ready.after_frame(false, d), "once only");
        }
    }
    assert_eq!(drawn(true, true), Drawn::Upright, "the upright screen is drawn in place of the preview");
    assert_eq!(drawn(false, true), Drawn::Preview);
    assert_eq!(drawn(false, false), Drawn::Other);
    println!("check4: the ready signal comes once, at the first frame with all materials that drew the preview or the upright screen in its place");
}

#[test]
fn idle_count_held_until_the_ready_signal_and_under_a_help_screen() {
    let mut booth = Booth::on();
    booth.hold(true);
    for _ in 0..40 {
        assert!(!booth.frame(micros(1.0), true, false), "no idle return while held");
    }
    assert_eq!(booth.idle_micros(), 0);
    // The answer says no help screen stays: the count starts from 0.
    booth.hold(false);
    let mut t = 0;
    while !booth.frame(micros(0.1), true, false) {
        t += micros(0.1);
        assert!(t < IDLE_MICROS, "leaves at 20 s");
    }
    assert_eq!(t + micros(0.1), IDLE_MICROS, "20 s from the ready signal");
    // The answer says a help screen stays: no count.
    let mut held = Booth::on();
    held.hold(true);
    for _ in 0..100 {
        assert!(!held.frame(micros(1.0), true, false));
    }
    assert!(held.take().is_empty(), "nothing to do");
    println!("booth: idle held at 0 before the ready signal and under a help screen; 20 s from the ready signal otherwise");
}

#[test]
fn g30_shell_takes_the_place_of_the_nine_sound_functions() {
    let shell = read("web/shared/shell.js");
    let audio = read("web/shared/audio.js");
    // The nine functions the engine's sound file hands to the game.
    let engine: Vec<&str> = audio
        .lines()
        .filter_map(|l| l.trim().strip_prefix("importObject.env."))
        .map(|l| l.split(' ').next().unwrap())
        .collect();
    assert_eq!(engine.len(), 9, "nine sound functions in audio.js: {engine:?}");
    let table = shell.split_once("var SOUND_FUNCTIONS = {").unwrap().1.split_once("};").unwrap().0;
    for name in &engine {
        assert_eq!(table.matches(&format!("{name}: ")).count(), 1, "{name} in the shell's table");
    }
    assert_eq!(table.lines().filter(|l| l.contains(':')).count(), 9, "only the nine in the table");
    let plugin = shell.split_once("function plugin(importObject) {").unwrap().1.split_once("\n  }\n").unwrap().0;
    assert!(plugin.contains("env[name] = SOUND_FUNCTIONS[name];"), "the plugin puts them in place");
    // No console errors from the shell (G30 2.2 and check 5), and no function of the browser replaced.
    assert!(!shell.contains("console.error"), "no console.error in the shell");
    for global in ["window.fetch =", "AudioContext.prototype", "console.log =", "console.error ="] {
        assert!(!shell.contains(global), "{global} is not replaced");
    }
    // The times: 5 s over all sounds, the late line 1 to 5 s after its turn.
    let ms = |name: &str| -> u32 {
        let v = shell.split_once(&format!("var {name} = ")).unwrap().1.split_once(';').unwrap().0;
        v.parse().unwrap()
    };
    assert_eq!(ms("SOUND_WAIT_MS"), 5000);
    let late = ms("SOUND_LATE_MS");
    assert!((1000..=5000).contains(&late), "late line after {late} ms");
    println!("G30 2.2: the shell's table holds the nine sound functions of audio.js ({}), put in place by its plugin; no console.error; wait 5000 ms over all sounds, late line {late} ms after its turn", engine.join(", "));
}

// ---- G41 (docs/spec/G41_missing_script.md): the four pages look after their main script (F1),
// and a game page without gl.js, local_store.js or booth.js keeps its help screen (F2). The
// repository has no tool that runs JavaScript: these tests read the text of the pages and of the
// shell file, and the team checks in a browser what the pages do.

/// The four pages of G41 F1: the page in its web set, the address of its main script, and the name
/// in the key of its number.
const G41_PAGES: [(&str, &str, &str); 4] = [
    ("index.html", "shared/menu_board.js", "menu"),
    ("board.html", "shared/menu_board.js", "board"),
    ("gold-and-gone/index.html", "../shared/shell.js", "gold-keeper"),
    ("frontline-swap/index.html", "../shared/shell.js", "frontline-swap"),
];

const DATA_OPEN: &str = "<script type=\"application/json\" id=\"page-data\">";

const R_ORDER: &str = "the data block, the script text and the line of the main script stand one right after the other";
const R_LANGS: &str = "the script text is byte-same in both languages";
const R_KEY: &str = "the number is kept in the session storage under booth.v1.reopens. and the name of the page; no other key, nothing in the local storage";
const R_MAIN: &str = "the script text watches the main script of the line after it, and its load at the document ends the notice";
const R_LATE: &str = "the notice comes when the browser says that the main script did not load, and 30 s after the script text ran without either";
const R_TIMES: &str = "30 s to the notice, 10 s for the whole file of an ask, 10 s from the end of an ask that was not good to the next";
const R_FIRST: &str = "the first ask comes at once for the number 0, and 10 s after the notice for 1 or 2";
const R_LOADS: &str = "at most 3 loads by itself; a value that is not a whole number from 0 to 3 counts as 0";
const R_TRY: &str = "the try of the storage writes 3 and reads it back, then puts back what was there and reads that back";
const R_GOOD: &str = "an ask is a request for the main script past the cache, good only for an answer 200 whose whole file has come";
const R_ASK_FIRST: &str = "the page loads itself only after a good ask: by itself, or at once after a press";
const R_READ_BACK: &str = "the new number is written and read back just before the page loads itself";
const R_WORDS: &str = "the script text is ASCII, holds no screen word and takes its words from the data block of its page";
const R_LOOK: &str = "on the menu and the scoreboard the notice covers the page in its ground colour, with words of at least 20 px and a button of at least 48 px; on a game page the words and the button of the help screen on the cover; the button has the keyboard";
const R_SAFE: &str = "every handler and every timer of the script text is wrapped, so that an error in it stops nothing of the page";
const R_KEEP: &str = "while the notice is up its button keeps the keyboard: Tab does not move it, a mouse press on the notice does not take it, and it comes back after any other script of the page has run or given it elsewhere; not while the main script runs, and not once it came";
const R_CAME: &str = "when the main script comes after all, the notice goes, the 30 s timer, the next ask and both kinds of ask under way end, and the key of the page is removed if it is there; the page is not loaded again";
const R_PRESS: &str = "a press does nothing while the ask of a press is under way";
const R_NOTICE: &str = "when the notice comes, once, the state becomes notice and the notice is shown";
const R_PLAN: &str = "the next ask is planned with a timer";

// The lines of the script text that the rules read, letter for letter.
const IS_MAIN: &str = "    return !!t && t.tagName === \"SCRIPT\" && t.getAttribute(\"src\") === MAIN;\n";
const LOAD_START: &str = "  document.addEventListener(\"load\", safe(function (e) {\n    if (isMain(e)) {\n      came();\n";
const LOAD_KEEP: &str = "      came();\n    } else {\n      keep();\n    }\n  }), true);\n";
const KEEP_FN: &str = "  function keep() {\n    var running = document.currentScript;\n    if (running && running.getAttribute(\"src\") === MAIN) {\n      return;\n    }\n    if (state === \"notice\" && button && document.activeElement !== button) {\n      button.focus();\n    }\n  }\n";
const KEYDOWN_START: &str = "  document.addEventListener(\"keydown\", ";
const TAB_BODY: &str = "    if (state === \"notice\" && button && (e.key === \"Tab\" || e.keyCode === 9)) {\n      e.preventDefault();\n    }\n";
const MOUSE_DOWN: &str = "    place.addEventListener(\"mousedown\", safe(function (e) {\n      if (state === \"notice\" && e.target !== button) {\n        e.preventDefault();\n      }\n    }));\n";
const FOCUS_IN: &str = "  document.addEventListener(\"focusin\", safe(keep), true);\n";
const CAME_FN: &str = "  function came() {\n    if (state === \"came\" || leaving) {\n      return;\n    }\n    state = \"came\";\n    clearTimeout(late);\n    clearTimeout(next);\n    if (asking) {\n      asking.abort();\n      asking = null;\n    }\n    if (pressing) {\n      pressing.abort();\n      pressing = null;\n    }\n    safe(hide)();\n    try {\n      var s = window.sessionStorage;\n      if (s.getItem(KEY) !== null) {\n        s.removeItem(KEY);\n      }\n    } catch (x) {\n";
const HIDE_FN: &str = "  function hide() {\n    made.forEach(function (n) {\n      if (n.parentNode) {\n        n.parentNode.removeChild(n);\n      }\n    });\n    made = [];\n    button = null;\n  }\n";
const ASK_ABORT: &str = "      abort: function () {\n        if (!over) {\n          over = true;\n          clearTimeout(timer);\n          if (ctl) {\n            ctl.abort();\n          }\n        }\n      }\n";
const PRESS_GUARD: &str = "    if (pressing || leaving || state !== \"notice\") {\n      return;\n    }\n    pressing = ask(";
const NOTICE_HEAD: &str = "  function notice() {\n    if (state !== \"wait\") {\n      return;\n    }\n    state = \"notice\";\n    clearTimeout(late);\n    safe(show)();\n";
const PLAN_FN: &str = "  function plan(ms) {\n    next = setTimeout(safe(autoAsk), ms);\n  }\n";
const ASK_TIMER: &str = "    var timer = setTimeout(safe(function () {\n      end(false);\n    }), ASK_MS);\n";
const ASK_END: &str = "    function end(ok) {\n      if (over) {\n        return;\n      }\n      over = true;\n      clearTimeout(timer);\n      if (ctl && !ok) {\n        ctl.abort();\n      }\n      done(ok);\n    }\n";
const ASK_CATCH: &str = "    } catch (x) {\n      setTimeout(safe(function () {\n        end(false);\n      }), 0);\n    }\n";
const ADD_FN: &str = "  function add(parent, tag, text) {\n    var n = document.createElement(tag);\n    n.textContent = text;\n    parent.appendChild(n);\n    made.push(n);\n    return n;\n  }\n";
const ERROR_LISTENER: &str = "  document.addEventListener(\"error\", safe(function (e) {\n    if (isMain(e)) {\n      notice();\n    }\n  }), true);\n";
const LATE_TIMER: &str = "  late = setTimeout(safe(notice), LATE_MS);\n";
const FIRST_PLAN: &str = "      plan(number === 0 ? 0 : AGAIN_MS);\n";
const AUTO: &str = "      auto = number < LOADS && storageWorks(raw);\n";
const NUMBER_OF: &str = "    return raw !== null && /^[0-3]$/.test(raw) ? Number(raw) : 0;\n";
const STORAGE_TRY: &str = "    var s = window.sessionStorage;\n    s.setItem(KEY, \"3\");\n    if (s.getItem(KEY) !== \"3\") {\n      return false;\n    }\n    if (raw === null) {\n      s.removeItem(KEY);\n    } else {\n      s.setItem(KEY, raw);\n    }\n    return s.getItem(KEY) === raw;\n";
const ASK_OPTS: &str = "      var opts = { cache: \"no-store\" };\n";
const ASK_FETCH: &str = "      fetch(MAIN, opts).then(function (r) {\n        if (r.status !== 200) {\n          end(false);\n          return null;\n        }\n        return r.arrayBuffer().then(function () {\n          end(true);\n        });\n      }).then(null, safe(function () {\n        end(false);\n      }));\n";
const PRESS_ASK: &str = "    pressing = ask(function (ok) {\n      pressing = null;\n      if (ok && state === \"notice\") {\n        reload();\n      }\n    });\n";
const AUTO_ASK: &str = "    asking = ask(function (ok) {\n      asking = null;\n      if (!auto || state !== \"notice\" || leaving) {\n        return;\n      }\n      if (ok) {\n        loadByItself();\n      } else {\n        plan(AGAIN_MS);\n      }\n    });\n";
const RELOAD: &str = "  function reload() {\n    if (leaving) {\n      return;\n    }\n    leaving = true;\n    clearTimeout(next);\n    window.location.reload();\n  }\n";
const LOAD_BY_ITSELF: &str = "  function loadByItself() {\n    var n = String(number + 1);\n    try {\n      var s = window.sessionStorage;\n      s.setItem(KEY, n);\n      if (s.getItem(KEY) !== n) {\n        auto = false;\n        return;\n      }\n    } catch (x) {\n      auto = false;\n      return;\n    }\n    reload();\n  }\n";
const WORDS_LINE: &str = "    var words = JSON.parse(document.getElementById(\"page-data\").textContent).words;\n";
const COVER_WORDS: &str = "      place.textContent = \"\";\n      add(place, \"h2\", words.cover_noopen);\n      add(place, \"p\", words.cover_help);\n      button = add(place, \"button\", words.cover_reload);\n";
const LAYER_START: &str = "      place.style.cssText = \"";
const LAYER_MUST: [&str; 3] = ["position: fixed; left: 0; top: 0; right: 0; bottom: 0;", "align-items: center; justify-content: center;", "background-color: inherit;"];
const LATE_WORDS_START: &str = "      add(place, \"p\", words.page_late).style.cssText = \"";
const BUTTON_START: &str = "      button.style.cssText = \"";
const BUTTON_KEYS: &str = "    button.type = \"button\";\n    button.addEventListener(\"click\", safe(press));\n";
const BUTTON_FOCUS: &str = "\n    button.focus();\n";

/// The script text of G41 F1 in a page: the lines between the one line `<script>` and the next
/// line `</script>`, with a newline after each, and the indexes of these two lines.
fn g41_text(html: &str) -> Option<(String, usize, usize)> {
    let lines: Vec<&str> = html.lines().collect();
    let open = lines.iter().position(|l| *l == "<script>")?;
    let close = open + lines[open..].iter().position(|l| *l == "</script>")?;
    Some((lines[open + 1..close].iter().map(|l| format!("{l}\n")).collect(), open, close))
}

/// The calls `call` in a text that are not the method of something else.
fn calls(text: &str, call: &str) -> usize {
    text.match_indices(call).filter(|(at, _)| !text[..*at].ends_with(|c: char| c == '.' || c.is_ascii_alphanumeric())).count()
}

/// Each of these lines stands in the text once; otherwise a fault of the rule.
fn need(out: &mut Vec<(&'static str, String)>, text: &str, rule: &'static str, lines: &[&str]) {
    for l in lines {
        let n = text.matches(l).count();
        if n != 1 {
            out.push((rule, format!("{n} times {l:?}")));
        }
    }
}

/// A size in px of a property in the style line of the script text that begins with `start`.
fn px_in(text: &str, start: &str, property: &str) -> Option<f64> {
    let line = text.lines().find(|l| l.starts_with(start))?;
    let v = line.split(&format!(" {property}: ")).nth(1).or_else(|| line.split(&format!("\"{property}: ")).nth(1))?;
    v[..v.find("px")?].parse().ok()
}

/// The rules of G41 F1 that a page breaks, as (rule, detail): `ko` and `en` are the page in the two
/// web sets.
fn g41_faults(main: &str, name: &str, ko: &str, en: &str) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = Vec::new();
    let (Some((text, open, close)), Some((text_en, _, _))) = (g41_text(ko), g41_text(en)) else {
        out.push((R_ORDER, "no script text".to_string()));
        return out;
    };
    let lines: Vec<&str> = ko.lines().collect();
    let data_end = lines.iter().position(|l| *l == DATA_OPEN).and_then(|f| lines[f..].iter().position(|l| *l == "</script>").map(|p| f + p));
    let main_line = format!("<script src=\"{main}\"></script>");
    if data_end.map(|e| e + 1) != Some(open) || lines.get(close + 1).copied() != Some(main_line.as_str()) {
        out.push((R_ORDER, format!("the data block ends on line {:?}, the script text runs from line {} to line {}, then {:?}", data_end.map(|e| e + 1), open + 1, close + 1, lines.get(close + 1))));
    }
    if text != text_en {
        out.push((R_LANGS, "the script texts of the two languages differ".to_string()));
    }
    // The key.
    let key = format!("  var KEY = \"booth.v1.reopens.{name}\";\n");
    let items = text.matches("Item(").count();
    if text.matches(key.as_str()).count() != 1 || text.matches("booth.v1.").count() != 1 || items == 0 || text.matches("Item(KEY").count() != items || text.contains("localStorage") {
        out.push((R_KEY, format!("{key:?} once, {items} storage calls, {} of them with KEY", text.matches("Item(KEY").count())));
    }
    need(&mut out, &text, R_MAIN, &[format!("  var MAIN = \"{main}\";\n").as_str(), IS_MAIN, LOAD_START]);
    need(&mut out, &text, R_LATE, &[LATE_TIMER, ERROR_LISTENER]);
    need(&mut out, &text, R_TIMES, &["  var LATE_MS = 30000;\n", "  var ASK_MS = 10000;\n", "  var AGAIN_MS = 10000;\n", ASK_TIMER]);
    // G41 256m.go (2): what the notice, a press, the plan of the next ask and the late main script do.
    need(&mut out, &text, R_NOTICE, &[NOTICE_HEAD]);
    need(&mut out, &text, R_PLAN, &[PLAN_FN]);
    need(&mut out, &text, R_PRESS, &[PRESS_GUARD]);
    need(&mut out, &text, R_CAME, &[CAME_FN, HIDE_FN, ASK_ABORT]);
    // G41 256m.go (1): the button keeps the keyboard, also after gl.js gave it to the canvas.
    need(&mut out, &text, R_KEEP, &[KEEP_FN, LOAD_KEEP, KEYDOWN_START, TAB_BODY, MOUSE_DOWN, FOCUS_IN]);
    need(&mut out, &text, R_FIRST, &[FIRST_PLAN]);
    need(&mut out, &text, R_LOADS, &["  var LOADS = 3;\n", AUTO, NUMBER_OF]);
    need(&mut out, &text, R_TRY, &[STORAGE_TRY]);
    need(&mut out, &text, R_GOOD, &[ASK_OPTS, ASK_FETCH, ASK_END, ASK_CATCH]);
    if text.matches("fetch(").count() != 1 {
        out.push((R_GOOD, format!("{} requests in the text", text.matches("fetch(").count())));
    }
    // The page loads itself in one place, called after a good ask of its own or of a press.
    need(&mut out, &text, R_ASK_FIRST, &[PRESS_ASK, AUTO_ASK, RELOAD]);
    let (reloads, by_itself, location) = (calls(&text, "reload();"), calls(&text, "loadByItself();"), text.matches("location.").count());
    if (reloads, by_itself, location) != (2, 1, 1) {
        out.push((R_ASK_FIRST, format!("{reloads} calls of reload, {by_itself} of loadByItself, {location} uses of location")));
    }
    need(&mut out, &text, R_READ_BACK, &[LOAD_BY_ITSELF]);
    // The words.
    if !text.is_ascii() {
        out.push((R_WORDS, "not ASCII".to_string()));
    }
    for file in ["page_words/menu_board_words_en.tsv", "page_words/menu_board_words_ko.tsv", "page_words/words_en.tsv", "page_words/words_ko.tsv"] {
        for (k, t) in word_rows(file) {
            if placeholders(&t).is_empty() && text.contains(&t) {
                out.push((R_WORDS, format!("the word {k} of {file}")));
            }
        }
    }
    need(&mut out, &text, R_WORDS, &[WORDS_LINE]);
    let block = data_end.map(|e| lines[..e].join("\n")).unwrap_or_default();
    let block = &block[block.find(DATA_OPEN).unwrap_or(0)..];
    let keys: &[&str] = if main.ends_with("shell.js") { &["cover_noopen", "cover_help", "cover_reload"] } else { &["page_late", "page_reload"] };
    for k in keys {
        if !text.contains(&format!("words.{k}")) || !block.contains(&format!("\n\"{k}\": \"")) {
            out.push((R_WORDS, format!("the word {k} in the script text and in the data block")));
        }
    }
    // The look of the notice.
    need(&mut out, &text, R_LOOK, &[COVER_WORDS, BUTTON_KEYS, BUTTON_FOCUS, ADD_FN]);
    let layer = text.lines().find(|l| l.starts_with(LAYER_START)).unwrap_or("");
    if LAYER_MUST.iter().any(|m| !layer.contains(m)) {
        out.push((R_LOOK, format!("the layer: {layer:?}")));
    }
    let (size, height) = (px_in(&text, LATE_WORDS_START, "font-size"), px_in(&text, BUTTON_START, "min-height"));
    if !size.is_some_and(|s| s >= 20.0) || !height.is_some_and(|h| h >= 48.0) {
        out.push((R_LOOK, format!("words {size:?} px, button {height:?} px")));
    }
    // Every handler and every timer through `safe`.
    let listeners = text.match_indices("addEventListener(\"").filter(|(at, m)| {
        let rest = &text[at + m.len()..];
        rest.find('"').is_some_and(|q| rest[q..].starts_with("\", safe("))
    });
    let (wrapped, all) = (listeners.count(), text.matches("addEventListener(").count());
    let (timers, safe_timers) = (text.matches("setTimeout(").count(), text.matches("setTimeout(safe(").count());
    if wrapped != all || timers != safe_timers || !text.contains("  function safe(f) {\n    return function (e) {\n      try {\n        f(e);\n      } catch (x) {\n") {
        out.push((R_SAFE, format!("{wrapped} of {all} handlers and {safe_timers} of {timers} timers through safe")));
    }
    out
}

/// The limits that some faults break, each once, without their details.
fn broken(faults: &[(&'static str, String)]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = faults.iter().map(|(rule, _)| *rule).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// A copy of a text changed in one place, for a check that must then fail. The place stands there once.
fn changed(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "the place to change stands once: {from:?}");
    text.replacen(from, to, 1)
}

/// The test of G41 F1 for one page, in both web sets.
fn g41_page(page: &str) {
    let (_, main, name) = G41_PAGES.iter().find(|(p, _, _)| *p == page).copied().unwrap();
    let (ko, en) = (read(&format!("web/{page}")), read(&format!("web_en/{page}")));
    // What the test is about is there: one line of the main script in each set (R_ORDER then asks
    // for it without a handler).
    let main_line = format!("<script src=\"{main}\"></script>");
    let start = format!("<script src=\"{main}\"");
    assert!(ko.lines().filter(|l| l.starts_with(&start)).count() == 1 && en.lines().filter(|l| l.starts_with(&start)).count() == 1, "{page}: one line of the main script");
    let faults = g41_faults(main, name, &ko, &en);
    assert!(faults.is_empty(), "{page}: {faults:?}");
    let (text, open, _) = g41_text(&ko).unwrap();
    println!("G41 F1 {page}: the script text stands on lines {} to {} between the data block and {main_line}, {} lines, byte-same in both sets; key booth.v1.reopens.{name}; 30 s, 10 s, 10 s, 3 loads; no rule of F1 that the text shows is broken", open + 1, open + text.lines().count() + 2, text.lines().count());
}

#[test]
fn g41_f1_the_menu_page_looks_after_its_main_script() {
    g41_page("index.html");
}

#[test]
fn g41_f1_the_scoreboard_page_looks_after_its_main_script() {
    g41_page("board.html");
}

#[test]
fn g41_f1_the_gold_keeper_page_looks_after_its_shell_file() {
    g41_page("gold-and-gone/index.html");
}

#[test]
fn g41_f1_the_frontline_swap_page_looks_after_its_shell_file() {
    g41_page("frontline-swap/index.html");
}

#[test]
fn g41_the_four_pages_hold_one_script_text_but_for_the_key_and_the_main_script() {
    let mut texts = Vec::new();
    for set in ["web", "web_en"] {
        for (page, main, name) in G41_PAGES {
            let (text, _, _) = g41_text(&read(&format!("{set}/{page}"))).unwrap_or_else(|| panic!("{set}/{page}: no script text"));
            let own = [format!("  var KEY = \"booth.v1.reopens.{name}\";\n"), format!("  var MAIN = \"{main}\";\n")];
            assert!(own.iter().all(|l| text.matches(l.as_str()).count() == 1), "{set}/{page}: its key and its main script");
            texts.push((format!("{set}/{page}"), text.replacen(&own[0], "KEY\n", 1).replacen(&own[1], "MAIN\n", 1)));
        }
    }
    for (path, text) in &texts[1..] {
        assert_eq!(text, &texts[0].1, "{path}: the script text of {}", texts[0].0);
    }
    println!("G41 F1: the 8 pages hold one script text of {} lines, but for the lines of the key and of the main script", texts[0].1.lines().count());
}

#[test]
fn g41_each_rule_of_the_script_text_can_fail() {
    let (ko, en) = (read("web/index.html"), read("web_en/index.html"));
    let (main, name) = ("shared/menu_board.js", "menu");
    assert!(g41_faults(main, name, &ko, &en).is_empty(), "the menu page breaks no rule");
    let (text, _, close) = g41_text(&ko).unwrap();
    // Each copy is changed in both languages, but for the one of R_LANGS.
    let both = |from: &str, to: &str| (changed(&ko, from, to), changed(&en, from, to));
    let last = format!("{}</script>\n<script src=\"{main}\"></script>\n", text.lines().last().map(|l| format!("{l}\n")).unwrap());
    let cases: Vec<((String, String), &str)> = vec![
        (both(&last, &format!("{}</script>\n\n<script src=\"{main}\"></script>\n", text.lines().last().map(|l| format!("{l}\n")).unwrap())), R_ORDER),
        ((ko.clone(), changed(&en, "  // Nothing of this text may keep the page from working.\n", "  // Nothing of this text may stop the page.\n")), R_LANGS),
        (both("  var KEY = \"booth.v1.reopens.menu\";\n", "  var KEY = \"booth.v1.reopens.board\";\n"), R_KEY),
        (both(IS_MAIN, "    return !!t && t.tagName === \"SCRIPT\";\n"), R_MAIN),
        (both(LATE_TIMER, ""), R_LATE),
        (both("  var LATE_MS = 30000;\n", "  var LATE_MS = 20000;\n"), R_TIMES),
        (both("  var ASK_MS = 10000;\n", "  var ASK_MS = 60000;\n"), R_TIMES),
        (both(FIRST_PLAN, "      plan(0);\n"), R_FIRST),
        (both("  var LOADS = 3;\n", "  var LOADS = 4;\n"), R_LOADS),
        (both("    s.setItem(KEY, \"3\");\n    if (s.getItem(KEY) !== \"3\") {\n", "    s.setItem(KEY, String(number));\n    if (s.getItem(KEY) !== String(number)) {\n"), R_TRY),
        (both("        return r.arrayBuffer().then(function () {\n          end(true);\n        });\n", "        end(true);\n        return null;\n"), R_GOOD),
        (both("  function press() {\n", "  function press() {\n    reload();\n"), R_ASK_FIRST),
        (both("      s.setItem(KEY, n);\n      if (s.getItem(KEY) !== n) {\n        auto = false;\n        return;\n      }\n", "      s.setItem(KEY, n);\n"), R_READ_BACK),
        (both(WORDS_LINE, "    var words = { page_late: \"This page is not complete yet. Press Reload.\", page_reload: \"Reload\" };\n    var cover_words = JSON.parse(document.getElementById(\"page-data\").textContent).words;\n"), R_WORDS),
        (both("margin: 0 16px 24px; font-size: 22px;", "margin: 0 16px 24px; font-size: 19px;"), R_LOOK),
        (both(BUTTON_FOCUS, "\n"), R_LOOK),
        // The handler of Tab without safe: its opening and its closing line.
        (
            (
                changed(&changed(&ko, "  document.addEventListener(\"keydown\", safe(function (e) {\n", "  document.addEventListener(\"keydown\", function (e) {\n"), "  }), true);\n  document.addEventListener(\"focusin\"", "  }, true);\n  document.addEventListener(\"focusin\""),
                changed(&changed(&en, "  document.addEventListener(\"keydown\", safe(function (e) {\n", "  document.addEventListener(\"keydown\", function (e) {\n"), "  }), true);\n  document.addEventListener(\"focusin\"", "  }, true);\n  document.addEventListener(\"focusin\""),
            ),
            R_SAFE,
        ),
        // G41 256m.go (1): the late case (a script runs after the notice has been up for a while);
        // the early case (gl.js runs right after the notice came); the main script itself, while it
        // runs; the button takes nothing back once the main script came; Tab; a mouse press.
        (both(FOCUS_IN, ""), R_KEEP),
        (both("      came();\n    } else {\n      keep();\n    }\n", "      came();\n    }\n"), R_KEEP),
        (both("    var running = document.currentScript;\n    if (running && running.getAttribute(\"src\") === MAIN) {\n      return;\n    }\n", ""), R_KEEP),
        (both("    if (state === \"notice\" && button && document.activeElement !== button) {\n", "    if (button && document.activeElement !== button) {\n"), R_KEEP),
        (both("e.keyCode === 9)) {\n      e.preventDefault();\n", "e.keyCode === 9)) {\n"), R_KEEP),
        (both("e.target !== button) {\n        e.preventDefault();\n", "e.target !== button) {\n"), R_KEEP),
        // G41 256m.go (2): what the late main script ends, each in a copy of its own.
        (both("    safe(hide)();\n", ""), R_CAME),
        (both("    state = \"came\";\n    clearTimeout(late);\n", "    state = \"came\";\n"), R_CAME),
        (both("    clearTimeout(late);\n    clearTimeout(next);\n", "    clearTimeout(late);\n"), R_CAME),
        (both("    if (asking) {\n      asking.abort();\n      asking = null;\n    }\n", ""), R_CAME),
        (both("    if (pressing) {\n      pressing.abort();\n      pressing = null;\n    }\n", ""), R_CAME),
        (both("        s.removeItem(KEY);\n", ""), R_CAME),
        (both("    if (pressing || leaving || state !== \"notice\") {\n", "    if (leaving || state !== \"notice\") {\n"), R_PRESS),
        (both("    state = \"notice\";\n", ""), R_NOTICE),
        (both("    safe(show)();\n", ""), R_NOTICE),
        (both("    next = setTimeout(safe(autoAsk), ms);\n", ""), R_PLAN),
    ];
    for ((k, e), rule) in &cases {
        let faults = g41_faults(main, name, k, e);
        assert_eq!(broken(&faults), [*rule], "a copy changed for {rule:?} breaks this rule and no other: {faults:?}");
    }
    // The order counts lines: the copy of R_ORDER has one line more right before the main script.
    assert_eq!(g41_text(&cases[0].0 .0).unwrap().2, close, "the copy of R_ORDER keeps the script text where it was");
    let rules: Vec<&str> = { let mut r: Vec<&str> = cases.iter().map(|(_, r)| *r).collect(); r.dedup(); r };
    println!("G41 F1: each of the {} rules that the text shows fails on a copy of web/index.html changed for it, and for it alone ({} copies)", rules.len(), cases.len());
}

/// The functions of a script text, as (the line that opens one, the index of that line, the index
/// of its closing line): a line with `function` that ends in `{`, closed by the next line of the
/// same indent that begins with `}`.
fn functions(text: &str) -> Vec<(String, usize, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim_start();
        if !t.starts_with("//") && l.contains("function") && l.ends_with('{') {
            let indent = l.len() - t.len();
            let close = lines[i + 1..].iter().position(|m| m.len() > indent && m[..indent].trim().is_empty() && m[indent..].starts_with('}')).map(|p| i + 1 + p);
            out.push((l.to_string(), i, close.unwrap_or_else(|| panic!("no closing line for {l:?}"))));
        }
    }
    out
}

#[test]
fn g41_each_function_of_the_script_text_with_an_empty_body_breaks_a_rule() {
    let mut named = 0;
    let mut all = 0;
    for (page, main, name) in G41_PAGES {
        let (ko, en) = (read(&format!("web/{page}")), read(&format!("web_en/{page}")));
        assert!(g41_faults(main, name, &ko, &en).is_empty(), "{page} breaks no rule");
        let (text, _, _) = g41_text(&ko).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let found = functions(&text);
        for (open, i, close) in &found {
            if *close == i + 1 {
                continue;
            }
            let empty: String = lines[..=*i].iter().chain(lines[*close..].iter()).map(|l| format!("{l}\n")).collect();
            let (k, e) = (changed(&ko, &text, &empty), changed(&en, &text, &empty));
            let faults = g41_faults(main, name, &k, &e);
            assert!(!faults.is_empty(), "{page}: with an empty body, {open:?} breaks no rule");
        }
        named = found.iter().filter(|(l, _, _)| l.trim_start().starts_with("function ")).count();
        all = found.len();
    }
    assert_eq!(named, 17, "17 named functions in the script text");
    println!("G41 F1: in each of the 4 pages, each of the {all} functions of the script text ({named} of them named) breaks at least one rule when its body is empty");
}

const STAY_LINE: &str = "  var STAY_SCRIPTS = [\"gl.js\", \"local_store.js\", \"booth.js\"];\n";
const F2_LIST: &str = "gl.js, local_store.js and booth.js, and no other script, bring a help screen of their own kind";
const F2_STAYS: &str = "that help screen stays at the ready signal";
const F2_TAKES: &str = "it takes the place of a help screen that can go away, with the script in the detail line";

/// The rules of G41 F2 that a shell file breaks, as (rule, detail).
fn g41_f2_faults(shell: &str) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    need(&mut out, shell, F2_LIST, &[STAY_LINE, "      problem(STAY_SCRIPTS.indexOf(name) >= 0 ? \"script\" : \"error\", firstLine(\"script \" + src + \" did not load\"));\n"]);
    if shell.matches("STAY_SCRIPTS").count() != 2 {
        out.push((F2_LIST, format!("{} uses of STAY_SCRIPTS", shell.matches("STAY_SCRIPTS").count())));
    }
    need(&mut out, shell, F2_STAYS, &["  function stays(kind) {\n    return kind === \"file\" || kind === \"script\";\n  }\n", "      if (phase === \"help\" && !stays(helpKind)) {\n        hideHelp();\n"]);
    need(&mut out, shell, F2_TAKES, &["      if (kind === \"file\" || (kind === \"script\" && !stays(helpKind))) {\n        helpKind = kind;\n        detailLine.textContent = detail;\n      }"]);
    out
}

#[test]
fn g41_f2_the_shell_keeps_the_help_screen_of_three_scripts() {
    let shell = read("web/shared/shell.js");
    assert_eq!(std::fs::read(repo("web/shared/shell.js")).unwrap(), std::fs::read(repo("web_en/shared/shell.js")).unwrap(), "the shell file byte-same in both sets");
    // What the test is about is there: the shell sees the script elements that did not load.
    assert!(shell.contains("    if (t && t !== window && t.tagName === \"SCRIPT\") {\n"), "the shell sees a script that did not load");
    let faults = g41_f2_faults(&shell);
    assert!(faults.is_empty(), "{faults:?}");
    // The two sound scripts are not among them, and each rule can fail.
    assert!(!STAY_LINE.contains("audio.js") && !STAY_LINE.contains("sound_wake.js"), "the sound scripts can go away");
    let cases = [
        (STAY_LINE, "  var STAY_SCRIPTS = [\"gl.js\", \"local_store.js\"];\n", F2_LIST),
        ("      if (phase === \"help\" && !stays(helpKind)) {\n", "      if (phase === \"help\" && helpKind !== \"file\") {\n", F2_STAYS),
        ("      if (kind === \"file\" || (kind === \"script\" && !stays(helpKind))) {\n", "      if (kind === \"file\") {\n", F2_TAKES),
    ];
    for (from, to, rule) in cases {
        let faults = g41_f2_faults(&changed(&shell, from, to));
        assert_eq!(broken(&faults), [rule], "a shell changed for {rule:?} breaks this rule and no other: {faults:?}");
    }
    println!("G41 F2: web/shared/shell.js (byte-same in web_en) gives gl.js, local_store.js and booth.js a help screen that stays and takes the place of one that can go away; audio.js and sound_wake.js keep theirs; each of the 3 rules fails on a copy changed for it");
}
