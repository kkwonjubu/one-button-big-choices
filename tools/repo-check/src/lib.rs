//! The repository check of G17 (docs/spec/G17_readme_close.md, section 5).
//!
//! It reads the files that git has in its index (the tracked and the staged files), every file
//! version of every commit of `HEAD` and every commit message, through the `git` program. It
//! changes nothing. Each of the 16 checks gives one line: `ok`, `FAIL` with the places, or
//! `SKIPPED` with the reason. A value found by group A (private data) is never printed: only its
//! place, its line and its kind. Check 4 also reads every path of the index and of the history
//! (docs/spec/G21_repo_check_paths.md); a listed word in a path is hidden by its mark in the place.
//!
//! The checks make their texts from what they read, and such a text can hold a value of group A
//! (a listed word in a file name or in a cell of a table, for example). So the program writes
//! every line through [`mask`], which puts a mark of its kind in place of each such value.
//!
//! The patterns of group A are put together from pieces, so that this source does not hold them.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

// ---------------------------------------------------------------------------------------------
// The lists the command holds by name

/// The two web sets.
pub const WEB_SETS: [&str; 2] = ["web", "web_en"];

/// Files that may stand in one web set alone, with the reason (check 5). Empty: both sets hold
/// the same files (G14).
pub const ONE_SET_ONLY: &[(&str, &str)] = &[];

/// Files of a web set that differ between the two sets (check 6): the pages written here, each in
/// the language of its set, and the game `.wasm` files, each built for one language.
pub const DIFFERING: &[&str] = &[
    "index.html",
    "board.html",
    "licenses.html",
    "gold-and-gone/index.html",
    "frontline-swap/index.html",
    "gold-and-gone/gold_and_gone.wasm",
    "frontline-swap/frontline_swap.wasm",
    // The captures of G18: each shows the words of its language, each byte-same to its file under
    // materials/captures/ of that language.
    // The preview clip of each game on the menu page.
    "demo/gold-keeper.mp4",
    "demo/frontline-swap.mp4",
    // The poster of each game on the menu page, the first frame of its clip.
    "demo/gold-keeper.jpg",
    "demo/frontline-swap.jpg",
    // The loading cover of each game page.
    "gold-and-gone/assets/cover.jpg",
    "frontline-swap/assets/cover.jpg",
];

/// Files of a web set written here (check 7): the pages, the scripts and the game `.wasm` files.
pub const WRITTEN_HERE: &[&str] = &[
    "index.html",
    "board.html",
    "licenses.html",
    "gold-and-gone/index.html",
    "frontline-swap/index.html",
    "gold-and-gone/gold_and_gone.wasm",
    "frontline-swap/frontline_swap.wasm",
    "shared/booth.js",
    "shared/local_store.js",
    "shared/menu_board.js",
    "shared/shell.js",
    "shared/sound_wake.js",
];

/// A place where Hangul may stand in a text file (check 10).
#[derive(Debug, Clone, Copy)]
pub enum Place {
    /// Every file under this folder.
    Folder(&'static str),
    /// Every file whose name ends so.
    NameEnd(&'static str),
    /// Every file under this folder whose name ends so.
    FolderNameEnd(&'static str, &'static str),
    /// Every file that is byte-same to a file under `materials/`.
    SameAsMaterial,
}

/// The places of check 10, held once. A later step that needs a new place adds it here and says
/// so in its part of the session notes.
pub const HANGUL_PLACES: &[(Place, &str)] = &[
    (Place::Folder("docs/spec/"), "the specs"),
    (Place::Folder("materials/"), "the materials"),
    (Place::NameEnd("_ko.tsv"), "the Korean word files"),
    (Place::FolderNameEnd("web/", ".html"), "the pages of the Korean set"),
    (Place::SameAsMaterial, "files byte-same to a file under materials/"),
];

/// The 8 headings of the README (G0 section 2.3), in their order. Sub-headings (`###`) may stand
/// between them.
pub const README_HEADINGS: [&str; 8] = [
    "# One Button, Big Choices: Gold and Gone & Frontline Swap",
    "## What the two games are",
    "## Run it",
    "## Check it",
    "## Build the web files",
    "## How it was built",
    "## Materials",
    "## Licenses",
];

/// The length limits of the README (G17 section 1).
pub const README_MAX_LINES: usize = 150;
pub const README_MAX_WORDS_TO_RUN_IT: usize = 250;
pub const README_MAX_WORDS: usize = 900;

/// The art line of G1 section 5, letter for letter.
pub const ART_LINE: &str = "The game art was made with AI image tools and image scripts; the loading covers and preview posters are screen captures of the games.";

/// The Riot Games notice of G16 section 2, letter for letter.
pub const RIOT: &str = "This game bundle isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.";

/// The files under `materials/` that `SHA256SUMS` does not list (check 11): the list itself, the
/// provenance table and the three license texts next to it.
pub const MATERIALS_LIST: &str = "materials/SHA256SUMS";
pub const PROVENANCE: &str = "materials/licenses/provenance.tsv";
pub const MATERIALS_LICENSES: &str = "materials/licenses/";
pub const MATERIALS_LICENSE_TEXTS: usize = 3;

pub const THIRD_PARTY: &str = "docs/third-party.tsv";
pub const SESSIONS: &str = "docs/SESSIONS.csv";
pub const NOTES: &str = "docs/air-sessions/";

// ---------------------------------------------------------------------------------------------
// Options and results

/// A toolchain: its version as `rustc --version` gives it (without the word `rustc`) and its folder.
#[derive(Debug, Clone)]
pub struct Toolchain {
    pub version: String,
    pub sysroot: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct Options {
    /// The top folder of the repository.
    pub repo: PathBuf,
    /// The private word list (check 4), a file outside the repository.
    pub words: Option<PathBuf>,
    /// The cargo home with the package registry (check 13); found by itself when not given.
    pub cargo_home: Option<PathBuf>,
    /// The toolchain (check 13); found by itself from `rustc` when not given.
    pub toolchain: Option<Toolchain>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    Fail,
    Skipped,
}

#[derive(Debug, Clone)]
pub struct Line {
    pub number: usize,
    pub name: &'static str,
    pub status: Status,
    /// For `ok` a short summary, for `FAIL` the places, for `SKIPPED` the reason.
    pub text: String,
}

impl Line {
    fn new(number: usize, name: &'static str, mut problems: Vec<String>, summary: String) -> Line {
        let mut seen = HashSet::new();
        problems.retain(|p| seen.insert(p.clone()));
        if problems.is_empty() {
            Line { number, name, status: Status::Ok, text: summary }
        } else {
            Line { number, name, status: Status::Fail, text: list(&problems) }
        }
    }

    fn skipped(number: usize, name: &'static str, reason: String) -> Line {
        Line { number, name, status: Status::Skipped, text: reason }
    }
}

/// At most 25 places in one line, then how many more.
fn list(items: &[String]) -> String {
    const MOST: usize = 25;
    let mut out = items.iter().take(MOST).cloned().collect::<Vec<_>>().join("; ");
    if items.len() > MOST {
        out.push_str(&format!("; and {} more", items.len() - MOST));
    }
    out
}

/// The printed lines: one for each check, then the count.
pub fn report(lines: &[Line]) -> String {
    let mut out = String::new();
    for l in lines {
        let word = match l.status {
            Status::Ok => "ok",
            Status::Fail => "FAIL",
            Status::Skipped => "SKIPPED",
        };
        out.push_str(&format!("{word} {:>2} {}: {}\n", l.number, l.name, l.text));
    }
    let count = |s: Status| lines.iter().filter(|l| l.status == s).count();
    out.push_str(&format!("{} checks: {} ok, {} FAIL, {} SKIPPED\n", lines.len(), count(Status::Ok), count(Status::Fail), count(Status::Skipped)));
    out
}

// ---------------------------------------------------------------------------------------------
// Reading the repository through git

fn git(repo: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git").arg("-C").arg(repo).args(args).output().map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !out.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(out.stdout)
}

/// The contents of git objects, read with one `git cat-file --batch`.
fn read_objects(repo: &Path, ids: &[String]) -> Result<HashMap<String, Vec<u8>>, String> {
    let mut map = HashMap::new();
    if ids.is_empty() {
        return Ok(map);
    }
    let mut child = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("git cat-file: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("git cat-file: no input")?;
    let input: String = ids.iter().map(|i| format!("{i}\n")).collect();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(input.as_bytes());
    });
    let mut out = Vec::new();
    child.stdout.take().ok_or("git cat-file: no output")?.read_to_end(&mut out).map_err(|e| e.to_string())?;
    let _ = writer.join();
    if !child.wait().map_err(|e| e.to_string())?.success() {
        return Err("git cat-file failed".into());
    }
    let mut pos = 0;
    for id in ids {
        let end = out[pos..].iter().position(|&b| b == b'\n').ok_or("git cat-file: short answer")? + pos;
        let head = String::from_utf8_lossy(&out[pos..end]).to_string();
        let parts: Vec<&str> = head.split(' ').collect();
        if parts.len() != 3 {
            return Err(format!("git cat-file: {head}"));
        }
        let size: usize = parts[2].parse().map_err(|_| format!("git cat-file: {head}"))?;
        let start = end + 1;
        if start + size > out.len() {
            return Err("git cat-file: short answer".into());
        }
        map.insert(id.clone(), out[start..start + size].to_vec());
        pos = start + size + 1;
    }
    Ok(map)
}

/// One file of the index.
#[derive(Debug, Clone)]
pub struct File {
    pub id: String,
    pub bytes: Vec<u8>,
}

/// One commit of `HEAD`, oldest first.
#[derive(Debug, Clone)]
pub struct Commit {
    pub id: String,
    pub message: String,
}

/// A file version of a commit that is not in the index as it is (same path, same bytes).
#[derive(Debug, Clone)]
pub struct Version {
    pub path: String,
    pub id: String,
    /// The first commit that holds it.
    pub commit: String,
}

pub struct Repo {
    pub files: BTreeMap<String, File>,
    pub commits: Vec<Commit>,
    pub versions: Vec<Version>,
    version_bytes: HashMap<String, Vec<u8>>,
    /// The index differs from `HEAD` (or there is no commit yet): a commit is being made.
    pub before_commit: bool,
    /// The paths whose staged state differs from `HEAD`.
    pub staged: BTreeSet<String>,
}

impl Repo {
    pub fn read(repo: &Path) -> Result<Repo, String> {
        // The index: "mode id stage<TAB>path<NUL>".
        let mut entries = Vec::new();
        for item in git(repo, &["ls-files", "-s", "-z"])?.split(|&b| b == 0) {
            if item.is_empty() {
                continue;
            }
            let item = String::from_utf8_lossy(item).to_string();
            let (head, path) = item.split_once('\t').ok_or("git ls-files: no tab")?;
            let parts: Vec<&str> = head.split(' ').collect();
            if parts.len() != 3 || parts[0] == "160000" {
                continue;
            }
            entries.push((path.to_string(), parts[1].to_string()));
        }
        let ids: Vec<String> = entries.iter().map(|(_, id)| id.clone()).collect::<BTreeSet<_>>().into_iter().collect();
        let mut contents = read_objects(repo, &ids)?;
        let mut files = BTreeMap::new();
        for (path, id) in entries {
            let bytes = contents.get(&id).cloned().ok_or("git cat-file: missing object")?;
            files.insert(path, File { id, bytes });
        }
        contents.clear();

        let has_head = Command::new("git").arg("-C").arg(repo).args(["rev-parse", "--verify", "-q", "HEAD^{commit}"]).output().map(|o| o.status.success()).unwrap_or(false);
        let mut commits = Vec::new();
        let mut versions = Vec::new();
        let mut staged = BTreeSet::new();
        if has_head {
            let ids: Vec<String> = String::from_utf8_lossy(&git(repo, &["rev-list", "--reverse", "HEAD"])?).lines().map(str::to_string).collect();
            let objects = read_objects(repo, &ids)?;
            let mut seen: HashSet<(String, String)> = files.iter().map(|(p, f)| (p.clone(), f.id.clone())).collect();
            for id in &ids {
                let raw = String::from_utf8_lossy(objects.get(id).ok_or("git cat-file: missing commit")?).to_string();
                let message = raw.split_once("\n\n").map(|(_, m)| m.to_string()).unwrap_or_default();
                commits.push(Commit { id: id.clone(), message });
                for item in git(repo, &["ls-tree", "-r", "-z", id])?.split(|&b| b == 0) {
                    if item.is_empty() {
                        continue;
                    }
                    let item = String::from_utf8_lossy(item).to_string();
                    let (head, path) = item.split_once('\t').ok_or("git ls-tree: no tab")?;
                    let parts: Vec<&str> = head.split(' ').collect();
                    if parts.len() != 3 || parts[1] != "blob" {
                        continue;
                    }
                    if seen.insert((path.to_string(), parts[2].to_string())) {
                        versions.push(Version { path: path.to_string(), id: parts[2].to_string(), commit: id.clone() });
                    }
                }
            }
            for item in git(repo, &["diff", "--cached", "--name-only", "-z"])?.split(|&b| b == 0) {
                if !item.is_empty() {
                    staged.insert(String::from_utf8_lossy(item).to_string());
                }
            }
        }
        let index_ids: HashSet<&String> = files.values().map(|f| &f.id).collect();
        let wanted: Vec<String> = versions.iter().map(|v| v.id.clone()).filter(|id| !index_ids.contains(id)).collect::<BTreeSet<_>>().into_iter().collect();
        let mut version_bytes = read_objects(repo, &wanted)?;
        for f in files.values() {
            if versions.iter().any(|v| v.id == f.id) && !version_bytes.contains_key(&f.id) {
                version_bytes.insert(f.id.clone(), f.bytes.clone());
            }
        }
        let before_commit = !has_head || !staged.is_empty();
        Ok(Repo { files, commits, versions, version_bytes, before_commit, staged })
    }

    fn bytes_of_version(&self, v: &Version) -> &[u8] {
        self.version_bytes.get(&v.id).map(Vec::as_slice).unwrap_or(&[])
    }

    fn text(&self, path: &str) -> Option<String> {
        self.files.get(path).map(|f| String::from_utf8_lossy(&f.bytes).to_string())
    }

    fn has_path(&self, path: &str) -> bool {
        let folder = if path.ends_with('/') { path.to_string() } else { format!("{path}/") };
        self.files.contains_key(path) || self.files.range(folder.clone()..).next().is_some_and(|(p, _)| p.starts_with(&folder))
    }
}

// ---------------------------------------------------------------------------------------------
// Small helpers

fn short(id: &str) -> &str {
    &id[..id.len().min(7)]
}

fn extension(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default()
}

/// Pictures, clips, sounds and fonts.
pub fn is_media(path: &str) -> bool {
    matches!(
        extension(path).as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "ogg" | "wav" | "mp3" | "m4a" | "flac" | "mp4" | "webm" | "mov" | "otf" | "ttf" | "woff" | "woff2"
    )
}

pub fn is_wasm(path: &str) -> bool {
    extension(path) == "wasm"
}

/// The line of a byte place, counted from 1.
fn line_of(bytes: &[u8], at: usize) -> usize {
    bytes[..at.min(bytes.len())].iter().filter(|&&b| b == b'\n').count() + 1
}

/// Every place of `needle` in `hay`.
pub fn find_all(hay: &[u8], needle: &[u8]) -> Vec<usize> {
    let mut out = Vec::new();
    if needle.is_empty() || hay.len() < needle.len() {
        return out;
    }
    let last = hay.len() - needle.len();
    let mut i = 0;
    while i <= last {
        match hay[i..=last].iter().position(|&b| b == needle[0]) {
            None => break,
            Some(p) => {
                let at = i + p;
                if &hay[at..at + needle.len()] == needle {
                    out.push(at);
                }
                i = at + 1;
            }
        }
    }
    out
}

/// SHA-256 (FIPS 180-4), as lower-case hex.
pub fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
        0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            v = [t1.wrapping_add(s0.wrapping_add(maj)), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

// ---------------------------------------------------------------------------------------------
// Group A: private data

/// The three home folder beginnings of G0 check 3, put together from pieces.
fn home_beginnings() -> [(Vec<u8>, bool); 3] {
    let users = ["/", "Us", "ers", "/"].concat();
    let home = ["/", "ho", "me", "/"].concat();
    let windows = ["C:", "\\", "Us", "ers", "\\"].concat();
    [(users.into_bytes(), true), (home.into_bytes(), false), (windows.into_bytes(), false)]
}

/// Check 1 in one file: the places of home paths.
pub fn home_paths(bytes: &[u8], wasm: bool) -> Vec<usize> {
    let mut out = Vec::new();
    for (start, bare_counts_in_wasm) in home_beginnings() {
        for at in find_all(bytes, &start) {
            let next = bytes.get(at + start.len()).copied();
            if next.is_some_and(|b| b.is_ascii_alphanumeric()) || (wasm && bare_counts_in_wasm) {
                out.push(at);
            }
        }
    }
    out.sort();
    out
}

/// Check 1 in a line of text, with the end of each home path: it runs from its beginning to the
/// next white space or the next of the characters that stand around a path in a line.
fn home_spans(bytes: &[u8]) -> Vec<(usize, usize)> {
    let beginnings = home_beginnings();
    home_paths(bytes, false)
        .into_iter()
        .map(|at| {
            let skip = beginnings.iter().find(|(start, _)| bytes[at..].starts_with(start)).map_or(1, |(start, _)| start.len());
            let from = at + skip;
            let end = bytes[from..].iter().position(|b| b.is_ascii_whitespace() || b"\"'`<>()[]{}:;,|".contains(b)).map_or(bytes.len(), |p| from + p);
            (at, end)
        })
        .collect()
}

struct TokenRule {
    start: String,
    least: usize,
    class: fn(u8) -> bool,
}

fn alnum(b: u8) -> bool {
    b.is_ascii_alphanumeric()
}
fn word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
fn token_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}
fn upper_digit(b: u8) -> bool {
    b.is_ascii_uppercase() || b.is_ascii_digit()
}
fn letter(b: u8) -> bool {
    b.is_ascii_alphabetic()
}
fn dash_alnum(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-'
}

/// The usual beginnings of access tokens, each with the least number of token letters after it.
fn token_rules() -> Vec<TokenRule> {
    let mut rules = Vec::new();
    for kind in ["p", "o", "u", "s", "r"] {
        rules.push(TokenRule { start: ["gh", kind, "_"].concat(), least: 36, class: alnum });
    }
    rules.push(TokenRule { start: ["git", "hub", "_pat_"].concat(), least: 22, class: word_char });
    rules.push(TokenRule { start: ["gl", "pat-"].concat(), least: 20, class: token_char });
    for kind in ["b", "p", "a", "r", "s"] {
        rules.push(TokenRule { start: ["xo", "x", kind, "-"].concat(), least: 10, class: dash_alnum });
    }
    rules.push(TokenRule { start: ["AK", "IA"].concat(), least: 16, class: upper_digit });
    rules.push(TokenRule { start: ["AS", "IA"].concat(), least: 16, class: upper_digit });
    rules.push(TokenRule { start: ["AI", "za"].concat(), least: 35, class: token_char });
    rules.push(TokenRule { start: ["s", "k-"].concat(), least: 32, class: token_char });
    rules.push(TokenRule { start: ["h", "f_"].concat(), least: 30, class: letter });
    rules.push(TokenRule { start: ["np", "m_"].concat(), least: 36, class: alnum });
    rules
}

/// Check 2 in one file: the places of private key headers and access tokens.
pub fn keys_and_tokens(bytes: &[u8]) -> Vec<usize> {
    let mut out: Vec<usize> = key_spans(bytes).into_iter().map(|(at, _)| at).collect();
    out.sort();
    out
}

/// Check 2 in one file, with the end of each private key header and access token.
fn key_spans(bytes: &[u8]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let begin = ["-----", "BEG", "IN "].concat().into_bytes();
    let end = ["PRIV", "ATE KEY", "-----"].concat().into_bytes();
    for at in find_all(bytes, &begin) {
        let rest = &bytes[at + begin.len()..bytes.len().min(at + begin.len() + 40)];
        if let Some(p) = find_all(rest, &end).first() {
            if rest[..*p].iter().all(|b| b.is_ascii_uppercase() || *b == b' ') {
                out.push((at, at + begin.len() + p + end.len()));
            }
        }
    }
    for rule in token_rules() {
        for at in find_all(bytes, rule.start.as_bytes()) {
            if at > 0 && bytes[at - 1].is_ascii_alphanumeric() {
                continue;
            }
            let tail = bytes[at + rule.start.len()..].iter().take_while(|b| (rule.class)(**b)).count();
            if tail >= rule.least {
                out.push((at, at + rule.start.len() + tail));
            }
        }
    }
    out
}

/// Check 2 on a file name: `.env` files and key files.
pub fn key_file_name(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let env = [".", "env"].concat();
    name == env || name.starts_with(&format!("{env}.")) || name.ends_with(&[".", "pem"].concat()) || name.ends_with(&[".", "key"].concat())
}

fn local_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"._%+-".contains(&b)
}

/// Check 3 in one file: the places of mail addresses. `strict` is the narrower form for
/// pictures, clips, sounds and fonts: at least 3 characters before the `@`, a first domain part of
/// at least 3 and an ending of at least 2 small letters.
pub fn mail_addresses(bytes: &[u8], strict: bool) -> Vec<usize> {
    mail_spans(bytes, strict).into_iter().map(|(_, at, _)| at).collect()
}

/// Check 3 in one file, with each whole address: the first letter of its local part, its `@` and
/// the end of its domain.
fn mail_spans(bytes: &[u8], strict: bool) -> Vec<(usize, usize, usize)> {
    let mut out = Vec::new();
    for (at, _) in bytes.iter().enumerate().filter(|(_, b)| **b == b'@') {
        let local = bytes[..at].iter().rev().take_while(|b| local_char(**b)).count();
        if local < if strict { 3 } else { 1 } {
            continue;
        }
        let domain: Vec<u8> = bytes[at + 1..].iter().copied().take_while(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'.').collect();
        let domain = String::from_utf8_lossy(&domain).trim_end_matches(['.', '-']).to_string();
        let labels: Vec<&str> = domain.split('.').collect();
        if labels.len() < 2 || labels.iter().any(|l| l.is_empty()) {
            continue;
        }
        let first = labels[0].len();
        let ending = labels[labels.len() - 1];
        let ending_ok = ending.len() >= 2 && if strict { ending.bytes().all(|b| b.is_ascii_lowercase()) } else { ending.bytes().all(|b| b.is_ascii_alphabetic()) };
        if first >= if strict { 3 } else { 1 } && ending_ok {
            out.push((at - local, at, at + 1 + domain.len()));
        }
    }
    out
}

/// The private word list: one word for each line, letter case folded.
pub fn read_word_list(path: &Path) -> Result<Vec<Vec<u8>>, String> {
    let text = fs::read(path).map_err(|_| "the word list cannot be read".to_string())?;
    let words: Vec<Vec<u8>> = String::from_utf8_lossy(&text).lines().map(|l| l.trim().as_bytes().to_ascii_lowercase()).filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return Err("the word list holds no word".into());
    }
    Ok(words)
}

/// Check 4 in one file: the places of listed words. In pictures, clips, sounds and fonts a word
/// counts only when no letter stands right before or after it. In `LICENSE` the holder line is
/// left out.
pub fn private_words(bytes: &[u8], words: &[Vec<u8>], media: bool, license: bool) -> Vec<usize> {
    let mut out: Vec<usize> = word_spans(bytes, words, media, license).into_iter().map(|(at, _)| at).collect();
    out.sort();
    out.dedup();
    out
}

/// Check 4 in one file, with the end of each listed word.
fn word_spans(bytes: &[u8], words: &[Vec<u8>], media: bool, license: bool) -> Vec<(usize, usize)> {
    let lower = bytes.to_ascii_lowercase();
    let holder = if license { holder_line(bytes) } else { None };
    let mut out = Vec::new();
    for word in words {
        for at in find_all(&lower, word) {
            if media {
                let before = at > 0 && lower[at - 1].is_ascii_alphabetic();
                let after = lower.get(at + word.len()).is_some_and(|b| b.is_ascii_alphabetic());
                if before || after {
                    continue;
                }
            }
            if holder.is_some_and(|(a, b)| at >= a && at < b) {
                continue;
            }
            out.push((at, at + word.len()));
        }
    }
    out
}

/// The byte range of the holder line of the MIT License: the line that starts with `Copyright`.
fn holder_line(bytes: &[u8]) -> Option<(usize, usize)> {
    let mut start = 0;
    for line in bytes.split(|&b| b == b'\n') {
        if line.starts_with(b"Copyright") {
            return Some((start, start + line.len()));
        }
        start += line.len() + 1;
    }
    None
}

/// Where a file version may hold mail addresses: the license texts under `materials/licenses/`,
/// their duplicates, the licenses pages and the Rust notice file.
fn mail_allowed(path: &str, id: &str, license_ids: &HashSet<String>) -> bool {
    if path.starts_with(MATERIALS_LICENSES) || license_ids.contains(id) {
        return true;
    }
    WEB_SETS.iter().any(|set| path == format!("{set}/licenses.html") || path == format!("{set}/licenses-rust-std.html"))
}

fn group_a(repo: &Repo, words: Option<&Result<Vec<Vec<u8>>, String>>) -> Vec<Line> {
    let license_ids: HashSet<String> = repo
        .files
        .iter()
        .filter(|(p, _)| p.starts_with(MATERIALS_LICENSES))
        .map(|(_, f)| f.id.clone())
        .chain(repo.versions.iter().filter(|v| v.path.starts_with(MATERIALS_LICENSES)).map(|v| v.id.clone()))
        .collect();
    let word_list = match words {
        Some(Ok(list)) => Some(list.as_slice()),
        _ => None,
    };
    let (mut home, mut keys, mut mail, mut private) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut scan = |place: String, path: &str, id: &str, bytes: &[u8]| {
        let (media, wasm) = (is_media(path), is_wasm(path));
        for at in home_paths(bytes, wasm) {
            home.push(format!("{place}:{} home path", line_of(bytes, at)));
        }
        for at in keys_and_tokens(bytes) {
            keys.push(format!("{place}:{} key or token", line_of(bytes, at)));
        }
        if key_file_name(path) {
            keys.push(format!("{place} key file name"));
        }
        if !mail_allowed(path, id, &license_ids) {
            for at in mail_addresses(bytes, media) {
                mail.push(format!("{place}:{} mail address", line_of(bytes, at)));
            }
        }
        if let Some(list) = word_list {
            for at in private_words(bytes, list, media, path == "LICENSE") {
                private.push(format!("{place}:{} private word", line_of(bytes, at)));
            }
        }
    };
    for (path, f) in &repo.files {
        scan(path.clone(), path, &f.id, &f.bytes);
    }
    for v in &repo.versions {
        scan(format!("{} (commit {})", v.path, short(&v.commit)), &v.path, &v.id, repo.bytes_of_version(v));
    }
    for c in &repo.commits {
        scan(format!("message of commit {}", short(&c.id)), "", "", c.message.as_bytes());
    }
    // Check 4 on the paths (G21 2.1): every path of the index and every path in the tree of every
    // commit, each with the first commit that holds it when it is not in the index.
    let paths = all_paths(repo);
    if let Some(list) = word_list {
        for (path, commit) in &paths {
            if let Some(place) = path_with_word(path, *commit, list) {
                private.push(place);
            }
        }
    }
    let summary = format!("{} files, {} older file versions, {} commit messages", repo.files.len(), repo.versions.len(), repo.commits.len());
    let mut lines = vec![
        Line::new(1, "home paths", home, summary.clone()),
        Line::new(2, "keys and tokens", keys, summary.clone()),
        Line::new(3, "mail addresses outside the license texts", mail, summary.clone()),
    ];
    lines.push(match words {
        None => Line::skipped(4, "private words", "no word list given".into()),
        Some(Err(e)) => Line::new(4, "private words", vec![e.clone()], String::new()),
        Some(Ok(_)) => Line::new(4, "private words", private, format!("{summary}, {} paths, with the word list", paths.len())),
    });
    lines
}

/// Every path of the repository and of its history, taken whole (G21 2.1): the paths of the index
/// (the tracked and the staged files), then the paths of the trees of every commit that are not in
/// the index, each with the first commit that holds it (files since renamed or taken away).
fn all_paths(repo: &Repo) -> BTreeMap<&str, Option<&str>> {
    let mut paths: BTreeMap<&str, Option<&str>> = repo.files.keys().map(|p| (p.as_str(), None)).collect();
    // The older file versions come oldest commit first, so the first one of a path holds its
    // first commit.
    for v in &repo.versions {
        paths.entry(v.path.as_str()).or_insert(Some(v.commit.as_str()));
    }
    paths
}

/// Check 4 on one path (G21 2.1 and 2.2). A path is text: a listed word counts wherever it stands
/// in it, letter case not mattering, folder names included. The place names the path with each
/// listed word hidden by its mark and, for a path found in the history only, the commit; never
/// the word.
pub fn path_with_word(path: &str, commit: Option<&str>, words: &[Vec<u8>]) -> Option<String> {
    if word_spans(path.as_bytes(), words, false, false).is_empty() {
        return None;
    }
    let shown = mask(path, words);
    Some(match commit {
        None => format!("{shown} private word in the path"),
        Some(c) => format!("{shown} (commit {}) private word in the path", short(c)),
    })
}

// ---------------------------------------------------------------------------------------------
// Group B: the two web sets

fn set_files<'a>(repo: &'a Repo, set: &str) -> BTreeMap<String, &'a File> {
    let prefix = format!("{set}/");
    repo.files.iter().filter_map(|(p, f)| p.strip_prefix(&prefix).map(|rel| (rel.to_string(), f))).collect()
}

fn check5(repo: &Repo) -> Line {
    let a = set_files(repo, WEB_SETS[0]);
    let b = set_files(repo, WEB_SETS[1]);
    let mut problems = Vec::new();
    for (one, other, name) in [(&a, &b, WEB_SETS[0]), (&b, &a, WEB_SETS[1])] {
        for rel in one.keys().filter(|r| !other.contains_key(*r)) {
            if !ONE_SET_ONLY.iter().any(|(p, _)| p == rel) {
                problems.push(format!("{name}/{rel} is in one set alone"));
            }
        }
    }
    for (rel, _) in ONE_SET_ONLY {
        if a.contains_key(*rel) == b.contains_key(*rel) {
            problems.push(format!("{rel} is listed as in one set alone, but is in both or in neither"));
        }
    }
    Line::new(5, "web sets: the same file list", problems, format!("{} files in each set", a.len()))
}

fn check6(repo: &Repo) -> Line {
    let a = set_files(repo, WEB_SETS[0]);
    let b = set_files(repo, WEB_SETS[1]);
    let mut problems = Vec::new();
    let mut same = 0;
    for (rel, fa) in &a {
        let Some(fb) = b.get(rel) else { continue };
        let equal = fa.bytes == fb.bytes;
        if DIFFERING.contains(&rel.as_str()) {
            if equal {
                problems.push(format!("{rel} is listed as differing, but is byte-same in both sets"));
            }
        } else if equal {
            same += 1;
        } else {
            problems.push(format!("{rel} differs between the sets"));
        }
    }
    for rel in DIFFERING {
        if !a.contains_key(*rel) || !b.contains_key(*rel) {
            problems.push(format!("{rel} is listed as differing, but is not in both sets"));
        }
    }
    Line::new(6, "web sets: byte-same files", problems, format!("{same} files byte-same, {} listed as differing", DIFFERING.len()))
}

/// The third-party rows: path, SHA-256, source, path inside the source, license.
fn third_party_rows(repo: &Repo) -> Result<Vec<Vec<String>>, String> {
    let text = repo.text(THIRD_PARTY).ok_or(format!("{THIRD_PARTY} is missing"))?;
    let mut lines = text.lines();
    if lines.next() != Some("path\tsha256\tsource\tpath_in_crate\tlicense") {
        return Err(format!("{THIRD_PARTY}: the header is not path, sha256, source, path_in_crate, license"));
    }
    lines
        .filter(|l| !l.is_empty())
        .map(|l| {
            let cells: Vec<String> = l.split('\t').map(str::to_string).collect();
            if cells.len() == 5 {
                Ok(cells)
            } else {
                Err(format!("{THIRD_PARTY}: a row without 5 columns"))
            }
        })
        .collect()
}

fn check7(repo: &Repo) -> Line {
    let material_ids: HashSet<&String> = repo.files.iter().filter(|(p, _)| p.starts_with("materials/")).map(|(_, f)| &f.id).collect();
    let mut problems = Vec::new();
    let rows = third_party_rows(repo).unwrap_or_else(|e| {
        problems.push(e);
        Vec::new()
    });
    let third_ids: HashSet<&String> = rows.iter().filter_map(|r| repo.files.get(&r[0])).map(|f| &f.id).collect();
    let (mut own, mut material, mut third) = (0, 0, 0);
    for set in WEB_SETS {
        let files = set_files(repo, set);
        for rel in WRITTEN_HERE {
            if !files.contains_key(*rel) {
                problems.push(format!("{set}/{rel} is listed as written here, but is not there"));
            }
        }
        for (rel, f) in files {
            if WRITTEN_HERE.contains(&rel.as_str()) {
                own += 1;
            } else if material_ids.contains(&f.id) {
                material += 1;
            } else if third_ids.contains(&f.id) {
                third += 1;
            } else {
                problems.push(format!("{set}/{rel} has no source"));
            }
        }
    }
    Line::new(7, "web sets: every file has a source", problems, format!("{own} written here, {material} byte-same to materials, {third} listed in {THIRD_PARTY}"))
}

/// What a page asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    pub url: String,
    /// True for what the browser loads by itself, false for a link that a person follows.
    pub loads: bool,
    /// True for the `href` of a `link` element (an icon may be `data:,`).
    pub link_element: bool,
    /// True for the cover path of a data block (it may be empty).
    pub cover: bool,
    pub at: usize,
}

fn attributes(tag: &str) -> Vec<(String, String)> {
    let b = tag.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b'/') {
            i += 1;
        }
        let start = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'=' && b[i] != b'/' {
            i += 1;
        }
        if start == i {
            i += 1;
            continue;
        }
        let name = tag[start..i].to_ascii_lowercase();
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < b.len() && b[i] == b'=' {
            i += 1;
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                let q = b[i];
                let s = i + 1;
                let e = b[s..].iter().position(|&c| c == q).map(|p| s + p).unwrap_or(b.len());
                value = tag[s..e].to_string();
                i = e + 1;
            } else {
                let s = i;
                while i < b.len() && !b[i].is_ascii_whitespace() {
                    i += 1;
                }
                value = tag[s..i].to_string();
            }
        }
        out.push((name, value));
    }
    out
}

fn css_urls(css: &str, base: usize, out: &mut Vec<Address>) {
    let mut rest = css;
    let mut offset = 0;
    while let Some(p) = rest.find("url(") {
        let after = &rest[p + 4..];
        let end = after.find(')').unwrap_or(after.len());
        let url = after[..end].trim().trim_matches(['"', '\'']).to_string();
        out.push(Address { url, loads: true, link_element: false, cover: false, at: base + offset + p });
        offset += p + 4 + end;
        rest = &after[end..];
    }
}

/// The string values of `key` in a JSON text, and of the array after it.
fn json_values(json: &str, key: &str) -> Vec<String> {
    let mut out = Vec::new();
    let needle = format!("\"{key}\"");
    let mut rest = json;
    while let Some(p) = rest.find(&needle) {
        let after = rest[p + needle.len()..].trim_start();
        rest = &rest[p + needle.len()..];
        let Some(after) = after.strip_prefix(':') else { continue };
        let after = after.trim_start();
        if let Some(s) = after.strip_prefix('"') {
            out.push(json_string(s).0);
        } else if let Some(arr) = after.strip_prefix('[') {
            let end = arr.find(']').unwrap_or(arr.len());
            let mut items = &arr[..end];
            while let Some(q) = items.find('"') {
                let (value, raw) = json_string(&items[q + 1..]);
                out.push(value);
                items = &items[(q + 1 + raw).min(items.len())..];
            }
        }
    }
    out
}

/// A JSON string after its opening quote: the value and the number of bytes up to and with the
/// closing quote.
fn json_string(s: &str) -> (String, usize) {
    let mut out = String::new();
    let mut escaped = false;
    for (i, c) in s.char_indices() {
        if escaped {
            out.push(c);
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == '"' {
            return (out, i + 1);
        } else {
            out.push(c);
        }
    }
    (out, s.len())
}

/// Every address a page holds: what the browser loads by itself (scripts, pictures, sounds,
/// fonts, clips, styles, icons, the files of a data block) and the links a person follows.
pub fn page_addresses(html: &str) -> Vec<Address> {
    let mut out = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut i = 0;
    while let Some(p) = html[i..].find('<') {
        let at = i + p;
        if html[at..].starts_with("<!--") {
            i = html[at..].find("-->").map(|e| at + e + 3).unwrap_or(html.len());
            continue;
        }
        let rest = &html[at + 1..];
        let name_len = rest.bytes().take_while(|b| b.is_ascii_alphanumeric()).count();
        if name_len == 0 {
            i = at + 1;
            continue;
        }
        let name = rest[..name_len].to_ascii_lowercase();
        let mut j = at + 1 + name_len;
        let mut quote = None;
        while j < html.len() {
            let c = html.as_bytes()[j];
            match quote {
                Some(q) if c == q => quote = None,
                Some(_) => {}
                None if c == b'"' || c == b'\'' => quote = Some(c),
                None if c == b'>' => break,
                None => {}
            }
            j += 1;
        }
        let attrs = attributes(&html[at + 1 + name_len..j.min(html.len())]);
        let get = |n: &str| attrs.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone());
        let mut add = |url: String, loads: bool, link_element: bool| out.push(Address { url, loads, link_element, cover: false, at });
        match name.as_str() {
            "script" | "img" | "audio" | "video" | "source" | "track" | "iframe" | "embed" | "input" => {
                if let Some(v) = get("src") {
                    add(v, true, false);
                }
                if let Some(v) = get("poster") {
                    add(v, true, false);
                }
                if let Some(v) = get("srcset") {
                    for part in v.split(',') {
                        if let Some(u) = part.split_whitespace().next() {
                            add(u.to_string(), true, false);
                        }
                    }
                }
            }
            "object" => {
                if let Some(v) = get("data") {
                    add(v, true, false);
                }
            }
            "link" => {
                if let Some(v) = get("href") {
                    add(v, true, true);
                }
            }
            "a" | "area" => {
                if let Some(v) = get("href") {
                    add(v, false, false);
                }
            }
            "form" => {
                if let Some(v) = get("action") {
                    add(v, false, false);
                }
            }
            _ => {}
        }
        if let Some(style) = get("style") {
            css_urls(&style, at, &mut out);
        }
        i = (j + 1).min(html.len());
        if name == "script" || name == "style" {
            let close = format!("</{name}");
            let end = lower[i..].find(&close).map(|e| i + e).unwrap_or(html.len());
            let body = &html[i..end];
            if name == "style" {
                css_urls(body, i, &mut out);
            } else if get("type").is_some_and(|t| t.eq_ignore_ascii_case("application/json")) {
                for key in ["wasm", "cover", "files"] {
                    for url in json_values(body, key) {
                        out.push(Address { url, loads: true, link_element: false, cover: key == "cover", at: i });
                    }
                }
            }
            i = end;
        }
    }
    out
}

/// Where an address leads, seen from a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    InPage,
    EmptyIcon,
    OtherSite,
    File(String),
    Outside,
}

pub fn resolve(page: &str, url: &str) -> Target {
    let url = url.trim();
    if url.starts_with('#') {
        return Target::InPage;
    }
    if url == "data:," {
        return Target::EmptyIcon;
    }
    let scheme = url.find(':').is_some_and(|c| url[..c].bytes().all(|b| b.is_ascii_alphanumeric() || b"+.-".contains(&b)) && c > 0 && !url[..c].contains('/'));
    if scheme || url.starts_with("//") {
        return Target::OtherSite;
    }
    let cut = url.find(['#', '?']).map(|p| &url[..p]).unwrap_or(url);
    let mut parts: Vec<&str> = page.split('/').collect();
    parts.pop();
    for seg in cut.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Target::Outside;
                }
            }
            s => parts.push(s),
        }
    }
    let mut path = parts.join("/");
    if cut.is_empty() || cut.ends_with('/') || cut == "." || cut.ends_with("/.") || cut.ends_with("..") {
        path = if path.is_empty() { "index.html".into() } else { format!("{path}/index.html") };
    }
    Target::File(path)
}

fn check8(repo: &Repo) -> Line {
    let mut problems = Vec::new();
    let (mut pages, mut loaded, mut followed) = (0, 0, 0);
    for set in WEB_SETS {
        let prefix = format!("{set}/");
        for (path, f) in repo.files.iter().filter(|(p, _)| p.starts_with(&prefix) && p.ends_with(".html")) {
            pages += 1;
            let html = String::from_utf8_lossy(&f.bytes);
            let std_notice = path.ends_with("/licenses-rust-std.html");
            for a in page_addresses(&html) {
                let place = format!("{path}:{}", line_of(&f.bytes, a.at));
                let target = resolve(path, &a.url);
                let wrong = |why: &str| format!("{place} {why} ({})", if a.loads { "loaded" } else { "link" });
                if a.loads {
                    loaded += 1;
                    match target {
                        _ if a.cover && a.url.is_empty() => {}
                        Target::EmptyIcon if a.link_element => {}
                        Target::File(p) if p.starts_with(&prefix) && repo.files.contains_key(&p) => {}
                        Target::File(p) if p.starts_with(&prefix) => problems.push(wrong(&format!("{p} is not a file of the set"))),
                        Target::OtherSite => problems.push(wrong("from another site")),
                        _ => problems.push(wrong("not a file of the same set")),
                    }
                } else {
                    followed += 1;
                    match target {
                        Target::InPage => {}
                        Target::OtherSite if std_notice => {}
                        Target::File(p) if p.starts_with(&prefix) && repo.files.contains_key(&p) => {}
                        Target::File(p) if p.starts_with(&prefix) => problems.push(wrong(&format!("{p} is not a file of the set"))),
                        Target::OtherSite => problems.push(wrong("to another site")),
                        _ => problems.push(wrong("not a file of the same set")),
                    }
                }
            }
        }
    }
    Line::new(8, "web sets: addresses in the pages", problems, format!("{pages} pages, {loaded} loaded addresses, {followed} links"))
}

// ---------------------------------------------------------------------------------------------
// Group C: words

fn placeholders(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = text;
    while let Some(p) = rest.find('{') {
        let after = &rest[p + 1..];
        match after.find('}') {
            Some(e) if after[..e].bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && e > 0 => {
                out.insert(after[..e].to_string());
                rest = &after[e + 1..];
            }
            _ => rest = after,
        }
    }
    out
}

fn word_rows(text: &str) -> Vec<(String, String)> {
    text.lines().filter(|l| !l.is_empty()).map(|l| l.split_once('\t').map(|(k, t)| (k.to_string(), t.to_string())).unwrap_or((l.to_string(), String::new()))).collect()
}

fn check9(repo: &Repo) -> Line {
    let mut problems = Vec::new();
    let mut pairs = 0;
    for path in repo.files.keys().filter(|p| !p.starts_with("docs/spec/")) {
        for (mine, other) in [("words_en.tsv", "words_ko.tsv"), ("words_ko.tsv", "words_en.tsv")] {
            let name = path.rsplit('/').next().unwrap_or(path);
            if name.ends_with(mine) && !repo.files.contains_key(&format!("{}{other}", &path[..path.len() - mine.len()])) {
                problems.push(format!("{path} has no partner {other}"));
            }
        }
        let Some(stem) = path.strip_suffix("words_en.tsv") else { continue };
        let ko = format!("{stem}words_ko.tsv");
        let (Some(en_text), Some(ko_text)) = (repo.text(path), repo.text(&ko)) else { continue };
        pairs += 1;
        let en = word_rows(&en_text);
        let kr = word_rows(&ko_text);
        let en_keys: Vec<&String> = en.iter().map(|(k, _)| k).collect();
        let ko_keys: Vec<&String> = kr.iter().map(|(k, _)| k).collect();
        if en_keys != ko_keys {
            let at = en_keys.iter().zip(&ko_keys).position(|(a, b)| a != b).unwrap_or(en_keys.len().min(ko_keys.len()));
            problems.push(format!("{path} and {ko}: the keys differ from row {}", at + 1));
            continue;
        }
        for ((key, a), (_, b)) in en.iter().zip(&kr) {
            if placeholders(a) != placeholders(b) {
                problems.push(format!("{path} and {ko}: the placeholders of {key} differ"));
            }
        }
    }
    Line::new(9, "word files: keys and placeholders", problems, format!("{pairs} pairs"))
}

/// Hangul letters, their parts and their old forms.
pub fn is_hangul(c: char) -> bool {
    matches!(c as u32, 0xAC00..=0xD7A3 | 0x1100..=0x11FF | 0x3130..=0x318F | 0xA960..=0xA97F | 0xD7B0..=0xD7FF)
}

fn hangul_allowed(path: &str, id: &str, material_ids: &HashSet<String>) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    HANGUL_PLACES.iter().any(|(place, _)| match place {
        Place::Folder(f) => path.starts_with(f),
        Place::NameEnd(e) => name.ends_with(e),
        Place::FolderNameEnd(f, e) => path.starts_with(f) && name.ends_with(e),
        Place::SameAsMaterial => material_ids.contains(id),
    })
}

fn check10(repo: &Repo) -> Line {
    let material_ids: HashSet<String> = repo.files.iter().filter(|(p, _)| p.starts_with("materials/")).map(|(_, f)| f.id.clone()).collect();
    let mut problems = Vec::new();
    let mut with_hangul = 0;
    for (path, f) in &repo.files {
        if is_media(path) || is_wasm(path) {
            continue;
        }
        let text = String::from_utf8_lossy(&f.bytes);
        let lines: Vec<usize> = text.lines().enumerate().filter(|(_, l)| l.chars().any(is_hangul)).map(|(n, _)| n + 1).collect();
        if lines.is_empty() {
            continue;
        }
        with_hangul += 1;
        if !hangul_allowed(path, &f.id, &material_ids) {
            problems.push(format!("{path}:{} Hangul", lines[0]));
        }
    }
    let places: Vec<&str> = HANGUL_PLACES.iter().map(|(_, n)| *n).collect();
    Line::new(10, "Hangul only in its places", problems, format!("{with_hangul} text files with Hangul, all in: {}", places.join(", ")))
}

// ---------------------------------------------------------------------------------------------
// Group D: materials and third-party files

/// The rows of `materials/SHA256SUMS`: (SHA-256, path).
fn sums(repo: &Repo) -> Result<Vec<(String, String)>, String> {
    let text = repo.text(MATERIALS_LIST).ok_or(format!("{MATERIALS_LIST} is missing"))?;
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.split_once("  ").map(|(h, p)| (h.to_string(), p.to_string())).ok_or(format!("{MATERIALS_LIST}: a line without two spaces")))
        .collect()
}

fn not_listed_materials(path: &str) -> bool {
    path == MATERIALS_LIST || path == PROVENANCE || (path.starts_with(MATERIALS_LICENSES) && !path[MATERIALS_LICENSES.len()..].contains('/'))
}

fn check11(repo: &Repo) -> Line {
    let mut problems = Vec::new();
    let rows = sums(repo).unwrap_or_else(|e| {
        problems.push(e);
        Vec::new()
    });
    let mut listed = BTreeSet::new();
    for (hash, path) in &rows {
        if !listed.insert(path.clone()) {
            problems.push(format!("{path} is listed twice"));
        }
        match repo.files.get(path) {
            None => problems.push(format!("{path} is listed but not in the repository")),
            Some(f) if sha256(&f.bytes) != *hash => problems.push(format!("{path} does not have its SHA-256")),
            Some(_) => {}
        }
    }
    let texts = repo.files.keys().filter(|p| not_listed_materials(p) && p.as_str() != MATERIALS_LIST && p.as_str() != PROVENANCE).count();
    if texts != MATERIALS_LICENSE_TEXTS {
        problems.push(format!("{MATERIALS_LICENSES} holds {texts} license texts, not {MATERIALS_LICENSE_TEXTS}"));
    }
    for path in repo.files.keys().filter(|p| p.starts_with("materials/") && !not_listed_materials(p)) {
        if !listed.contains(path) {
            problems.push(format!("{path} is not in {MATERIALS_LIST}"));
        }
    }
    Line::new(11, "materials/SHA256SUMS", problems, format!("{} files listed, each with its SHA-256", rows.len()))
}

fn check12(repo: &Repo) -> Line {
    let mut problems = Vec::new();
    let listed: BTreeSet<String> = sums(repo).map(|r| r.into_iter().map(|(_, p)| p).collect()).unwrap_or_default();
    let text = repo.text(PROVENANCE).unwrap_or_default();
    let mut lines = text.lines();
    if lines.next() != Some("path\tkind\tgame\tmade_with\tlicense") {
        problems.push(format!("{PROVENANCE}: missing, or the header is not path, kind, game, made_with, license"));
    }
    let mut seen = BTreeSet::new();
    for (n, line) in lines.enumerate().filter(|(_, l)| !l.is_empty()) {
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.len() != 5 || cells.iter().any(|c| c.trim().is_empty()) {
            problems.push(format!("{PROVENANCE}:{} not 5 filled columns", n + 2));
        }
        if !seen.insert(cells[0].to_string()) {
            problems.push(format!("{PROVENANCE}:{} {} twice", n + 2, cells[0]));
        }
        if !listed.contains(cells[0]) {
            problems.push(format!("{PROVENANCE}:{} {} is not in {MATERIALS_LIST}", n + 2, cells[0]));
        }
    }
    for path in listed.iter().filter(|p| !seen.contains(*p)) {
        problems.push(format!("{path} has no row in {PROVENANCE}"));
    }
    Line::new(12, "materials/licenses/provenance.tsv", problems, format!("{} rows, one for each listed file", seen.len()))
}

fn default_cargo_home() -> Option<PathBuf> {
    std::env::var_os("CARGO_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")))
}

/// The toolchain of `rustc`: the one named by RUSTC, the one next to the cargo that runs us, or
/// the one on the path.
pub fn find_toolchain() -> Option<Toolchain> {
    let rustc = std::env::var_os("RUSTC")
        .map(PathBuf::from)
        .or_else(|| {
            let next = PathBuf::from(std::env::var_os("CARGO")?).with_file_name(if cfg!(windows) { "rustc.exe" } else { "rustc" });
            next.is_file().then_some(next)
        })
        .unwrap_or_else(|| PathBuf::from("rustc"));
    let run = |arg: &str| -> Option<String> {
        let out = Command::new(&rustc).arg(arg).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    let version = run("--version")?.strip_prefix("rustc ")?.to_string();
    Some(Toolchain { version, sysroot: PathBuf::from(run("--print=sysroot")?) })
}

/// The folder of a source of `docs/third-party.tsv`, if it is on this machine.
fn source_folder(source: &str, cargo_home: Option<&Path>, toolchain: Option<&Toolchain>) -> Option<PathBuf> {
    if let Some(version) = source.strip_prefix("Rust toolchain ") {
        let t = toolchain?;
        return (t.version == version).then(|| t.sysroot.clone());
    }
    let (name, version) = source.split_once(' ')?;
    let src = cargo_home?.join("registry").join("src");
    let mut indexes: Vec<PathBuf> = fs::read_dir(&src).ok()?.filter_map(|e| e.ok().map(|e| e.path())).collect();
    indexes.sort();
    indexes.into_iter().map(|i| i.join(format!("{name}-{version}"))).find(|d| d.is_dir())
}

fn check13(repo: &Repo, opts: &Options) -> Line {
    let mut problems = Vec::new();
    let rows = third_party_rows(repo).unwrap_or_else(|e| {
        problems.push(e);
        Vec::new()
    });
    let cargo_home = opts.cargo_home.clone().or_else(default_cargo_home);
    let toolchain = opts.toolchain.clone().or_else(find_toolchain);
    let mut missing = BTreeSet::new();
    let mut compared = 0;
    for row in &rows {
        let Some(f) = repo.files.get(&row[0]) else {
            problems.push(format!("{} is not in the repository", row[0]));
            continue;
        };
        if sha256(&f.bytes) != row[1] {
            problems.push(format!("{} does not have its SHA-256", row[0]));
        }
        match source_folder(&row[2], cargo_home.as_deref(), toolchain.as_ref()) {
            Some(dir) => match fs::read(dir.join(&row[3])) {
                Ok(b) if b == f.bytes => compared += 1,
                Ok(_) => problems.push(format!("{} differs from {} in {}", row[0], row[3], row[2])),
                Err(_) => problems.push(format!("{} is not in {}", row[3], row[2])),
            },
            None => {
                missing.insert(row[2].clone());
            }
        }
    }
    if problems.is_empty() && !missing.is_empty() {
        let names: Vec<String> = missing.into_iter().collect();
        return Line::skipped(13, "docs/third-party.tsv", format!("{} rows with their SHA-256; not on this machine to compare with: {}", rows.len(), names.join(", ")));
    }
    Line::new(13, "docs/third-party.tsv", problems, format!("{} rows with their SHA-256, {compared} compared with their source", rows.len()))
}

// ---------------------------------------------------------------------------------------------
// Group E: session notes and README

/// The session file named by the trailers of a commit message, or what is wrong with them.
pub fn trailers(message: &str) -> Result<String, String> {
    let body = message.trim_end();
    let last = body.rsplit("\n\n").next().unwrap_or("");
    let lines: Vec<&str> = last.lines().collect();
    if body == last || lines.len() != 2 || lines[0] != "Tool: Air" {
        return Err("does not end with exactly the two trailers".into());
    }
    let session = lines[1].strip_prefix("Session: ").ok_or("does not end with exactly the two trailers")?;
    let stem = session.strip_prefix(NOTES).and_then(|s| s.strip_suffix(".md")).ok_or("names no session notes file")?;
    if stem.is_empty() || !stem.bytes().all(|b| b.is_ascii_digit()) {
        return Err("names no session notes file".into());
    }
    Ok(session.to_string())
}

fn check14(repo: &Repo) -> Line {
    let mut problems = Vec::new();
    for c in &repo.commits {
        match trailers(&c.message) {
            Ok(session) if !repo.files.contains_key(&session) => problems.push(format!("commit {}: {session} does not exist", short(&c.id))),
            Ok(_) => {}
            Err(e) => problems.push(format!("commit {}: {e}", short(&c.id))),
        }
    }
    Line::new(14, "commit trailers", problems, format!("{} commits, each with the two trailers", repo.commits.len()))
}

/// The rows of the table of a notes file: part number and commit cell.
pub fn notes_table(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut in_table = false;
    for line in text.lines() {
        let t = line.trim();
        if !in_table {
            if t.starts_with('|') && t.to_ascii_lowercase().replace(' ', "").starts_with("|part|step|commit|") {
                in_table = true;
            }
            continue;
        }
        if !t.starts_with('|') {
            break;
        }
        if t.starts_with("|-") || t.starts_with("|:") || t.starts_with("| -") {
            continue;
        }
        let cells: Vec<&str> = t.trim_matches('|').split('|').map(str::trim).collect();
        if cells.len() >= 3 {
            out.push((cells[0].to_string(), cells[2].trim_matches('`').to_string()));
        }
    }
    out
}

/// The part numbers of the headings `## Part N`, in file order.
pub fn notes_parts(text: &str) -> Vec<String> {
    text.lines().filter_map(|l| l.strip_prefix("## Part ")).map(|n| n.trim().to_string()).collect()
}

fn check15(repo: &Repo) -> Line {
    let mut problems = Vec::new();
    let csv = repo.text(SESSIONS).unwrap_or_default();
    let mut lines = csv.lines();
    if lines.next() != Some("session,started,tool,repository,parts") {
        problems.push(format!("{SESSIONS}: missing, or the header is not session,started,tool,repository,parts"));
    }
    let mut by_session: BTreeMap<String, Vec<&Commit>> = BTreeMap::new();
    for c in &repo.commits {
        if let Ok(session) = trailers(&c.message) {
            by_session.entry(session).or_default().push(c);
        }
    }
    let mut rows = BTreeSet::new();
    let mut summary = Vec::new();
    for line in lines.filter(|l| !l.is_empty()) {
        let cells: Vec<&str> = line.split(',').collect();
        if cells.len() != 5 {
            problems.push(format!("{SESSIONS}: a row without 5 columns"));
            continue;
        }
        let notes = format!("{NOTES}{}.md", cells[0]);
        rows.insert(notes.clone());
        let Some(text) = repo.text(&notes) else {
            problems.push(format!("{notes} does not exist"));
            continue;
        };
        let commits = by_session.get(&notes).cloned().unwrap_or_default();
        // Before a commit, the part being written counts as one more.
        let new_part = repo.before_commit && (repo.staged.contains(&notes) || repo.commits.is_empty());
        let want = commits.len() + usize::from(new_part);
        let parts = notes_parts(&text);
        let table = notes_table(&text);
        let csv_parts: usize = cells[4].trim().parse().unwrap_or(usize::MAX);
        let numbered = |items: &[String]| items.iter().enumerate().all(|(n, p)| *p == (n + 1).to_string());
        if !numbered(&parts) {
            problems.push(format!("{notes}: the parts are not numbered 1 to {}", parts.len()));
        }
        let table_numbers: Vec<String> = table.iter().map(|(p, _)| p.clone()).collect();
        if !numbered(&table_numbers) {
            problems.push(format!("{notes}: the table rows are not numbered 1 to {}", table.len()));
        }
        if parts.len() != want || table.len() != want || csv_parts != want {
            problems.push(format!(
                "{notes}: {} parts, {} table rows, parts {} in {SESSIONS}, {} commits{}",
                parts.len(),
                table.len(),
                cells[4].trim(),
                commits.len(),
                if new_part { " and the one being made" } else { "" }
            ));
        }
        let open = table.iter().filter(|(_, c)| c == "this commit").count();
        if open > 1 {
            problems.push(format!("{notes}: {open} rows say this commit"));
        }
        for (n, (_, cell)) in table.iter().enumerate() {
            let last = n + 1 == table.len();
            if cell == "this commit" {
                if !last {
                    problems.push(format!("{notes}: row {} says this commit but is not the last", n + 1));
                }
                continue;
            }
            match commits.get(n) {
                Some(c) if cell.len() >= 7 && cell.bytes().all(|b| b.is_ascii_hexdigit()) && c.id.starts_with(cell.as_str()) => {}
                Some(c) => problems.push(format!("{notes}: row {} names {cell}, the commit there is {}", n + 1, short(&c.id))),
                None => problems.push(format!("{notes}: row {} names {cell}, but there is no commit there yet", n + 1)),
            }
        }
        summary.push(format!("{}: {} parts", cells[0], parts.len()));
    }
    for session in by_session.keys().filter(|s| !rows.contains(*s)) {
        problems.push(format!("{session} is named by commits but has no row in {SESSIONS}"));
    }
    let state = if repo.before_commit { ", before a commit" } else { "" };
    Line::new(15, "parts, table rows, SESSIONS.csv and commits", problems, format!("{} commits{state}; {}", repo.commits.len(), summary.join(", ")))
}

fn words(lines: &[&str]) -> usize {
    let mut fence = false;
    let mut n = 0;
    for l in lines {
        let t = l.trim_start();
        if t.starts_with("```") {
            fence = !fence;
            continue;
        }
        if fence || t.starts_with('|') {
            continue;
        }
        n += l.split_whitespace().count();
    }
    n
}

/// The words of the README up to the end of "Run it" and in all, tables and command blocks not
/// counted.
pub fn readme_words(text: &str) -> (usize, usize) {
    let lines: Vec<&str> = text.lines().collect();
    let end = lines.iter().position(|l| l.trim_end() == README_HEADINGS[3]).unwrap_or(lines.len());
    (words(&lines[..end]), words(&lines))
}

/// The repository paths a README names: the words of its code spans, command blocks and link
/// targets whose first part is a top folder or file of the repository. With their lines.
pub fn readme_paths(text: &str, tops: &BTreeSet<String>) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut fence = false;
    for (n, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fence = !fence;
            continue;
        }
        let mut pieces: Vec<String> = Vec::new();
        if fence {
            pieces.push(line.to_string());
        } else {
            pieces.extend(line.split('`').skip(1).step_by(2).map(str::to_string));
            let mut rest = line;
            while let Some(p) = rest.find("](") {
                let after = &rest[p + 2..];
                let end = after.find(')').unwrap_or(after.len());
                pieces.push(after[..end].to_string());
                rest = &after[end..];
            }
        }
        for piece in pieces {
            for word in piece.split_whitespace() {
                let word = word.trim_matches(|c: char| "\"'()[]<>,;".contains(c)).trim_start_matches("./");
                let word = word.split(['#', '?']).next().unwrap_or("");
                let first = word.split('/').next().unwrap_or("");
                if !first.is_empty() && tops.contains(first) {
                    out.push((n + 1, word.to_string()));
                }
            }
        }
    }
    out
}

/// The lower-case hex runs of exactly 64 letters in a text, with their byte places.
fn sha_values(text: &str) -> Vec<(usize, String)> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_hexdigit() && (i == 0 || !b[i - 1].is_ascii_alphanumeric()) {
            let len = b[i..].iter().take_while(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c)).count();
            let end = i + len;
            if len == 64 && (end == b.len() || !b[end].is_ascii_alphanumeric()) {
                out.push((i, text[i..end].to_string()));
            }
            i = end.max(i + 1);
        } else {
            i += 1;
        }
    }
    out
}

/// The files whose SHA-256 the README gives: the four game `.wasm` files of the web sets and the
/// two autoplay reference files.
fn readme_hashed_files(repo: &Repo) -> Vec<(&String, String)> {
    repo.files
        .iter()
        .filter(|(p, _)| {
            (WEB_SETS.iter().any(|s| p.starts_with(&format!("{s}/"))) && is_wasm(p))
                || (p.starts_with("games/") && p.contains("/tests/data/") && p.ends_with("_autoplay.txt"))
        })
        .map(|(p, f)| (p, sha256(&f.bytes)))
        .collect()
}

fn check16(repo: &Repo) -> Line {
    let mut problems = Vec::new();
    let Some(text) = repo.text("README.md") else {
        return Line::new(16, "README", vec!["README.md is missing".into()], String::new());
    };
    let mut fence = false;
    let mut headings: Vec<&str> = Vec::new();
    for l in text.lines() {
        if l.trim_start().starts_with("```") {
            fence = !fence;
        } else if !fence && (l.starts_with("# ") || l.starts_with("## ")) {
            headings.push(l.trim_end());
        }
    }
    if headings != README_HEADINGS {
        problems.push("the headings are not the 8 headings of G0 in their order".into());
    }
    let line_count = text.lines().count();
    if line_count > README_MAX_LINES {
        problems.push(format!("{line_count} lines, more than {README_MAX_LINES}"));
    }
    let (to_run, all) = readme_words(&text);
    if to_run > README_MAX_WORDS_TO_RUN_IT {
        problems.push(format!("{to_run} words up to the end of Run it, more than {README_MAX_WORDS_TO_RUN_IT}"));
    }
    if all > README_MAX_WORDS {
        problems.push(format!("{all} words, more than {README_MAX_WORDS}"));
    }
    let tops: BTreeSet<String> = repo.files.keys().map(|p| p.split('/').next().unwrap_or(p).to_string()).collect();
    let paths = readme_paths(&text, &tops);
    for (n, p) in &paths {
        if !repo.has_path(p) {
            problems.push(format!("README.md:{n} names {p}, which is not in the repository"));
        }
    }
    for (name, line) in [("the art line", ART_LINE), ("the Riot Games notice", RIOT)] {
        let count = text.matches(line).count();
        if count != 1 {
            problems.push(format!("{name} is there {count} times, not once"));
        }
    }
    let hashed = readme_hashed_files(repo);
    for (path, hash) in &hashed {
        let mut right = false;
        for line in text.lines() {
            let mut rest = line;
            while let Some(p) = rest.find(path.as_str()) {
                rest = &rest[p + path.len()..];
                if let Some((_, value)) = sha_values(rest).into_iter().next() {
                    if value == *hash {
                        right = true;
                    } else {
                        problems.push(format!("the SHA-256 given for {path} is not the one of the file"));
                    }
                }
            }
        }
        if !right {
            problems.push(format!("no SHA-256 of {path} after its name"));
        }
    }
    for (_, value) in sha_values(&text) {
        if !hashed.iter().any(|(_, h)| *h == value) {
            problems.push(format!("a SHA-256 that is none of the files the README gives values for ({}...)", &value[..12]));
        }
    }
    Line::new(
        16,
        "README",
        problems,
        format!("8 headings, {line_count} lines, {to_run} words to the end of Run it, {all} in all, {} paths, {} SHA-256 values", paths.len(), hashed.len()),
    )
}

// ---------------------------------------------------------------------------------------------
// The marks in what the command writes

/// The mark of a listed word of the private word list.
pub const MARK_WORD: &str = "[private word]";
/// The mark of a home path.
pub const MARK_HOME: &str = "[home path]";
/// The mark of a mail address.
pub const MARK_MAIL: &str = "[mail address]";
/// The mark of a private key header or an access token.
pub const MARK_KEY: &str = "[key or token]";

/// A line as the command writes it: each value of group A in it, found as checks 1 to 4 find
/// them in a text file, gives way to the mark of its kind. These are each listed word of `words`
/// (the private word list as `read_word_list` gives it; letter case ignored), each home path (to
/// the next white space or the next character that stands around a path, such as a quote, a
/// bracket, `:` or `,`), each mail address and each private key header or access token. A mark
/// holds nothing of the value, not even its length. Values that overlap give one mark, the one of
/// the value that starts first. A line without such a value comes back as it is.
///
/// The checks make their texts without it; the program puts every line it writes through it, so
/// it covers every check, later ones too.
pub fn mask(line: &str, words: &[Vec<u8>]) -> String {
    let bytes = line.as_bytes();
    let mut found: Vec<(usize, usize, &str)> = Vec::new();
    found.extend(word_spans(bytes, words, false, false).into_iter().map(|(start, end)| (start, end, MARK_WORD)));
    found.extend(home_spans(bytes).into_iter().map(|(start, end)| (start, end, MARK_HOME)));
    found.extend(mail_spans(bytes, false).into_iter().map(|(start, _, end)| (start, end, MARK_MAIL)));
    found.extend(key_spans(bytes).into_iter().map(|(start, end)| (start, end, MARK_KEY)));
    if found.is_empty() {
        return line.to_string();
    }
    // The first start first; of two with the same start, the longer first.
    found.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    let mut out = Vec::with_capacity(bytes.len());
    let mut pos = 0;
    let mut i = 0;
    while i < found.len() {
        let (start, mut end, mark) = found[i];
        i += 1;
        while i < found.len() && found[i].0 < end {
            end = end.max(found[i].1);
            i += 1;
        }
        out.extend_from_slice(&bytes[pos..start]);
        out.extend_from_slice(mark.as_bytes());
        pos = end;
    }
    out.extend_from_slice(&bytes[pos..]);
    // Every value starts and ends at a whole character, so the line stays whole UTF-8.
    String::from_utf8_lossy(&out).into_owned()
}

// ---------------------------------------------------------------------------------------------
// All checks

pub fn run(opts: &Options) -> Result<Vec<Line>, String> {
    let repo = Repo::read(&opts.repo)?;
    let words = opts.words.as_ref().map(|p| read_word_list(p));
    let mut lines = group_a(&repo, words.as_ref());
    lines.push(check5(&repo));
    lines.push(check6(&repo));
    lines.push(check7(&repo));
    lines.push(check8(&repo));
    lines.push(check9(&repo));
    lines.push(check10(&repo));
    lines.push(check11(&repo));
    lines.push(check12(&repo));
    lines.push(check13(&repo, opts));
    lines.push(check14(&repo));
    lines.push(check15(&repo));
    lines.push(check16(&repo));
    Ok(lines)
}
