//! Tests of the repository check (G17 section 5): for each of the 16 checks a small made-up
//! repository in a temporary folder that passes and one that fails, and for checks 3 and 4 a
//! made-up picture whose bytes match by chance (passes) and one that holds the value in its
//! metadata (fails). Made-up private data, Hangul and home paths are put together from pieces, so
//! that this file does not trip the check itself.
//!
//! `base()` makes a repository of two commits that passes every check. Each failing case changes
//! one thing in it and looks at the line of its check.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use repo_check::{mail_addresses, report, run, sha256, Line, Options, Status, Toolchain, ART_LINE, MARK_WORD, RIOT};

static NEXT: AtomicUsize = AtomicUsize::new(0);

const TOOLCHAIN: &str = "9.9.9 (abc1234 2099-01-01)";

fn hangul() -> String {
    [0xD55C, 0xAE00].iter().map(|&c| char::from_u32(c).unwrap()).collect()
}

fn home_path() -> String {
    ["/", "Us", "ers", "/", "alex", "/work"].concat()
}

fn mail() -> String {
    ["maker", "@", "mailhost", ".", "org"].concat()
}

/// The made-up private word, and the same word with a capital letter.
fn word() -> String {
    ["zor", "blat"].concat()
}

fn word_capital() -> String {
    ["Zor", "blat"].concat()
}

fn other_word() -> String {
    ["quim", "met"].concat()
}

struct Fx {
    root: PathBuf,
    dir: PathBuf,
    ids: Vec<String>,
}

impl Fx {
    fn empty() -> Fx {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("repo-check-test-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("repo");
        std::fs::create_dir_all(&dir).unwrap();
        let fx = Fx { root, dir, ids: Vec::new() };
        fx.git(&["init", "-q", "-b", "main"]);
        fx.git(&["config", "user.name", "Test Person"]);
        fx.git(&["config", "user.email", &["test", "@", "example", ".", "invalid"].concat()]);
        fx.git(&["config", "commit.gpgsign", "false"]);
        fx.git(&["config", "core.autocrlf", "false"]);
        fx
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git").arg("-C").arg(&self.dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn put(path: &Path, bytes: &[u8]) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    fn write(&self, rel: &str, bytes: impl AsRef<[u8]>) {
        Fx::put(&self.dir.join(rel), bytes.as_ref());
    }

    fn outside(&self, rel: &str, bytes: impl AsRef<[u8]>) {
        Fx::put(&self.root.join(rel), bytes.as_ref());
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.dir.join(rel)).unwrap()
    }

    fn remove(&self, rel: &str) {
        std::fs::remove_file(self.dir.join(rel)).unwrap();
    }

    fn stage(&self) {
        self.git(&["add", "-A"]);
    }

    fn commit_message(&mut self, message: &str) -> String {
        self.stage();
        let file = self.root.join("message.txt");
        std::fs::write(&file, message).unwrap();
        self.git(&["commit", "-q", "-F", file.to_str().unwrap()]);
        let id = self.git(&["rev-parse", "HEAD"]);
        self.ids.push(id.clone());
        id
    }

    fn commit(&mut self, subject: &str) -> String {
        self.commit_message(&format!("{subject}\n\nA made-up commit.\n\nTool: Air\nSession: docs/air-sessions/05.md\n"))
    }

    fn options(&self, words: bool) -> Options {
        Options {
            repo: self.dir.clone(),
            words: words.then(|| self.root.join("words.txt")),
            cargo_home: Some(self.root.join("cargo")),
            toolchain: Some(Toolchain { version: TOOLCHAIN.into(), sysroot: self.root.join("sysroot") }),
        }
    }

    fn line_with(&self, n: usize, opts: &Options) -> Line {
        let lines = run(opts).unwrap();
        println!("{}", report(&lines));
        lines.into_iter().find(|l| l.number == n).unwrap()
    }

    fn line(&self, n: usize) -> Line {
        self.line_with(n, &self.options(true))
    }
}

impl Drop for Fx {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn page(lang: &str, body: &str) -> String {
    format!("<!DOCTYPE html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n<title>t</title>\n<link rel=\"icon\" href=\"data:,\">\n</head>\n<body>\n{body}\n</body>\n</html>\n")
}

fn game_page(lang: &str, wasm: &str, files: &[&str]) -> String {
    let scripts: String = ["gl", "audio", "sound_wake", "local_store", "booth", "shell"].iter().map(|s| format!("<script src=\"../shared/{s}.js\"></script>\n")).collect();
    let list = files.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(",\n");
    page(lang, &format!("<script type=\"application/json\" id=\"page-data\">\n{{\n\"wasm\": \"{wasm}\",\n\"cover\": \"\",\n\"files\": [\n{list}\n],\n\"words\": {{\"a\": \"b\"}}\n}}\n</script>\n{scripts}"))
}

fn notes(cells: &[String]) -> String {
    let mut s = "# Session 05: a made-up repository\n\nA made-up line.\n\n| Part | Step | Commit | Change |\n|---|---|---|---|\n".to_string();
    for (n, c) in cells.iter().enumerate() {
        s += &format!("| {} | G{n} | {c} | change {} |\n", n + 1, n + 1);
    }
    for n in 1..=cells.len() {
        s += &format!("\n## Part {n}\n\n- What changed: made up.\n");
    }
    s
}

fn cell(id: &str) -> String {
    format!("`{}`", &id[..7])
}

fn this() -> String {
    "this commit".to_string()
}

fn csv(parts: usize) -> String {
    format!("session,started,tool,repository,parts\n05,2026-01-01,Air,made-up,{parts}\n")
}

fn png(extra: &[u8]) -> Vec<u8> {
    let mut v = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01".to_vec();
    v.extend_from_slice(extra);
    v.extend_from_slice(b"\0\0\0\0IEND\xaeB`\x82");
    v
}

fn readme(fx: &Fx) -> String {
    let sha = |p: &str| sha256(&std::fs::read(fx.dir.join(p)).unwrap());
    format!(
        "# One Button, Big Choices: Gold and Gone & Frontline Swap\n\nTwo made-up games.\n\n## What the two games are\n\nA made-up line.\n\n## Run it\n\nOpen `web/index.html` with a server.\n\n## Check it\n\n| File | SHA-256 |\n|---|---|\n| `web/gold-and-gone/gold_and_gone.wasm` | `{}` |\n| `web/frontline-swap/frontline_swap.wasm` | `{}` |\n| `web_en/gold-and-gone/gold_and_gone.wasm` | `{}` |\n| `web_en/frontline-swap/frontline_swap.wasm` | `{}` |\n\nThe reference file `games/a/tests/data/a_autoplay.txt` (SHA-256 `{}`).\n\n## Build the web files\n\n```\n# build\ncargo build\ncp target/x.wasm web/gold-and-gone/gold_and_gone.wasm\n```\n\n## How it was built\n\nSee `docs/air-sessions/05.md`.\n\n## Materials\n\n{ART_LINE}\n\n## Licenses\n\n{RIOT}\n",
        sha("web/gold-and-gone/gold_and_gone.wasm"),
        sha("web/frontline-swap/frontline_swap.wasm"),
        sha("web_en/gold-and-gone/gold_and_gone.wasm"),
        sha("web_en/frontline-swap/frontline_swap.wasm"),
        sha("games/a/tests/data/a_autoplay.txt"),
    )
}

/// A made-up repository of two commits that passes every check.
fn base() -> Fx {
    let mut fx = Fx::empty();
    let h = hangul();
    fx.outside("words.txt", format!("{}\n\n{}\n", word(), other_word()));
    let gl = "// engine loader\n";
    let audio = "// engine sound\n";
    let notice = page("en", &format!("<a href=\"https://example.org/notice\">notice</a>\n<p>{}</p>", mail()));
    fx.outside("cargo/registry/src/index-test/fakecrate-1.0.0/js/gl.js", gl);
    fx.outside("cargo/registry/src/index-test/fakesnd-2.0.0/js/audio.js", audio);
    fx.outside("sysroot/share/doc/rust/COPYRIGHT-library.html", &notice);

    let scout_png = png(b"tEXtnote\0plain");
    let scout_txt = format!("frame 1\n# {h}\n");
    let unit_png = png(b"tEXtnote\0unit");
    fx.write("materials/gold-keeper/art/scout.png", &scout_png);
    fx.write("materials/gold-keeper/art/scout.txt", &scout_txt);
    fx.write("materials/frontline-swap/art/unit.png", &unit_png);
    fx.write("materials/licenses/LICENSE_a.txt", format!("License A.\nWrite to {}\n", mail()));
    fx.write("materials/licenses/LICENSE_b.txt", "License B.\n");
    fx.write("materials/licenses/LICENSE_c.txt", "License C.\n");
    fx.write(
        "materials/SHA256SUMS",
        format!(
            "{}  materials/frontline-swap/art/unit.png\n{}  materials/gold-keeper/art/scout.png\n{}  materials/gold-keeper/art/scout.txt\n",
            sha256(&unit_png),
            sha256(&scout_png),
            sha256(scout_txt.as_bytes())
        ),
    );
    fx.write(
        "materials/licenses/provenance.tsv",
        "path\tkind\tgame\tmade_with\tlicense\nmaterials/frontline-swap/art/unit.png\tpicture\tfrontline-swap\tby hand\tours\nmaterials/gold-keeper/art/scout.png\tpicture\tgold-keeper\tby hand\tours\nmaterials/gold-keeper/art/scout.txt\tframe data\tgold-keeper\tby hand\tours\n",
    );

    for (set, lang, text) in [("web", "ko", h.clone()), ("web_en", "en", "Games".to_string())] {
        fx.write(
            &format!("{set}/index.html"),
            page(lang, &format!("<p>{text}</p>\n<a href=\"gold-and-gone/index.html\">a</a>\n<a href=\"frontline-swap/index.html\">b</a>\n<a href=\"licenses.html\">i</a>\n<script src=\"shared/menu_board.js\"></script>")),
        );
        fx.write(&format!("{set}/board.html"), page(lang, &format!("<p>{text} board</p>\n<script src=\"shared/menu_board.js\"></script>")));
        fx.write(
            &format!("{set}/licenses.html"),
            page(lang, &format!("<a href=\"./\">back</a>\n<p>{text}</p>\n<!--email_off-->\n<pre>{}</pre>\n<!--/email_off-->\n<a href=\"licenses-rust-std.html\">std</a>", mail())),
        );
        fx.write(&format!("{set}/licenses-rust-std.html"), &notice);
        fx.write(&format!("{set}/gold-and-gone/index.html"), game_page(lang, "gold_and_gone.wasm", &["assets/art/scout.png", "assets/art/scout.txt"]));
        fx.write(&format!("{set}/frontline-swap/index.html"), game_page(lang, "frontline_swap.wasm", &["assets/art/unit.png"]));
        fx.write(&format!("{set}/gold-and-gone/gold_and_gone.wasm"), format!("\0asm gold {lang}"));
        fx.write(&format!("{set}/frontline-swap/frontline_swap.wasm"), format!("\0asm swap {lang}"));
        for name in ["booth", "local_store", "menu_board", "shell", "sound_wake"] {
            fx.write(&format!("{set}/shared/{name}.js"), format!("// written here: {name}\n"));
        }
        fx.write(&format!("{set}/shared/gl.js"), gl);
        fx.write(&format!("{set}/shared/audio.js"), audio);
        fx.write(&format!("{set}/gold-and-gone/assets/art/scout.png"), &scout_png);
        fx.write(&format!("{set}/gold-and-gone/assets/art/scout.txt"), &scout_txt);
        fx.write(&format!("{set}/frontline-swap/assets/art/unit.png"), &unit_png);
        // The six capture files of G18, listed as differing (check 6): each set gets the bytes of
        // another made-up material, so they differ between the sets and each has a source (check 7).
        let capture = if set == "web" { &scout_png } else { &unit_png };
        for rel in ["demo/gold-keeper.mp4", "demo/frontline-swap.mp4", "demo/gold-keeper.jpg", "demo/frontline-swap.jpg", "gold-and-gone/assets/cover.jpg", "frontline-swap/assets/cover.jpg"] {
            fx.write(&format!("{set}/{rel}"), capture);
        }
    }
    let rust = format!("Rust toolchain {TOOLCHAIN}");
    fx.write(
        "docs/third-party.tsv",
        format!(
            "path\tsha256\tsource\tpath_in_crate\tlicense\nweb/shared/gl.js\t{}\tfakecrate 1.0.0\tjs/gl.js\tMIT\nweb/shared/audio.js\t{}\tfakesnd 2.0.0\tjs/audio.js\tMIT\nweb/licenses-rust-std.html\t{n}\t{rust}\tshare/doc/rust/COPYRIGHT-library.html\tApache-2.0 OR MIT\nweb_en/licenses-rust-std.html\t{n}\t{rust}\tshare/doc/rust/COPYRIGHT-library.html\tApache-2.0 OR MIT\n",
            sha256(gl.as_bytes()),
            sha256(audio.as_bytes()),
            n = sha256(notice.as_bytes())
        ),
    );
    fx.write("games/a/src/words_en.tsv", "key\ttext\ntitle\tHello {name}\nend\tBye\n");
    fx.write("games/a/src/words_ko.tsv", format!("key\ttext\ntitle\t{h} {{name}}\nend\t{h}\n"));
    fx.write("games/a/src/lib.rs", "pub fn a() {}\n");
    fx.write("games/a/tests/data/a_autoplay.txt", "seed=1 score=2\n");
    fx.write("docs/spec/G0.md", format!("A spec with {h} and the bare word {}.\n", ["/", "Us", "ers", "/"].concat()));
    fx.write("LICENSE", format!("MIT License\n\nCopyright (c) 2026 {} Quenn\n\nPermission is hereby granted.\n", word_capital()));
    fx.write("README.md", readme(&fx));
    fx.write("docs/air-sessions/05.md", notes(&[this()]));
    fx.write("docs/SESSIONS.csv", csv(1));
    let first = fx.commit("Start the made-up repository");
    fx.write("docs/air-sessions/05.md", notes(&[cell(&first), this()]));
    fx.write("docs/SESSIONS.csv", csv(2));
    fx.commit("Fill in the first commit");
    fx
}

fn assert_status(line: &Line, status: Status) {
    assert_eq!(line.status, status, "check {} {}: {}", line.number, line.name, line.text);
}

// ---------------------------------------------------------------------------------------------
// The base passes everything

#[test]
fn base_passes_every_check() {
    let fx = base();
    let lines = run(&fx.options(true)).unwrap();
    println!("{}", report(&lines));
    assert_eq!(lines.len(), 16);
    for l in &lines {
        assert_status(l, Status::Ok);
    }
    let out = report(&lines);
    assert!(out.ends_with("16 checks: 16 ok, 0 FAIL, 0 SKIPPED\n"));
}

// ---------------------------------------------------------------------------------------------
// Check 1: home paths

#[test]
fn check01_pass_bare_word_in_a_spec() {
    let fx = base();
    assert_status(&fx.line(1), Status::Ok);
}

#[test]
fn check01_fail_home_path_in_a_text_file() {
    let fx = base();
    fx.write("notes.txt", format!("first line\nsee {}\n", home_path()));
    fx.stage();
    let l = fx.line(1);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("notes.txt:2 home path"), "{}", l.text);
    assert!(!l.text.contains("alex"), "the value is never printed");
}

#[test]
fn check01_fail_bare_word_in_a_wasm_file() {
    let fx = base();
    fx.write("extra.wasm", format!("\0asm{}", ["/", "Us", "ers", "/"].concat()));
    fx.stage();
    assert_status(&fx.line(1), Status::Fail);
}

#[test]
fn check01_fail_home_path_in_an_older_file_version() {
    let mut fx = base();
    fx.write("old.txt", home_path());
    let id = fx.commit("Add a file");
    fx.remove("old.txt");
    fx.commit("Take the file out");
    let l = fx.line(1);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains(&format!("old.txt (commit {})", &id[..7])), "{}", l.text);
}

#[test]
fn check01_fail_home_path_in_a_commit_message() {
    let mut fx = base();
    fx.write("x.txt", "x\n");
    let id = fx.commit_message(&format!("Add x\n\nBuilt in {}.\n\nTool: Air\nSession: docs/air-sessions/05.md\n", home_path()));
    let l = fx.line(1);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains(&format!("message of commit {}", &id[..7])), "{}", l.text);
}

// ---------------------------------------------------------------------------------------------
// Check 2: keys and tokens

#[test]
fn check02_pass_short_lookalikes() {
    let fx = base();
    fx.write("notes.txt", format!("{} is too short; risk-{}\n", ["gh", "p_", "abc"].concat(), "a".repeat(40)));
    fx.stage();
    assert_status(&fx.line(2), Status::Ok);
}

#[test]
fn check02_fail_access_token() {
    let fx = base();
    fx.write("config.txt", format!("token = {}\n", ["gh", "p_", &"A1b2".repeat(9)].concat()));
    fx.stage();
    let l = fx.line(2);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("config.txt:1 key or token"), "{}", l.text);
}

#[test]
fn check02_fail_private_key_header() {
    let fx = base();
    fx.write("id.txt", format!("{}\nAAAA\n", ["-----", "BEGIN ", "OPENSSH ", "PRIVATE KEY", "-----"].concat()));
    fx.stage();
    assert_status(&fx.line(2), Status::Fail);
}

#[test]
fn check02_fail_key_file_name() {
    let fx = base();
    fx.write(&["server", ".pem"].concat(), "not a key\n");
    fx.stage();
    let l = fx.line(2);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("key file name"), "{}", l.text);
}

// ---------------------------------------------------------------------------------------------
// Check 3: mail addresses

#[test]
fn check03_pass_addresses_in_license_texts_and_licenses_pages() {
    let fx = base();
    assert_status(&fx.line(3), Status::Ok);
}

#[test]
fn check03_pass_picture_whose_bytes_look_like_an_address_by_chance() {
    let fx = base();
    let bytes = png(&[&b"\x01Q"[..], b"@", b"x7.Rk\x02zz", b"@", b"ab.cd\x03"].concat());
    assert!(!mail_addresses(&bytes, false).is_empty(), "the wider form of text files would count these bytes");
    fx.write("art/chance.png", &bytes);
    fx.stage();
    assert_status(&fx.line(3), Status::Ok);
}

#[test]
fn check03_fail_picture_with_an_address_in_its_metadata() {
    let fx = base();
    fx.write("art/signed.png", png(format!("tEXtAuthor\0{}", mail()).as_bytes()));
    fx.stage();
    let l = fx.line(3);
    assert_status(&l, Status::Fail);
    // The picture signature holds two line ends, so the metadata is on "line" 3.
    assert!(l.text.contains("art/signed.png:3 mail address"), "{}", l.text);
    assert!(!l.text.contains("mailhost"));
}

#[test]
fn check03_fail_address_in_a_text_file() {
    let fx = base();
    fx.write("docs/contact.md", format!("Ask {}.\n", mail()));
    fx.stage();
    assert_status(&fx.line(3), Status::Fail);
}

// ---------------------------------------------------------------------------------------------
// Check 4: private words

#[test]
fn check04_pass_with_the_word_in_the_holder_line_of_license() {
    let fx = base();
    assert!(fx.read("LICENSE").contains(&word_capital()));
    assert_status(&fx.line(4), Status::Ok);
}

#[test]
fn check04_skipped_without_a_word_list() {
    let fx = base();
    let l = fx.line_with(4, &fx.options(false));
    assert_status(&l, Status::Skipped);
    assert_eq!(l.text, "no word list given");
}

#[test]
fn check04_fail_word_in_a_text_file_in_any_letter_case() {
    let fx = base();
    fx.write("docs/note.md", format!("Made by {}.\n", word().to_ascii_uppercase()));
    fx.stage();
    let l = fx.line(4);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("docs/note.md:1 private word"), "{}", l.text);
    assert!(!l.text.to_ascii_lowercase().contains(&word()), "the word is never printed");
}

#[test]
fn check04_fail_word_outside_the_holder_line_of_license() {
    let fx = base();
    fx.write("LICENSE", format!("{}\nThanks to {}.\n", fx.read("LICENSE"), word_capital()));
    fx.stage();
    assert_status(&fx.line(4), Status::Fail);
}

#[test]
fn check04_pass_picture_with_the_word_inside_other_letters() {
    let fx = base();
    fx.write("art/chance.png", png(format!("xQ{}Zy", word()).as_bytes()));
    fx.stage();
    assert_status(&fx.line(4), Status::Ok);
}

#[test]
fn check04_fail_picture_with_the_word_on_its_own_in_its_metadata() {
    let fx = base();
    fx.write("art/signed.png", png(format!("tEXtAuthor\0{}\0", word_capital()).as_bytes()));
    fx.stage();
    assert_status(&fx.line(4), Status::Fail);
}

#[test]
fn check04_fail_unreadable_word_list() {
    let fx = base();
    let mut opts = fx.options(true);
    opts.words = Some(fx.root.join("missing.txt"));
    let l = fx.line_with(4, &opts);
    assert_status(&l, Status::Fail);
    assert_eq!(l.text, "the word list cannot be read");
}

// Check 4 on the paths (docs/spec/G21_repo_check_paths.md, 2.3): the made-up word stands only in a
// path, never in the bytes of a file or in a commit message.

/// The line of check 4 FAILs, names `place`, and holds the word 0 times in any letter case.
fn assert_path_finding(fx: &Fx, place: &str) {
    let l = fx.line(4);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains(place), "{}", l.text);
    assert!(!l.text.to_ascii_lowercase().contains(&word()), "the word is never printed: {}", l.text);
    let all = report(&run(&fx.options(true)).unwrap()).to_ascii_lowercase();
    assert_eq!(all.matches(&word()).count(), 0, "no line holds the word");
}

#[test]
fn check04_pass_no_listed_word_in_any_path_file_or_message() {
    let fx = base();
    let l = fx.line(4);
    assert_status(&l, Status::Ok);
    let paths = fx.git(&["ls-files"]).lines().count();
    assert!(l.text.ends_with(&format!(", {paths} paths, with the word list")), "{}", l.text);
}

#[test]
fn check04_fail_word_only_in_a_file_name() {
    let fx = base();
    fx.write(&format!("notes/made-by-{}.txt", word_capital()), "a plain line\n");
    fx.stage();
    assert_path_finding(&fx, &format!("notes/made-by-{MARK_WORD}.txt private word in the path"));
}

#[test]
fn check04_fail_word_only_in_a_folder_name() {
    let fx = base();
    fx.write(&format!("docs/{}/plain.md", word().to_ascii_uppercase()), "a plain line\n");
    fx.stage();
    assert_path_finding(&fx, &format!("docs/{MARK_WORD}/plain.md private word in the path"));
}

#[test]
fn check04_fail_word_only_in_a_path_of_an_earlier_commit() {
    let mut fx = base();
    fx.write(&format!("old/{}-list.txt", word()), "a plain line\n");
    let id = fx.commit("Add a list");
    fx.git(&["mv", &format!("old/{}-list.txt", word()), "old/list.txt"]);
    fx.commit("Rename the list");
    assert!(!fx.git(&["ls-files"]).to_ascii_lowercase().contains(&word()), "the path is in the history only");
    assert_path_finding(&fx, &format!("old/{MARK_WORD}-list.txt (commit {}) private word in the path", &id[..7]));
}

// ---------------------------------------------------------------------------------------------
// Checks 5 to 8: the two web sets

#[test]
fn check05_pass_same_file_list() {
    assert_status(&base().line(5), Status::Ok);
}

#[test]
fn check05_fail_file_in_one_set_alone() {
    let fx = base();
    fx.write("web/only.txt", "one set\n");
    fx.stage();
    let l = fx.line(5);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("web/only.txt is in one set alone"), "{}", l.text);
}

#[test]
fn check06_pass_byte_same_apart_from_the_listed_files() {
    assert_status(&base().line(6), Status::Ok);
}

#[test]
fn check06_fail_shared_script_differs() {
    let fx = base();
    fx.write("web_en/shared/booth.js", "// changed in one set\n");
    fx.stage();
    let l = fx.line(6);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("shared/booth.js differs"), "{}", l.text);
}

#[test]
fn check06_fail_listed_page_is_byte_same() {
    let fx = base();
    fx.write("web_en/board.html", fx.read("web/board.html"));
    fx.stage();
    assert_status(&fx.line(6), Status::Fail);
}

#[test]
fn check07_pass_every_file_has_a_source() {
    assert_status(&base().line(7), Status::Ok);
}

#[test]
fn check07_fail_file_without_a_source() {
    let fx = base();
    fx.write("web/extra.txt", "from nowhere\n");
    fx.write("web_en/extra.txt", "from nowhere\n");
    fx.stage();
    let l = fx.line(7);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("web/extra.txt has no source"), "{}", l.text);
}

#[test]
fn check08_pass_own_files_empty_icon_empty_cover_and_outside_links_of_the_notice() {
    assert_status(&base().line(8), Status::Ok);
}

#[test]
fn check08_fail_page_loads_from_another_site() {
    let fx = base();
    let page = fx.read("web/index.html").replace("</body>", "<script src=\"https://cdn.example.org/x.js\"></script>\n</body>");
    fx.write("web/index.html", page);
    fx.stage();
    let l = fx.line(8);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("web/index.html") && l.text.contains("from another site"), "{}", l.text);
}

#[test]
fn check08_fail_link_to_a_missing_file() {
    let fx = base();
    let page = fx.read("web_en/licenses.html").replace("</body>", "<a href=\"missing.html\">x</a>\n</body>");
    fx.write("web_en/licenses.html", page);
    fx.stage();
    assert_status(&fx.line(8), Status::Fail);
}

#[test]
fn check08_fail_link_into_the_other_set() {
    let fx = base();
    let page = fx.read("web_en/index.html").replace("</body>", "<a href=\"../web/index.html\">x</a>\n</body>");
    fx.write("web_en/index.html", page);
    fx.stage();
    assert_status(&fx.line(8), Status::Fail);
}

#[test]
fn check08_fail_data_block_names_a_missing_file() {
    let fx = base();
    let page = fx.read("web/frontline-swap/index.html").replace("\"assets/art/unit.png\"", "\"assets/art/unit.png\",\n\"assets/art/gone.png\"");
    fx.write("web/frontline-swap/index.html", page);
    fx.stage();
    assert_status(&fx.line(8), Status::Fail);
}

#[test]
fn check08_fail_notice_file_loads_something() {
    let fx = base();
    for set in ["web", "web_en"] {
        let page = fx.read(&format!("{set}/licenses-rust-std.html")).replace("</body>", "<img src=\"https://example.org/logo.png\">\n</body>");
        fx.write(&format!("{set}/licenses-rust-std.html"), page);
    }
    fx.stage();
    assert_status(&fx.line(8), Status::Fail);
}

// ---------------------------------------------------------------------------------------------
// Checks 9 and 10: words

#[test]
fn check09_pass_same_keys_and_placeholders() {
    assert_status(&base().line(9), Status::Ok);
}

#[test]
fn check09_fail_placeholder_missing() {
    let fx = base();
    let h = hangul();
    fx.write("games/a/src/words_ko.tsv", format!("key\ttext\ntitle\t{h}\nend\t{h}\n"));
    fx.stage();
    let l = fx.line(9);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("the placeholders of title differ"), "{}", l.text);
}

#[test]
fn check09_fail_keys_in_another_order() {
    let fx = base();
    let h = hangul();
    fx.write("games/a/src/words_ko.tsv", format!("key\ttext\nend\t{h}\ntitle\t{h} {{name}}\n"));
    fx.stage();
    assert_status(&fx.line(9), Status::Fail);
}

#[test]
fn check09_fail_english_file_without_partner() {
    let fx = base();
    fx.write("page_words/words_en.tsv", "key\ttext\na\tb\n");
    fx.stage();
    assert_status(&fx.line(9), Status::Fail);
}

#[test]
fn check10_pass_hangul_in_its_places() {
    assert_status(&base().line(10), Status::Ok);
}

#[test]
fn check10_fail_hangul_in_a_source_file() {
    let fx = base();
    fx.write("games/a/src/lib.rs", format!("pub fn a() {{}}\n// {}\n", hangul()));
    fx.stage();
    let l = fx.line(10);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("games/a/src/lib.rs:2 Hangul"), "{}", l.text);
}

#[test]
fn check10_fail_hangul_in_an_english_page() {
    let fx = base();
    let page = fx.read("web_en/board.html").replace("Games board", &hangul());
    fx.write("web_en/board.html", page);
    fx.stage();
    assert_status(&fx.line(10), Status::Fail);
}

// ---------------------------------------------------------------------------------------------
// Checks 11 to 13: materials and third-party files

#[test]
fn check11_pass_every_material_listed_with_its_hash() {
    assert_status(&base().line(11), Status::Ok);
}

#[test]
fn check11_fail_material_changed() {
    let fx = base();
    fx.write("materials/gold-keeper/art/scout.txt", "frame 2\n");
    fx.stage();
    let l = fx.line(11);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("materials/gold-keeper/art/scout.txt does not have its SHA-256"), "{}", l.text);
}

#[test]
fn check11_fail_material_not_listed() {
    let fx = base();
    fx.write("materials/extra.png", png(b"x"));
    fx.stage();
    assert_status(&fx.line(11), Status::Fail);
}

#[test]
fn check11_fail_fourth_license_text() {
    let fx = base();
    fx.write("materials/licenses/LICENSE_d.txt", "License D.\n");
    fx.stage();
    assert_status(&fx.line(11), Status::Fail);
}

#[test]
fn check12_pass_one_full_row_for_each_material() {
    assert_status(&base().line(12), Status::Ok);
}

#[test]
fn check12_fail_empty_column() {
    let fx = base();
    let table = fx.read("materials/licenses/provenance.tsv").replace("\tby hand\tours\nmaterials/gold-keeper/art/scout.png", "\t \tours\nmaterials/gold-keeper/art/scout.png");
    fx.write("materials/licenses/provenance.tsv", table);
    fx.stage();
    let l = fx.line(12);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("provenance.tsv:2 not 5 filled columns"), "{}", l.text);
}

#[test]
fn check12_fail_material_without_row() {
    let fx = base();
    let table: String = fx.read("materials/licenses/provenance.tsv").lines().filter(|l| !l.contains("unit.png")).map(|l| format!("{l}\n")).collect();
    fx.write("materials/licenses/provenance.tsv", table);
    fx.stage();
    assert_status(&fx.line(12), Status::Fail);
}

#[test]
fn check13_pass_hashes_and_sources() {
    let l = base().line(13);
    assert_status(&l, Status::Ok);
    assert!(l.text.contains("4 compared with their source"), "{}", l.text);
}

#[test]
fn check13_fail_wrong_hash() {
    let fx = base();
    let table = fx.read("docs/third-party.tsv").replacen(&sha256(b"// engine loader\n"), &"0".repeat(64), 1);
    fx.write("docs/third-party.tsv", table);
    fx.stage();
    let l = fx.line(13);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("web/shared/gl.js does not have its SHA-256"), "{}", l.text);
}

#[test]
fn check13_fail_file_differs_from_its_source() {
    let fx = base();
    fx.outside("cargo/registry/src/index-test/fakecrate-1.0.0/js/gl.js", "// another loader\n");
    assert_status(&fx.line(13), Status::Fail);
}

#[test]
fn check13_skipped_when_the_sources_are_not_on_this_machine() {
    let fx = base();
    let mut opts = fx.options(true);
    opts.cargo_home = Some(fx.root.join("no-cargo"));
    opts.toolchain = Some(Toolchain { version: "0.0.1 (none)".into(), sysroot: fx.root.join("none") });
    let l = fx.line_with(13, &opts);
    assert_status(&l, Status::Skipped);
    assert!(l.text.contains("not on this machine"), "{}", l.text);
}

// ---------------------------------------------------------------------------------------------
// Checks 14 to 16: session notes and README

#[test]
fn check14_pass_two_trailers_on_every_commit() {
    assert_status(&base().line(14), Status::Ok);
}

#[test]
fn check14_fail_third_trailer() {
    let mut fx = base();
    fx.write("x.txt", "x\n");
    let id = fx.commit_message("Add x\n\nBody.\n\nTool: Air\nSession: docs/air-sessions/05.md\nCo-Authored-By: Someone\n");
    let l = fx.line(14);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains(&format!("commit {}: does not end with exactly the two trailers", &id[..7])), "{}", l.text);
}

#[test]
fn check14_fail_session_file_missing() {
    let mut fx = base();
    fx.write("x.txt", "x\n");
    fx.commit_message("Add x\n\nBody.\n\nTool: Air\nSession: docs/air-sessions/07.md\n");
    assert_status(&fx.line(14), Status::Fail);
}

#[test]
fn check15_pass_after_a_commit() {
    let l = base().line(15);
    assert_status(&l, Status::Ok);
    assert!(l.text.starts_with("2 commits;"), "{}", l.text);
}

#[test]
fn check15_pass_before_a_commit_with_the_new_part() {
    let fx = base();
    fx.write("docs/air-sessions/05.md", notes(&[cell(&fx.ids[0]), cell(&fx.ids[1]), this()]));
    fx.write("docs/SESSIONS.csv", csv(3));
    fx.stage();
    let l = fx.line(15);
    assert_status(&l, Status::Ok);
    assert!(l.text.contains("before a commit"), "{}", l.text);
}

#[test]
fn check15_fail_parts_in_sessions_csv() {
    let fx = base();
    fx.write("docs/air-sessions/05.md", notes(&[cell(&fx.ids[0]), cell(&fx.ids[1]), this()]));
    fx.stage();
    assert_status(&fx.line(15), Status::Fail);
}

#[test]
fn check15_fail_wrong_commit_id_in_the_table() {
    let fx = base();
    fx.write("docs/air-sessions/05.md", notes(&[cell(&fx.ids[1]), cell(&fx.ids[1]), this()]));
    fx.write("docs/SESSIONS.csv", csv(3));
    fx.stage();
    let l = fx.line(15);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("row 1 names"), "{}", l.text);
}

#[test]
fn check15_fail_two_rows_say_this_commit() {
    let fx = base();
    fx.write("docs/air-sessions/05.md", notes(&[cell(&fx.ids[0]), this(), this()]));
    fx.write("docs/SESSIONS.csv", csv(3));
    fx.stage();
    assert_status(&fx.line(15), Status::Fail);
}

#[test]
fn check16_pass_full_readme() {
    assert_status(&base().line(16), Status::Ok);
}

#[test]
fn check16_fail_headings_out_of_order() {
    let fx = base();
    let text = fx.read("README.md").replace("## Run it", "## Check it X").replace("## Check it\n", "## Run it\n").replace("## Check it X", "## Check it");
    fx.write("README.md", text);
    fx.stage();
    let l = fx.line(16);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("headings"), "{}", l.text);
}

#[test]
fn check16_fail_stale_wasm_hash() {
    let fx = base();
    fx.write("web/gold-and-gone/gold_and_gone.wasm", "\0asm gold ko, built again");
    fx.stage();
    let l = fx.line(16);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("web/gold-and-gone/gold_and_gone.wasm"), "{}", l.text);
}

#[test]
fn check16_fail_path_not_in_the_repository() {
    let fx = base();
    let text = fx.read("README.md").replace("See `docs/air-sessions/05.md`.", "See `docs/air-sessions/05.md` and `docs/nothing.md`.");
    fx.write("README.md", text);
    fx.stage();
    let l = fx.line(16);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("names docs/nothing.md"), "{}", l.text);
}

#[test]
fn check16_fail_too_many_words_before_check_it() {
    let fx = base();
    let text = fx.read("README.md").replace("Open `web/index.html` with a server.", &format!("Open `web/index.html` with a server. {}", "word ".repeat(250)));
    fx.write("README.md", text);
    fx.stage();
    let l = fx.line(16);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("words up to the end of Run it"), "{}", l.text);
}

#[test]
fn check16_fail_art_line_twice() {
    let fx = base();
    let text = fx.read("README.md").replace("A made-up line.", ART_LINE);
    fx.write("README.md", text);
    fx.stage();
    assert_status(&fx.line(16), Status::Fail);
}

#[test]
fn check16_fail_more_than_150_lines() {
    let fx = base();
    let text = fx.read("README.md").replace("## Materials\n", &format!("## Materials\n{}", "x\n".repeat(140)));
    fx.write("README.md", text);
    fx.stage();
    let l = fx.line(16);
    assert_status(&l, Status::Fail);
    assert!(l.text.contains("lines, more than 150"), "{}", l.text);
}
