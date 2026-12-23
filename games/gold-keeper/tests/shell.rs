//! G12 acceptance checks 1 to 4 (docs/spec/G12_web_shell.md, section 8) for Gold Keeper and the
//! shared folder: the page word files, the file list of the page, the files of `web/shared/`, the
//! ready signal; and the idle count of the booth held until the ready signal.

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
    for page in ["gold-keeper", "frontline-swap"] {
        assert_eq!(page_data(page).words, ko, "{page}: the words of the data block are the Korean file");
    }
    println!("check1: {} keys, same order and placeholders; Korean file byte-same to docs/spec/G12_words_ko.tsv; English file = section 7; the words in both pages = the Korean file", en.len());
}

#[test]
fn check2_file_list_of_the_page() {
    let data = page_data("gold-keeper");
    assert_eq!(data.wasm, "gold_keeper.wasm");
    assert_eq!(data.cover, "assets/cover.jpg", "the cover picture of G18 section 4");
    let wanted: Vec<String> = page_files();
    assert_eq!(data.files, wanted, "the list is the files the game asks for, in its order");
    // The files the game loads: every material of `asset_files` but the license texts.
    let mut loads: Vec<String> = asset_files().into_iter().map(|(a, _)| format!("assets/{a}")).filter(|a| !a.contains("/LICENSE_")).collect();
    loads.sort();
    let mut listed = data.files.clone();
    listed.sort();
    assert_eq!(listed, loads, "the list is what the game loads");
    let base = repo("web/gold-keeper");
    let mut found = Vec::new();
    files_under(&base.join("assets"), &base, &mut found);
    found.retain(|f| !f.rsplit('/').next().unwrap().starts_with("LICENSE") && *f != data.cover);
    found.sort();
    assert_eq!(listed, found, "the list is the folder without the license texts and the cover picture");
    println!("check2: web/gold-keeper/index.html lists {} files (+ the .wasm: total {}), = the game's loads = assets/ without license texts", data.files.len(), data.files.len() + 1);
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
    for page in ["gold-keeper", "frontline-swap"] {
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
    // The data block and the handler of the shell's script element are the only script text.
    for page in ["gold-keeper", "frontline-swap"] {
        let html = read(&format!("web/{page}/index.html"));
        assert_eq!(html.matches("<script").count(), 1 + SHARED.len(), "{page}: the data block and the six files");
        for (i, f) in SHARED.iter().enumerate() {
            let tag = format!("<script src=\"../shared/{f}\"");
            let at = html.find(&tag).unwrap_or_else(|| panic!("{page}: {tag}"));
            let rest = &html[at..];
            let end = rest.find("</script>").unwrap();
            assert!(rest[..end].ends_with('>') && rest[..end].matches('>').count() == 1, "{page}: no script text in {f}");
            assert_eq!(rest[..end].contains("onerror="), i == 0, "{page}: only the shell has a handler");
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
