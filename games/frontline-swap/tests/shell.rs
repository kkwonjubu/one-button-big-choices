//! G12 acceptance checks 2 and 4 (docs/spec/G12_web_shell.md, section 8) for Frontline Swap: the
//! file list of the page and the ready signal; and the idle count of the booth held until the
//! ready signal. Checks 1 and 3 (the word files, the words of both pages and the shared folder)
//! are in the tests of Gold Keeper.

use std::path::{Path, PathBuf};

use frontline_swap::board::view::web_assets;
use frontline_swap::control::booth::{micros, Booth, IDLE_MICROS};
use frontline_swap::control::shell::{drawn, page_files, Drawn, ReadySignal};

fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

fn unquote(s: &str) -> String {
    let inner = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or_else(|| panic!("a quoted string: {s}"));
    assert!(!inner.contains('"') && !inner.contains('\\'), "a plain string: {s}");
    inner.to_string()
}

/// The `.wasm` name, the cover picture and the file list of the data block of the page.
fn page_data() -> (String, String, Vec<String>) {
    let html = std::fs::read_to_string(repo("web/frontline-swap/index.html")).unwrap();
    let open = "<script type=\"application/json\" id=\"page-data\">";
    assert_eq!(html.matches(open).count(), 1, "one data block");
    let start = html.find(open).unwrap() + open.len();
    let block = &html[start..start + html[start..].find("</script>").unwrap()];
    let (mut wasm, mut cover, mut files) = (String::new(), String::new(), Vec::new());
    let mut part = "";
    for line in block.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match line {
            "{" => {}
            "\"files\": [" => part = "files",
            "\"words\": {" => part = "words",
            "]," | "]" | "}," | "}" => part = "",
            _ => {
                let line = line.strip_suffix(',').unwrap_or(line);
                match part {
                    "files" => files.push(unquote(line)),
                    "words" => {}
                    _ => {
                        let (k, v) = line.split_once(": ").unwrap_or_else(|| panic!("{line}"));
                        match unquote(k).as_str() {
                            "wasm" => wasm = unquote(v),
                            "cover" => cover = unquote(v),
                            _ => panic!("an unknown line {line}"),
                        }
                    }
                }
            }
        }
    }
    (wasm, cover, files)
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
fn check2_file_list_of_the_page() {
    let (wasm, cover, files) = page_data();
    assert_eq!(wasm, "frontline_swap.wasm");
    assert_eq!(cover, "assets/cover.jpg", "the cover picture of G18 section 4");
    assert_eq!(files, page_files(), "the list is the files the game asks for, in its order");
    let mut loads: Vec<String> = web_assets().into_iter().map(|(a, _)| format!("assets/{a}")).filter(|a| !a.contains("/LICENSE_")).collect();
    loads.sort();
    let mut listed = files.clone();
    listed.sort();
    assert_eq!(listed, loads, "the list is what the game loads");
    let base = repo("web/frontline-swap");
    let mut found = Vec::new();
    files_under(&base.join("assets"), &base, &mut found);
    found.retain(|f| !f.rsplit('/').next().unwrap().starts_with("LICENSE") && *f != cover);
    found.sort();
    assert_eq!(listed, found, "the list is the folder without the license texts and the cover picture");
    println!("check2: web/frontline-swap/index.html lists {} files (+ the .wasm: total {}), = the game's loads = assets/ without license texts", files.len(), files.len() + 1);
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
    booth.hold(false);
    let mut t = 0;
    while !booth.frame(micros(0.1), true, false) {
        t += micros(0.1);
        assert!(t < IDLE_MICROS, "leaves at 20 s");
    }
    assert_eq!(t + micros(0.1), IDLE_MICROS, "20 s from the ready signal");
    let mut held = Booth::on();
    held.hold(true);
    for _ in 0..100 {
        assert!(!held.frame(micros(1.0), true, false));
    }
    assert!(held.take().is_empty(), "nothing to do");
    println!("booth: idle held at 0 before the ready signal and under a help screen; 20 s from the ready signal otherwise");
}
