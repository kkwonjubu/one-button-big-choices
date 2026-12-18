//! Tests of the marks in what the program writes (finding Q219-01, part 21 of the session notes).
//!
//! Every line the program writes goes through one function that puts a mark of its kind in place
//! of each value of group A. These tests run the program of this package, as cargo built it, on
//! small made-up repositories in temporary folders, and read what it really writes to the
//! standard output and the standard error.
//!
//! For each place where a check prints text taken from a file, a file name, a commit message or a
//! value read from git, a test puts a made-up value there, so that the check FAILs (or, for the
//! two places that only an `ok` or a `SKIPPED` line prints, gives that line). It then looks that
//! the value is 0 times in the whole output, in any letter case; that its mark is there; that
//! the check of its kind (4 for a listed word, 1 for a home path, 3 for a mail address, 2 for a
//! key) still names the place; and that the check still says the rest of its text. Each place is
//! tried with a listed word, a home path, a mail address and an access token, as far as the place
//! can hold them.
//!
//! The made-up values are put together from pieces, so that this file does not trip the check.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use repo_check::{home_paths, report, run, sha256, Options, MARK_HOME, MARK_KEY, MARK_MAIL, MARK_WORD};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// The program of this package, as cargo built it for these tests.
const PROGRAM: &str = env!("CARGO_BIN_EXE_repo-check");

/// The made-up listed word.
fn word() -> String {
    ["zor", "blat"].concat()
}

/// A made-up listed word of hex letters only, for the place that prints only hex letters.
fn hex_word() -> String {
    ["fade", "dcab"].concat()
}

/// A made-up listed word of digits only, for the places that print only a notes file whose name
/// is digits.
fn digit_word() -> String {
    ["9081", "7263"].concat()
}

fn hangul() -> String {
    [0xD55C, 0xAE00].iter().map(|&c| char::from_u32(c).unwrap()).collect()
}

fn trailers(subject: &str) -> String {
    format!("{subject}\n\nA made-up commit.\n\nTool: Air\nSession: docs/air-sessions/05.md\n")
}

#[derive(Debug, Clone, Copy)]
enum Kind {
    Word,
    Home,
    Mail,
    Key,
}

const KINDS: [Kind; 4] = [Kind::Word, Kind::Home, Kind::Mail, Kind::Key];

impl Kind {
    /// The made-up value. The same text stands in a file name, a cell or a line.
    fn value(self) -> String {
        match self {
            Kind::Word => word(),
            Kind::Home => ["x/", "Us", "ers", "/", "alex", "/work"].concat(),
            Kind::Mail => ["maker", "@", "mailhost", ".", "org"].concat(),
            Kind::Key => ["gh", "p_", &"A1b2".repeat(9)].concat(),
        }
    }

    /// What must not come out, in any letter case.
    fn secrets(self) -> Vec<String> {
        match self {
            Kind::Word => vec![word()],
            Kind::Home => vec!["alex".into()],
            Kind::Mail => vec!["maker".into(), "mailhost".into()],
            Kind::Key => vec![self.value(), "A1b2".repeat(9)],
        }
    }

    fn mark(self) -> &'static str {
        match self {
            Kind::Word => MARK_WORD,
            Kind::Home => MARK_HOME,
            Kind::Mail => MARK_MAIL,
            Kind::Key => MARK_KEY,
        }
    }

    /// The value as the program writes it. The home path starts after the `x`.
    fn shown(self) -> String {
        match self {
            Kind::Home => format!("x{MARK_HOME}"),
            _ => self.mark().to_string(),
        }
    }

    /// The check that finds this kind of value.
    fn check(self) -> usize {
        match self {
            Kind::Word => 4,
            Kind::Home => 1,
            Kind::Mail => 3,
            Kind::Key => 2,
        }
    }

    /// The word of that check for what it found.
    fn finding(self) -> &'static str {
        match self {
            Kind::Word => "private word",
            Kind::Home => "home path",
            Kind::Mail => "mail address",
            Kind::Key => "key or token",
        }
    }
}

struct Fx {
    root: PathBuf,
    dir: PathBuf,
}

impl Fx {
    /// An empty repository in `repo` of a new temporary folder, with the made-up word listed.
    fn new() -> Fx {
        Fx::in_folder("repo")
    }

    fn in_folder(rel: &str) -> Fx {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("repo-check-mask-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join(rel);
        std::fs::create_dir_all(&dir).unwrap();
        let fx = Fx { root, dir };
        fx.git(&["init", "-q", "-b", "main"]);
        fx.git(&["config", "user.name", "Test Person"]);
        fx.git(&["config", "user.email", &["test", "@", "example", ".", "invalid"].concat()]);
        fx.git(&["config", "commit.gpgsign", "false"]);
        fx.git(&["config", "core.autocrlf", "false"]);
        fx.words(&[word()]);
        fx
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git").arg("-C").arg(&self.dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn write(&self, rel: &str, bytes: impl AsRef<[u8]>) {
        let path = self.dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes.as_ref()).unwrap();
    }

    /// The word list, outside the repository.
    fn words(&self, list: &[String]) {
        let text: String = list.iter().map(|w| format!("{w}\n")).collect();
        std::fs::write(self.root.join("words.txt"), text).unwrap();
    }

    fn stage(&self) {
        self.git(&["add", "-A"]);
    }

    fn commit(&self, message: &str) -> String {
        self.stage();
        let file = self.root.join("message.txt");
        std::fs::write(&file, message).unwrap();
        self.git(&["commit", "-q", "-F", file.to_str().unwrap()]);
        self.git(&["rev-parse", "HEAD"])
    }

    /// A first commit with one plain file.
    fn start(&self) -> String {
        self.write("a.txt", "a\n");
        self.commit(&trailers("Start"))
    }

    /// The program with the word list, inside the repository. The crate sources and the toolchain
    /// of check 13 are looked for in folders of the test only.
    fn run_with(&self, envs: &[(&str, PathBuf)]) -> Out {
        let out = Command::new(PROGRAM)
            .arg("--words")
            .arg(self.root.join("words.txt"))
            .current_dir(&self.dir)
            .env("CARGO_HOME", self.root.join("cargo"))
            .env("RUSTC", self.root.join("no-rustc"))
            .envs(envs.iter().map(|(k, v)| (*k, v.as_os_str())))
            .output()
            .unwrap();
        Out { stdout: String::from_utf8_lossy(&out.stdout).into_owned(), stderr: String::from_utf8_lossy(&out.stderr).into_owned(), code: out.status.code() }
    }

    fn run(&self) -> Out {
        self.run_with(&[])
    }
}

impl Drop for Fx {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// What the program wrote.
struct Out {
    stdout: String,
    stderr: String,
    code: Option<i32>,
}

impl Out {
    fn show(&self) -> String {
        format!("stdout:\n{}stderr:\n{}", self.stdout, self.stderr)
    }

    /// The line of check `n`.
    fn line(&self, n: usize) -> &str {
        let number = n.to_string();
        self.stdout.lines().find(|l| l.split_whitespace().nth(1) == Some(number.as_str())).unwrap_or_else(|| panic!("no line of check {n}\n{}", self.show()))
    }
}

/// The checks of one value at one place: none of `secrets` in the whole output, in any letter
/// case; `mark` in the line of check `n`, which says `status` and each text of `rest`; and, when
/// given, the check of the kind of the value FAILs and names the place.
fn assert_place(out: &Out, secrets: &[String], mark: &str, n: usize, status: &str, rest: &[&str], kind_place: Option<(usize, &str)>) {
    let all = format!("{}{}", out.stdout, out.stderr).to_ascii_lowercase();
    for secret in secrets {
        assert!(!all.contains(&secret.to_ascii_lowercase()), "a value came out\n{}", out.show());
    }
    let line = out.line(n);
    assert!(line.starts_with(status), "check {n} does not say {status}\n{}", out.show());
    assert!(line.contains(mark), "no mark {mark} in the line of check {n}\n{}", out.show());
    for text in rest {
        assert!(line.contains(text), "check {n} does not say {text:?}\n{}", out.show());
    }
    if let Some((k, place)) = kind_place {
        let found = out.line(k);
        assert!(found.starts_with("FAIL"), "check {k} does not FAIL\n{}", out.show());
        assert!(found.contains(place), "check {k} does not name {place:?}\n{}", out.show());
    }
}

/// `assert_place` for a made-up value of a kind: its check names `place`.
fn assert_kind(out: &Out, kind: Kind, n: usize, status: &str, rest: &[&str], place: &str) {
    assert_place(out, &kind.secrets(), kind.mark(), n, status, rest, Some((kind.check(), place)));
}

// ---------------------------------------------------------------------------------------------
// Checks 1 to 4: the place of a finding is a file name

#[test]
fn checks01_to_04_mask_a_value_in_the_file_name_of_a_place() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write(&format!("notes/{v}.txt"), format!("{v}\n"));
        fx.stage();
        let out = fx.run();
        let place = format!("notes/{}", kind.shown());
        assert_kind(&out, kind, kind.check(), "FAIL", &[kind.finding()], &place);
    }
}

#[test]
fn check04_names_a_listed_word_in_a_path_only_by_its_mark() {
    // docs/spec/G21_repo_check_paths.md, 2.2 and 2.3: the made-up word stands only in a file name,
    // only in a folder name, or only in a path of an earlier commit (renamed since). Check 4 FAILs,
    // names the place and the kind, and the whole output holds the word 0 times.
    let capital = ["Zor", "blat"].concat();
    for case in ["file", "folder", "earlier"] {
        let fx = Fx::new();
        fx.start();
        let place = match case {
            "file" => {
                fx.write(&format!("notes/by-{capital}.txt"), "plain\n");
                fx.stage();
                format!("notes/by-{MARK_WORD}.txt private word in the path")
            }
            "folder" => {
                fx.write(&format!("{}/a/plain.txt", word().to_ascii_uppercase()), "plain\n");
                fx.stage();
                format!("{MARK_WORD}/a/plain.txt private word in the path")
            }
            _ => {
                fx.write(&format!("old/{}.txt", word()), "plain\n");
                let id = fx.commit(&trailers("Add a list"));
                fx.git(&["mv", &format!("old/{}.txt", word()), "old/list.txt"]);
                fx.commit(&trailers("Rename the list"));
                format!("old/{MARK_WORD}.txt (commit {}) private word in the path", &id[..7])
            }
        };
        let out = fx.run();
        assert_place(&out, &[word()], MARK_WORD, 4, "FAIL", &[&place], None);
        assert_eq!(out.code, Some(1), "{case}: {}", out.show());
    }
}

// ---------------------------------------------------------------------------------------------
// Checks 5 to 8: file names of the web sets and addresses in pages

#[test]
fn check05_masks_a_value_in_the_name_of_a_file_in_one_set_alone() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write(&format!("web/{v}.txt"), format!("{v}\n"));
        fx.stage();
        let out = fx.run();
        assert_kind(&out, kind, 5, "FAIL", &[" is in one set alone"], &format!("web/{}", kind.shown()));
    }
}

#[test]
fn check06_masks_a_value_in_the_name_of_a_file_that_differs() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write(&format!("web/{v}.txt"), format!("{v}\n"));
        fx.write(&format!("web_en/{v}.txt"), format!("{v}\nen\n"));
        fx.stage();
        let out = fx.run();
        assert_kind(&out, kind, 6, "FAIL", &[" differs between the sets"], &format!("web/{}", kind.shown()));
    }
}

#[test]
fn check07_masks_a_value_in_the_name_of_a_file_without_a_source() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write(&format!("web/{v}.txt"), format!("{v}\n"));
        fx.write(&format!("web_en/{v}.txt"), format!("{v}\n"));
        fx.stage();
        let out = fx.run();
        assert_kind(&out, kind, 7, "FAIL", &[" has no source"], &format!("web/{}", kind.shown()));
    }
}

#[test]
fn check08_masks_a_value_in_the_name_of_a_page() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write(&format!("web/{v}.html"), format!("<p>{v}</p>\n<a href=\"missing.html\">x</a>\n"));
        fx.stage();
        let out = fx.run();
        assert_kind(&out, kind, 8, "FAIL", &["is not a file of the set (link)"], &format!("web/{}", kind.shown()));
    }
}

#[test]
fn check08_masks_a_value_in_an_address_of_a_page() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write("web/index.html", format!("<a href=\"{v}.html\">x</a>\n"));
        fx.stage();
        let out = fx.run();
        let place = format!("web/index.html:1 {}", kind.finding());
        assert_kind(&out, kind, 8, "FAIL", &["web/index.html:1 web/", " is not a file of the set (link)"], &place);
    }
}

// ---------------------------------------------------------------------------------------------
// Checks 9 and 10: word files and Hangul

#[test]
fn check09_masks_a_value_in_the_key_of_a_word_row() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write("g/words_en.tsv", format!("key\ttext\n{v}\tHello {{name}}\n"));
        fx.write("g/words_ko.tsv", format!("key\ttext\n{v}\t{}\n", hangul()));
        fx.stage();
        let out = fx.run();
        let rest = format!("g/words_en.tsv and g/words_ko.tsv: the placeholders of {} differ", kind.shown());
        assert_kind(&out, kind, 9, "FAIL", &[&rest], &format!("g/words_en.tsv:2 {}", kind.finding()));
    }
}

#[test]
fn check09_masks_a_value_in_the_name_of_a_word_file() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write(&format!("{v}/words_en.tsv"), format!("key\ttext\n{v}\tb\n"));
        fx.stage();
        let out = fx.run();
        assert_kind(&out, kind, 9, "FAIL", &[" has no partner words_ko.tsv"], &kind.shown());
    }
}

#[test]
fn check10_masks_a_value_in_the_name_of_a_file_with_hangul() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write(&format!("src/{v}.rs"), format!("// {}\n// {v}\n", hangul()));
        fx.stage();
        let out = fx.run();
        assert_kind(&out, kind, 10, "FAIL", &[":1 Hangul"], &format!("src/{}", kind.shown()));
    }
}

// ---------------------------------------------------------------------------------------------
// Checks 11 to 13: materials and third-party files

#[test]
fn check11_masks_a_value_in_a_path_of_the_sha256_list() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write("materials/SHA256SUMS", format!("{}  materials/{v}.png\n", "0".repeat(64)));
        fx.stage();
        let out = fx.run();
        let place = format!("materials/SHA256SUMS:1 {}", kind.finding());
        assert_kind(&out, kind, 11, "FAIL", &["materials/", " is listed but not in the repository"], &place);
    }
}

#[test]
fn check11_masks_a_value_in_the_name_of_a_material_not_listed() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write(&format!("materials/{v}.txt"), format!("{v}\n"));
        fx.stage();
        let out = fx.run();
        assert_kind(&out, kind, 11, "FAIL", &[" is not in materials/SHA256SUMS"], &format!("materials/{}", kind.shown()));
    }
}

#[test]
fn check12_masks_a_value_in_a_cell_of_the_provenance_table() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write("materials/licenses/provenance.tsv", format!("path\tkind\tgame\tmade_with\tlicense\n{v}\tpicture\tg\tby hand\tours\n"));
        fx.stage();
        let out = fx.run();
        let rest = ["materials/licenses/provenance.tsv:2 ", " is not in materials/SHA256SUMS"];
        match kind {
            // Mail addresses are allowed under materials/licenses/ (G17 section 5, check 3), so
            // check 3 does not name this place; the mark is there all the same.
            Kind::Mail => assert_place(&out, &kind.secrets(), kind.mark(), 12, "FAIL", &rest, None),
            _ => assert_kind(&out, kind, 12, "FAIL", &rest, &format!("materials/licenses/provenance.tsv:2 {}", kind.finding())),
        }
    }
}

#[test]
fn check12_masks_a_value_in_a_listed_path_without_a_row() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write(&format!("materials/{v}.txt"), "a\n");
        fx.write("materials/SHA256SUMS", format!("{}  materials/{v}.txt\n", sha256(b"a\n")));
        fx.write("materials/licenses/provenance.tsv", "path\tkind\tgame\tmade_with\tlicense\n");
        fx.stage();
        let out = fx.run();
        let place = format!("materials/SHA256SUMS:1 {}", kind.finding());
        assert_kind(&out, kind, 12, "FAIL", &[" has no row in materials/licenses/provenance.tsv"], &place);
    }
}

fn third_party(row: &str) -> String {
    format!("path\tsha256\tsource\tpath_in_crate\tlicense\n{row}\n")
}

#[test]
fn check13_masks_a_value_in_a_path_of_the_third_party_list() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write("docs/third-party.tsv", third_party(&format!("{v}.js\t{}\tfake 1.0.0\tjs/a.js\tMIT", "0".repeat(64))));
        fx.stage();
        let out = fx.run();
        let place = format!("docs/third-party.tsv:2 {}", kind.finding());
        assert_kind(&out, kind, 13, "FAIL", &[" is not in the repository"], &place);
    }
}

#[test]
fn check13_masks_a_value_in_the_path_inside_the_source() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        let script = "// a\n";
        let source = fx.root.join("cargo/registry/src/index-test/fake-1.0.0/js");
        std::fs::create_dir_all(&source).unwrap();
        std::fs::write(source.join("other.js"), script).unwrap();
        fx.write("web/a.js", script);
        fx.write("web_en/a.js", script);
        fx.write("docs/third-party.tsv", third_party(&format!("web/a.js\t{}\tfake 1.0.0\t{v}.js\tMIT", sha256(script.as_bytes()))));
        fx.stage();
        let out = fx.run();
        let place = format!("docs/third-party.tsv:2 {}", kind.finding());
        assert_kind(&out, kind, 13, "FAIL", &[" is not in fake 1.0.0"], &place);
    }
}

#[test]
fn check13_masks_a_value_in_a_source_name_of_its_skipped_line() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        let script = "// a\n";
        fx.write("web/a.js", script);
        fx.write("web_en/a.js", script);
        fx.write("docs/third-party.tsv", third_party(&format!("web/a.js\t{}\t{v} 1.0.0\tjs/a.js\tMIT", sha256(script.as_bytes()))));
        fx.stage();
        let out = fx.run();
        let place = format!("docs/third-party.tsv:2 {}", kind.finding());
        assert_kind(&out, kind, 13, "SKIPPED", &["not on this machine to compare with: "], &place);
    }
}

// ---------------------------------------------------------------------------------------------
// Checks 14 and 15: commits and session notes

#[test]
fn check14_masks_a_value_in_a_commit_id() {
    let fx = Fx::new();
    fx.start();
    fx.write("x.txt", "x\n");
    let id = fx.commit("Add x\n\nNo trailers.\n");
    let short = id[..7].to_string();
    // The listed word is that short commit id; a staged file names it, so check 4 finds it.
    fx.words(&[short.clone()]);
    fx.write("ids.txt", format!("{short}\n"));
    fx.stage();
    let out = fx.run();
    let rest = format!("commit {MARK_WORD}: does not end with exactly the two trailers");
    assert_place(&out, &[short], MARK_WORD, 14, "FAIL", &[&rest], Some((4, "ids.txt:1 private word")));
}

/// A commit whose `Session:` trailer names a notes file whose name is the listed word of
/// digits; that file does not exist and `docs/SESSIONS.csv` has no row for it.
fn digit_session() -> (Fx, String, Out) {
    let fx = Fx::new();
    fx.start();
    fx.words(&[digit_word()]);
    fx.write("x.txt", "x\n");
    let id = fx.commit(&format!("Add x\n\nA made-up commit.\n\nTool: Air\nSession: docs/air-sessions/{}.md\n", digit_word()));
    let out = fx.run();
    (fx, id, out)
}

#[test]
fn check14_masks_a_value_in_the_session_file_of_a_commit() {
    let (_fx, id, out) = digit_session();
    let rest = format!("commit {}: docs/air-sessions/{MARK_WORD}.md does not exist", &id[..7]);
    let place = format!("message of commit {}:6 private word", &id[..7]);
    assert_place(&out, &[digit_word()], MARK_WORD, 14, "FAIL", &[&rest], Some((4, &place)));
}

#[test]
fn check15_masks_a_value_in_a_session_named_by_commits() {
    let (_fx, id, out) = digit_session();
    let rest = format!("docs/air-sessions/{MARK_WORD}.md is named by commits but has no row in docs/SESSIONS.csv");
    let place = format!("message of commit {}:6 private word", &id[..7]);
    assert_place(&out, &[digit_word()], MARK_WORD, 15, "FAIL", &[&rest], Some((4, &place)));
}

fn sessions(rows: &[String]) -> String {
    let mut s = "session,started,tool,repository,parts\n".to_string();
    for r in rows {
        s += &format!("{r}\n");
    }
    s
}

#[test]
fn check15_masks_a_value_in_the_session_cell_of_sessions_csv() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write("docs/SESSIONS.csv", sessions(&[format!("{v},2026-01-01,Air,r,1")]));
        fx.stage();
        let out = fx.run();
        // A home path runs to the white space and an address takes `.md` into its domain; a word
        // and a token end before the `.md`.
        let ending = if matches!(kind, Kind::Word | Kind::Key) { ".md" } else { "" };
        let rest = format!("docs/air-sessions/{}{ending} does not exist", kind.shown());
        assert_kind(&out, kind, 15, "FAIL", &[&rest], &format!("docs/SESSIONS.csv:2 {}", kind.finding()));
    }
}

#[test]
fn check15_masks_a_value_in_the_parts_cell_of_sessions_csv() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write("docs/air-sessions/05.md", "# Notes\n");
        fx.write("docs/SESSIONS.csv", sessions(&[format!("05,2026-01-01,Air,r,{v}")]));
        fx.stage();
        let out = fx.run();
        let rest = format!("parts {} in docs/SESSIONS.csv", kind.shown());
        assert_kind(&out, kind, 15, "FAIL", &[&rest], &format!("docs/SESSIONS.csv:2 {}", kind.finding()));
    }
}

#[test]
fn check15_masks_a_value_in_a_commit_cell_of_the_notes_table() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write("docs/air-sessions/05.md", format!("| Part | Step | Commit | Change |\n|---|---|---|---|\n| 1 | G0 | {v} | x |\n\n## Part 1\n"));
        fx.write("docs/SESSIONS.csv", sessions(&["05,2026-01-01,Air,r,1".to_string()]));
        fx.stage();
        let out = fx.run();
        let rest = format!("row 1 names {}, the commit there is ", kind.shown());
        assert_kind(&out, kind, 15, "FAIL", &[&rest], &format!("docs/air-sessions/05.md:3 {}", kind.finding()));
    }
}

#[test]
fn check15_masks_a_value_in_a_session_name_of_its_ok_line() {
    for kind in KINDS {
        let fx = Fx::new();
        let v = kind.value();
        fx.write("docs/air-sessions/05.md", "| Part | Step | Commit | Change |\n|---|---|---|---|\n| 1 | G0 | this commit | x |\n\n## Part 1\n");
        fx.write(&format!("docs/air-sessions/{v}.md"), "# Notes\n");
        fx.write("docs/SESSIONS.csv", sessions(&["05,2026-01-01,Air,r,1".to_string(), format!("{v},2026-01-01,Air,r,0")]));
        fx.commit(&trailers("Start"));
        let out = fx.run();
        let rest = format!("{}: 0 parts", kind.shown());
        assert_kind(&out, kind, 15, "ok", &["1 commits; 05: 1 parts, ", &rest], &format!("docs/SESSIONS.csv:3 {}", kind.finding()));
    }
}

// ---------------------------------------------------------------------------------------------
// Check 16: the README

#[test]
fn check16_masks_a_value_in_a_path_the_readme_names() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write("docs/a.md", "a\n");
        fx.write("README.md", format!("See `docs/{v}.md`.\n"));
        fx.stage();
        let out = fx.run();
        let place = format!("README.md:1 {}", kind.finding());
        assert_kind(&out, kind, 16, "FAIL", &["README.md:1 names docs/", ", which is not in the repository"], &place);
    }
}

#[test]
fn check16_masks_a_value_in_the_name_of_a_wasm_file() {
    for kind in KINDS {
        let fx = Fx::new();
        fx.start();
        let v = kind.value();
        fx.write("README.md", "A made-up line.\n");
        fx.write(&format!("web/{v}.wasm"), format!("\0asm {v}"));
        fx.stage();
        let out = fx.run();
        assert_kind(&out, kind, 16, "FAIL", &["no SHA-256 of web/", " after its name"], &format!("web/{}", kind.shown()));
    }
}

#[test]
fn check16_masks_a_value_in_the_start_of_a_sha256_value() {
    // This place prints hex letters only, so only a listed word of hex letters can stand there.
    let fx = Fx::new();
    fx.start();
    fx.words(&[hex_word()]);
    fx.write("README.md", format!("A value: `{}{}`.\n", hex_word(), &"0123456789abcdef".repeat(4)[..56]));
    fx.stage();
    let out = fx.run();
    let rest = format!("a SHA-256 that is none of the files the README gives values for ({MARK_WORD}0123...)");
    assert_place(&out, &[hex_word()], MARK_WORD, 16, "FAIL", &[&rest], Some((4, "README.md:1 private word")));
}

// ---------------------------------------------------------------------------------------------
// The standard error, and lines without a value

#[test]
fn an_error_line_with_a_listed_word_and_a_home_path_is_masked() {
    // The folder of the repository holds the listed word and, after it, a home path, and a broken
    // index makes git fail. The words of git's message differ between git versions, so this test
    // does not look for them: it asks git, run as the program runs it, what it says, and checks
    // the marks against that, whatever git says.
    let fx = Fx::in_folder(&format!("{} x/{}/alex/repo", word(), ["ho", "me"].concat()));
    fx.start();
    std::fs::write(fx.dir.join(".git/index"), "DIRC").unwrap();
    let git_dir = fx.dir.join(".git");
    let out = fx.run_with(&[("GIT_DIR", git_dir.clone())]);
    assert_eq!(out.code, Some(2), "{}", out.show());
    assert_eq!(out.stdout, "", "{}", out.show());
    let all = format!("{}{}", out.stdout, out.stderr).to_ascii_lowercase();
    assert!(!all.contains(&word()) && !all.contains("alex"), "a value came out\n{}", out.show());

    // What git itself says about the broken index, with GIT_DIR a whole path as above.
    let git = Command::new("git").arg("-C").arg(&fx.dir).args(["ls-files", "-s", "-z"]).env("GIT_DIR", &git_dir).output().unwrap();
    let said = String::from_utf8_lossy(&git.stderr).to_ascii_lowercase();
    println!("git says: {}\nthe program wrote: {}", said.trim(), out.stderr.trim());
    // Each value that git names comes out as its mark. When the temporary folder itself starts
    // under a home folder, the whole path is one home path, and the word is inside its mark.
    let root_is_home = !home_paths(fx.root.to_string_lossy().as_bytes(), false).is_empty();
    if said.contains("alex") {
        assert!(out.stderr.contains(&format!("x{MARK_HOME}")), "git names the home path\n{}", out.show());
    }
    if said.contains(&word()) && !root_is_home {
        assert!(out.stderr.contains(MARK_WORD), "git names the listed word\n{}", out.show());
    }
    if said.contains(&format!("{} x/", word())) && !root_is_home {
        assert!(out.stderr.contains(&format!("{MARK_WORD} x{MARK_HOME}")), "git names the folder\n{}", out.show());
    }
}

#[test]
fn lines_without_a_value_are_written_as_the_library_gives_them() {
    let fx = Fx::new();
    fx.start();
    fx.write("web/a.txt", "a\n");
    fx.stage();
    let out = fx.run();
    let opts = Options { repo: fx.dir.clone(), words: Some(fx.root.join("words.txt")), cargo_home: Some(fx.root.join("cargo")), toolchain: None };
    let lines = run(&opts).unwrap();
    assert_eq!(out.stdout, report(&lines));
    assert!(!out.stdout.contains('['), "{}", out.show());
    assert_eq!(out.stderr, "");
    assert_eq!(out.code, Some(1));
}

#[test]
fn the_usage_line_is_written_as_before() {
    let fx = Fx::new();
    let out = Command::new(PROGRAM).arg("--nothing").current_dir(&fx.dir).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stderr), "usage: repo-check [--words FILE]\n");
    assert_eq!(out.stdout, b"");
    assert_eq!(out.status.code(), Some(2));
}
