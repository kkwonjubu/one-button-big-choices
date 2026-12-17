//! The licenses pages of G16: `licenses.html` of each web set, written from files that are
//! already in the repository, the crate packages of the locked build and the notice file of the
//! Rust toolchain. Same sources, same bytes: no date, no machine name and no home path.
//!
//! Sources, and nothing else:
//! - the two word files next to this source (`words_en.tsv`, `words_ko.tsv`);
//! - `materials/licenses/provenance.tsv` and the license texts next to it;
//! - `docs/third-party.tsv`;
//! - the crate list that cargo reports for both games on the web target, and the crate packages
//!   of the exact locked versions in the local cargo registry (read only, offline);
//! - the toolchain that builds the `.wasm` files: its version and its notice file.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const WORDS_EN: &str = include_str!("words_en.tsv");
pub const WORDS_KO: &str = include_str!("words_ko.tsv");

/// The Riot Games notice, letter for letter on both pages (G16 section 2).
pub const RIOT: &str = "This game bundle isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.";

/// The art line, letter for letter on both pages and in the README (G16 section 2, G1 section 5).
pub const ART_LINE: &str = "The game art was made with AI image tools and image scripts; the loading covers and preview posters are screen captures of the games.";

/// The page that each web set gets, and the copy of the toolchain notice file next to it.
pub const PAGE: &str = "licenses.html";
pub const STD_PAGE: &str = "licenses-rust-std.html";
/// Where the notice file of the standard library lies inside the toolchain (G16 section 5).
pub const STD_IN_TOOLCHAIN: &str = "share/doc/rust/COPYRIGHT-library.html";

/// The two games and the build options of their web builds (G14: the Korean set with `korean`).
pub const GAMES: [&str; 2] = ["gold_keeper", "frontline_swap"];
pub const WEB_TARGET: &str = "wasm32-unknown-unknown";

/// The two pictures that `art_c2pa` names (G16 section 3).
const BG: &str = "materials/gold-keeper/art/bg.png";
const WALL: &str = "materials/frontline-swap/art/bg8_wall.png";

/// What a material license text covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Sound,
    Font,
}

/// The license texts under `materials/licenses/`: file, package, version (empty when the pack
/// gives none) and what it covers. A text that is not in this table makes the writer fail.
pub const MATERIAL_TEXTS: [(&str, &str, &str, Part); 3] = [
    ("LICENSE_kenney_impact.txt", "Kenney Impact Sounds", "1.0", Part::Sound),
    ("LICENSE_kenney_rpg.txt", "Kenney RPG Audio", "", Part::Sound),
    ("LICENSE_OFL_noto_sans_cjk.txt", "Noto Sans CJK KR", "2.004", Part::Font),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ko,
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::Ko => "ko",
            Lang::En => "en",
        }
    }

    /// The web set folder of this language (G14).
    pub fn set(self) -> &'static str {
        match self {
            Lang::Ko => "web",
            Lang::En => "web_en",
        }
    }

    pub fn words(self) -> &'static str {
        match self {
            Lang::Ko => WORDS_KO,
            Lang::En => WORDS_EN,
        }
    }
}

pub const LANGS: [Lang; 2] = [Lang::Ko, Lang::En];

/// The rows of a `key<TAB>text` word file, in file order.
pub fn word_rows(file: &str) -> Result<Vec<(String, String)>, String> {
    let mut lines = file.lines();
    if lines.next() != Some("key\ttext") {
        return Err("a word file starts with the line key<TAB>text".into());
    }
    lines
        .map(|line| {
            let (key, text) = line.split_once('\t').ok_or_else(|| format!("no tab in the word line {line:?}"))?;
            Ok((key.to_string(), text.to_string()))
        })
        .collect()
}

/// `&`, `<` and `>` escaped: the only change a text gets on a page.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// LF line ends: CR LF and a lone CR become LF.
pub fn lf(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// Whether a text holds a mail address (G16 section 6): a local part, `@`, and a domain with a dot.
pub fn has_mail(text: &str) -> bool {
    let b = text.as_bytes();
    for (at, &c) in b.iter().enumerate() {
        if c != b'@' {
            continue;
        }
        let local = b[..at].iter().rev().take_while(|&&x| x.is_ascii_alphanumeric() || b"._%+-".contains(&x)).count();
        if local == 0 {
            continue;
        }
        let domain: Vec<u8> = b[at + 1..].iter().copied().take_while(|x| x.is_ascii_alphanumeric() || *x == b'-' || *x == b'.').collect();
        let domain = String::from_utf8_lossy(&domain).trim_end_matches('.').to_string();
        let Some((head, top)) = domain.rsplit_once('.') else { continue };
        if !head.is_empty() && domain.as_bytes()[0].is_ascii_alphanumeric() && top.len() >= 2 && top.bytes().all(|x| x.is_ascii_alphabetic()) {
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------------------------------
// provenance.tsv

#[derive(Debug, Clone)]
pub struct Row {
    pub path: String,
    pub kind: String,
    pub made_with: String,
    pub license: String,
}

/// The rows of `provenance.tsv` by the place of the page that covers them (G16 section 2).
#[derive(Debug, Clone)]
pub struct Provenance {
    /// Kinds `picture` and `frame sheet`: the art table.
    pub art: Vec<Row>,
    /// Kind `frame data`: counted in `art_data`.
    pub frame_data: usize,
    /// Kind `sound`: the sound table.
    pub sounds: Vec<Row>,
    /// Kind `font`: the one font of `font_noto`.
    pub font: Row,
    /// Kind `screen capture`: spoken for by `art_caps`, no table.
    pub captures: usize,
    pub total: usize,
}

pub fn read_provenance(text: &str) -> Result<Provenance, String> {
    let mut lines = text.lines();
    if lines.next() != Some("path\tkind\tgame\tmade_with\tlicense") {
        return Err("provenance.tsv: the header is not path, kind, game, made_with, license".into());
    }
    let (mut art, mut sounds, mut fonts) = (Vec::new(), Vec::new(), Vec::new());
    let (mut frame_data, mut captures, mut total) = (0, 0, 0);
    for line in lines {
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.len() != 5 {
            return Err(format!("provenance.tsv: not 5 columns: {line:?}"));
        }
        let row = Row { path: cells[0].into(), kind: cells[1].into(), made_with: cells[3].into(), license: cells[4].into() };
        total += 1;
        match cells[1] {
            "picture" | "frame sheet" => art.push(row),
            "frame data" => frame_data += 1,
            "sound" => sounds.push(row),
            "font" => fonts.push(row),
            "screen capture" => captures += 1,
            other => return Err(format!("provenance.tsv: the kind {other:?} of {} is not one the licenses page knows", cells[0])),
        }
    }
    if fonts.len() != 1 {
        return Err(format!("provenance.tsv: {} rows of kind font, the page speaks of one", fonts.len()));
    }
    for path in [BG, WALL] {
        if !art.iter().any(|r| r.path == path) {
            return Err(format!("provenance.tsv: no picture row {path}, which art_c2pa names"));
        }
    }
    Ok(Provenance { art, frame_data, sounds, font: fonts.remove(0), captures, total })
}

// ---------------------------------------------------------------------------------------------
// docs/third-party.tsv

/// One engine loader file: a file that is in both sets is one row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loader {
    pub path: String,
    pub source: String,
    pub license: String,
}

/// The engine loader rows of `docs/third-party.tsv`: the `.js` files, one row for each file name.
pub fn read_loaders(text: &str) -> Result<Vec<Loader>, String> {
    let mut lines = text.lines();
    if lines.next() != Some("path\tsha256\tsource\tpath_in_crate\tlicense") {
        return Err("docs/third-party.tsv: the header is not path, sha256, source, path_in_crate, license".into());
    }
    let mut out: Vec<Loader> = Vec::new();
    for line in lines {
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.len() != 5 {
            return Err(format!("docs/third-party.tsv: not 5 columns: {line:?}"));
        }
        if !cells[0].ends_with(".js") {
            continue;
        }
        let name = cells[0].rsplit('/').next().unwrap_or(cells[0]);
        if out.iter().any(|l| l.path.rsplit('/').next() == Some(name)) {
            continue;
        }
        out.push(Loader { path: cells[0].into(), source: cells[2].into(), license: cells[4].into() });
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------
// Crates

/// The cargo of this build: the one that runs us, else the one on the path.
fn cargo() -> PathBuf {
    std::env::var_os("CARGO").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("cargo"))
}

/// The rustc next to that cargo, else the one on the path.
fn rustc() -> PathBuf {
    let cargo = cargo();
    let next = cargo.with_file_name(if cfg!(windows) { "rustc.exe" } else { "rustc" });
    if next.is_file() {
        next
    } else {
        PathBuf::from("rustc")
    }
}

/// The crates that cargo reports for both games on the web target, normal dependencies, with and
/// without the Korean option, from the committed lock file and offline: (name, version, the
/// license line of its Cargo.toml). This repository's own crates are left out; each name and
/// version once; sorted by name, then version.
pub fn crate_list(repo: &Path) -> Result<Vec<(String, String, String)>, String> {
    let mut found: BTreeMap<(String, Vec<u64>, String), String> = BTreeMap::new();
    for game in GAMES {
        for korean in [false, true] {
            let mut cmd = Command::new(cargo());
            cmd.current_dir(repo).args(["tree", "--offline", "--locked", "-p", game, "--target", WEB_TARGET]);
            cmd.args(["-e", "normal", "--prefix", "none", "--format", "{p}|{l}"]);
            if korean {
                cmd.args(["--features", "korean"]);
            }
            let out = cmd.output().map_err(|e| format!("cargo tree: {e}"))?;
            if !out.status.success() {
                return Err(format!("cargo tree -p {game}: {}", String::from_utf8_lossy(&out.stderr)));
            }
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let line = line.trim_end().trim_end_matches(" (*)");
                if line.is_empty() {
                    continue;
                }
                let (package, license) = line.split_once('|').ok_or_else(|| format!("cargo tree line {line:?}"))?;
                let mut parts = package.split(' ');
                let name = parts.next().unwrap_or("").to_string();
                let version = parts.next().unwrap_or("").trim_start_matches('v').to_string();
                let rest: Vec<&str> = parts.collect();
                if rest.iter().any(|p| p.contains('/') || p.contains('\\')) {
                    continue; // a crate of this repository, given by its path
                }
                if name.is_empty() || version.is_empty() {
                    return Err(format!("cargo tree line {line:?}"));
                }
                found.insert((name, version_key(&version), version), license.to_string());
            }
        }
    }
    Ok(found.into_iter().map(|((name, _, version), license)| (name, version, license)).collect())
}

/// A version as numbers, for sorting.
pub fn version_key(version: &str) -> Vec<u64> {
    version.split(['.', '-', '+']).map(|p| p.parse().unwrap_or(0)).collect()
}

/// The license used (G16 section 4): MIT if the crate offers it; if it offers one license, that one.
pub fn used_license(offers: &str) -> Result<String, String> {
    if offers.contains(" AND ") || offers.contains(" WITH ") || offers.contains('(') {
        return Err(format!("the license line {offers:?} is not a plain choice"));
    }
    let choices: Vec<&str> = offers.split(" OR ").flat_map(|p| p.split('/')).map(str::trim).filter(|p| !p.is_empty()).collect();
    if choices.contains(&"MIT") {
        Ok("MIT".into())
    } else if choices.len() == 1 {
        Ok(choices[0].into())
    } else {
        Err(format!("the license line {offers:?} offers neither MIT nor one license"))
    }
}

/// The folder of a package in the local cargo registry.
pub fn registry_dir(name: &str, version: &str) -> Result<PathBuf, String> {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")))
        .ok_or("no CARGO_HOME and no HOME")?;
    let src = home.join("registry").join("src");
    let mut indexes: Vec<PathBuf> = fs::read_dir(&src).map_err(|e| format!("the cargo registry: {e}"))?.filter_map(|e| e.ok().map(|e| e.path())).collect();
    indexes.sort();
    indexes
        .into_iter()
        .map(|index| index.join(format!("{name}-{version}")))
        .find(|dir| dir.join("Cargo.toml").is_file())
        .ok_or_else(|| format!("{name} {version} is not in the local cargo registry"))
}

/// The root license file of the license used: the one named for it (`LICENSE-MIT`, `LICENSE-MIT.md`,
/// ...), else a plain `LICENSE` (`.txt`, `.md`), else none.
pub fn root_license_file(dir: &Path, used: &str) -> Result<Option<String>, String> {
    let id: String = used.chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_uppercase();
    let mut names: Vec<String> = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?.filter_map(|e| e.ok()).filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    let (mut named, mut plain) = (Vec::new(), Vec::new());
    for name in names {
        let up = name.to_ascii_uppercase();
        let Some(rest) = up.strip_prefix("LICENSE").or_else(|| up.strip_prefix("LICENCE")) else { continue };
        if matches!(rest, "" | ".TXT" | ".MD") {
            plain.push(name);
        } else if let Some(kind) = rest.strip_prefix(['-', '_', '.']) {
            if kind.split(['.', '-', '_']).next() == Some(id.as_str()) {
                named.push(name);
            }
        }
    }
    match (named.len(), plain.len()) {
        (1, _) => Ok(named.pop()),
        (0, 0) => Ok(None),
        (0, 1) => Ok(plain.pop()),
        _ => Err(format!("{}: more than one license file could be the {used} one: {named:?} {plain:?}", dir.display())),
    }
}

/// Every file under a root `licenses/` folder of a package, test and example folders left out.
fn licenses_folder(dir: &Path) -> Result<Vec<String>, String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
        for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let path = entry.map_err(|e| e.to_string())?.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
            if path.is_dir() {
                if !matches!(name.as_str(), "test" | "tests" | "example" | "examples") {
                    walk(base, &path, out)?;
                }
            } else {
                out.push(path.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/"));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    let folder = dir.join("licenses");
    if folder.is_dir() {
        walk(dir, &folder, &mut out)?;
    }
    out.sort();
    Ok(out)
}

/// The mail addresses in the `authors` line of a Cargo.toml.
pub fn author_mails(cargo_toml: &str) -> Vec<String> {
    let Some(start) = cargo_toml.find("\nauthors") else { return Vec::new() };
    let rest = &cargo_toml[start..];
    let end = rest.find(']').unwrap_or(rest.len());
    rest[..end].split('<').skip(1).filter_map(|p| p.split_once('>').map(|(m, _)| m.to_string())).collect()
}

fn read_text(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    String::from_utf8(bytes).map(|t| lf(&t)).map_err(|_| format!("{} is not UTF-8", path.display()))
}

/// One license text on a page.
#[derive(Debug, Clone)]
pub struct Text {
    pub summary: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Crate {
    pub name: String,
    pub version: String,
    pub offers: String,
    pub used: String,
    /// False when the package has no root license file (`crates_nofile`).
    pub has_file: bool,
    pub texts: Vec<Text>,
}

// ---------------------------------------------------------------------------------------------
// Toolchain

#[derive(Debug, Clone)]
pub struct Toolchain {
    /// As `rustc --version` gives it, without the word `rustc`.
    pub version: String,
    pub notice: PathBuf,
}

pub fn toolchain() -> Result<Toolchain, String> {
    let run = |arg: &str| -> Result<String, String> {
        let out = Command::new(rustc()).arg(arg).output().map_err(|e| format!("rustc {arg}: {e}"))?;
        if !out.status.success() {
            return Err(format!("rustc {arg} failed"));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    let version = run("--version")?;
    let version = version.strip_prefix("rustc ").ok_or_else(|| format!("rustc --version gave {version:?}"))?.to_string();
    let notice = PathBuf::from(run("--print=sysroot")?).join(STD_IN_TOOLCHAIN);
    if !notice.is_file() {
        return Err(format!("the toolchain has no {STD_IN_TOOLCHAIN}"));
    }
    Ok(Toolchain { version, notice })
}

// ---------------------------------------------------------------------------------------------
// All sources

#[derive(Debug, Clone)]
pub struct Sources {
    pub provenance: Provenance,
    pub sound_texts: Vec<Text>,
    pub font_texts: Vec<Text>,
    pub crates: Vec<Crate>,
    pub loaders: Vec<Loader>,
    pub toolchain: Toolchain,
}

impl Sources {
    pub fn nofile(&self) -> Vec<String> {
        self.crates.iter().filter(|c| !c.has_file).map(|c| format!("{} {}", c.name, c.version)).collect()
    }
}

pub fn gather(repo: &Path) -> Result<Sources, String> {
    let licenses = repo.join("materials").join("licenses");
    let provenance = read_provenance(&read_text(&licenses.join("provenance.tsv"))?)?;

    let mut on_disk: Vec<String> = fs::read_dir(&licenses).map_err(|e| e.to_string())?.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n != "provenance.tsv" && !n.starts_with('.')).collect();
    on_disk.sort();
    let mut known: Vec<String> = MATERIAL_TEXTS.iter().map(|t| t.0.to_string()).collect();
    known.sort();
    if on_disk != known {
        return Err(format!("materials/licenses/ holds {on_disk:?}, the page knows {known:?}"));
    }
    let (mut sound_texts, mut font_texts) = (Vec::new(), Vec::new());
    for (file, package, version, part) in MATERIAL_TEXTS {
        let named = if version.is_empty() { format!("{package} (no version number)") } else { format!("{package} {version}") };
        let text = Text { summary: format!("{named}, {file}"), text: read_text(&licenses.join(file))? };
        match part {
            Part::Sound => sound_texts.push(text),
            Part::Font => font_texts.push(text),
        }
    }

    let mut crates = Vec::new();
    for (name, version, offers) in crate_list(repo)? {
        let used = used_license(&offers).map_err(|e| format!("{name} {version}: {e}"))?;
        let dir = registry_dir(&name, &version)?;
        let mut texts = Vec::new();
        let root = root_license_file(&dir, &used)?;
        let has_file = root.is_some();
        for file in root.into_iter().chain(licenses_folder(&dir)?) {
            texts.push(Text { summary: format!("{name} {version}, {file}"), text: read_text(&dir.join(&file))? });
        }
        crates.push(Crate { name, version, offers, used, has_file, texts });
    }
    // A package without a license file must be by the author of macroquad and miniquad.
    let mut engine_mails = Vec::new();
    for engine in ["macroquad", "miniquad"] {
        let c = crates.iter().find(|c| c.name == engine).ok_or_else(|| format!("{engine} is not in the crate list"))?;
        engine_mails.extend(author_mails(&fs::read_to_string(registry_dir(&c.name, &c.version)?.join("Cargo.toml")).map_err(|e| e.to_string())?));
    }
    for c in crates.iter().filter(|c| !c.has_file) {
        let mails = author_mails(&fs::read_to_string(registry_dir(&c.name, &c.version)?.join("Cargo.toml")).map_err(|e| e.to_string())?);
        if !mails.iter().any(|m| engine_mails.contains(m)) {
            return Err(format!("{} {} has no license file and is not by the author of macroquad and miniquad", c.name, c.version));
        }
    }

    let loaders = read_loaders(&read_text(&repo.join("docs").join("third-party.tsv"))?)?;
    Ok(Sources { provenance, sound_texts, font_texts, crates, loaders, toolchain: toolchain()? })
}

// ---------------------------------------------------------------------------------------------
// The page

const STYLE: &str = "html { background: #14161c; color: #eef0f6; -webkit-text-size-adjust: 100%; }
body { margin: 0; font: 16px/1.55 system-ui, -apple-system, \"Segoe UI\", \"Apple SD Gothic Neo\", \"Malgun Gothic\", \"Noto Sans KR\", \"Noto Sans CJK KR\", Roboto, sans-serif; overflow-wrap: anywhere; }
main { max-width: 860px; margin: 0 auto; padding: 16px 16px 48px; box-sizing: border-box; }
a { color: #ffc83c; }
h1 { font-size: 28px; margin: 8px 0 16px; }
h2 { font-size: 21px; margin: 32px 0 8px; padding-top: 8px; border-top: 1px solid #3a3f4c; }
h3 { font-size: 17px; margin: 20px 0 8px; }
code, pre { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, \"Liberation Mono\", monospace; }
.notice { color: #b8bdc9; font-size: 14px; }
.wide { overflow-x: auto; max-width: 100%; margin: 12px 0; }
table { border-collapse: collapse; font-size: 14px; }
th, td { border: 1px solid #3a3f4c; padding: 4px 8px; text-align: left; vertical-align: top; overflow-wrap: normal; }
th { background: #1d2029; }
details { border: 1px solid #3a3f4c; margin: 6px 0; padding: 4px 10px; }
summary { cursor: pointer; }
pre { white-space: pre-wrap; overflow-wrap: anywhere; font-size: 13px; line-height: 1.4; margin: 8px 0; }
";

/// The words of one language with `-` texts left out, after the escapes.
struct Words(BTreeMap<String, String>);

impl Words {
    fn new(lang: Lang) -> Result<Words, String> {
        Ok(Words(word_rows(lang.words())?.into_iter().collect()))
    }

    /// A word as page text: escaped, its placeholders filled with the given (already safe) HTML.
    /// `None` when the page of this language does not show the key.
    fn get(&self, key: &str, fill: &[(&str, String)]) -> Result<Option<String>, String> {
        let text = self.0.get(key).ok_or_else(|| format!("no word {key}"))?;
        if text == "-" {
            return Ok(None);
        }
        let mut out = escape(text);
        for (name, value) in fill {
            out = out.replace(&format!("{{{name}}}"), value);
        }
        if out.contains('{') || out.contains('}') {
            return Err(format!("the word {key} keeps a placeholder: {out}"));
        }
        Ok(Some(out))
    }

    fn must(&self, key: &str, fill: &[(&str, String)]) -> Result<String, String> {
        self.get(key, fill)?.ok_or_else(|| format!("the word {key} is `-`"))
    }
}

fn code(path: &str) -> String {
    format!("<code>{}</code>", escape(path))
}

fn table(out: &mut String, id: &str, head: &[String], rows: &[Vec<String>]) {
    out.push_str(&format!("<div class=\"wide\"><table id=\"{id}\">\n<thead><tr>"));
    for h in head {
        out.push_str(&format!("<th>{h}</th>"));
    }
    out.push_str("</tr></thead>\n<tbody>\n");
    for row in rows {
        out.push_str("<tr>");
        for cell in row {
            out.push_str(&format!("<td>{}</td>", escape(cell)));
        }
        out.push_str("</tr>\n");
    }
    out.push_str("</tbody>\n</table></div>\n");
}

/// One license text: a `<details>` block whose summary names the package, its version and the
/// file; the text in a `<pre>` block, with mail address comments around it when it holds one.
fn details(out: &mut String, text: &Text) {
    out.push_str(&format!("<details><summary>{}</summary>\n", escape(&text.summary)));
    let mail = has_mail(&text.text);
    if mail {
        out.push_str("<!--email_off-->\n");
    }
    // The line end right after <pre> is not part of the text for a browser.
    out.push_str(&format!("<pre>\n{}</pre>\n", escape(&text.text)));
    if mail {
        out.push_str("<!--/email_off-->\n");
    }
    out.push_str("</details>\n");
}

fn para(out: &mut String, text: Option<String>) {
    if let Some(text) = text {
        out.push_str(&format!("<p>{text}</p>\n"));
    }
}

/// The licenses page of one language (G16 sections 1 to 6).
pub fn render(src: &Sources, lang: Lang) -> Result<String, String> {
    let w = Words::new(lang)?;
    let en = if lang == Lang::En { "" } else { " lang=\"en\"" };
    let none: &[(&str, String)] = &[];
    let mut out = String::new();
    out.push_str(&format!(
        "<!DOCTYPE html>\n<html lang=\"{}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<meta name=\"robots\" content=\"noindex\">\n<title>{}</title>\n<link rel=\"icon\" href=\"data:,\">\n<style>\n{STYLE}</style>\n</head>\n<body>\n<main>\n",
        lang.code(),
        w.must("title", none)?
    ));

    // 1. back, title, intro, mit.
    out.push_str(&format!("<p><a href=\"./\">{}</a></p>\n", w.must("back", none)?));
    out.push_str(&format!("<h1>{}</h1>\n", w.must("title", none)?));
    para(&mut out, w.get("intro", none)?);
    para(&mut out, w.get("mit", none)?);
    // 2. The Riot Games notice.
    out.push_str(&format!("<p class=\"notice\"{en}>{}</p>\n", escape(RIOT)));
    para(&mut out, w.get("riot_ko", none)?);
    // 3. air_line: left out while it is HOLD.
    if w.0.get("air_line").map(String::as_str) != Some("HOLD") {
        para(&mut out, w.get("air_line", none)?);
    }

    // 4. Art.
    let p = &src.provenance;
    out.push_str(&format!("<h2>{}</h2>\n", w.must("h_art", none)?));
    out.push_str(&format!("<p{en}>{}</p>\n", escape(ART_LINE)));
    para(&mut out, w.get("art_ko", none)?);
    para(&mut out, w.get("art_groups", none)?);
    para(&mut out, w.get("art_c2pa", &[("bg", code(BG)), ("wall", code(WALL))])?);
    para(&mut out, w.get("art_caps", none)?);
    para(&mut out, w.get("art_riot", none)?);
    let head = [w.must("th_path", none)?, w.must("th_made", none)?, w.must("th_license", none)?];
    let rows = |rows: &[Row]| rows.iter().map(|r| vec![r.path.clone(), r.made_with.clone(), r.license.clone()]).collect::<Vec<_>>();
    table(&mut out, "art", &head, &rows(&p.art));
    para(&mut out, w.get("art_data", &[("count", p.frame_data.to_string())])?);

    // 5. Sound.
    out.push_str(&format!("<h2>{}</h2>\n", w.must("h_sound", none)?));
    for key in ["sound_1", "sound_wind", "sound_credit"] {
        para(&mut out, w.get(key, none)?);
    }
    table(&mut out, "sound", &head, &rows(&p.sounds));
    for text in &src.sound_texts {
        details(&mut out, text);
    }

    // 6. Fonts.
    out.push_str(&format!("<h2>{}</h2>\n", w.must("h_font", none)?));
    para(&mut out, w.get("font_noto", &[("font", code(&p.font.path))])?);
    para(&mut out, w.get("font_proggy", none)?);
    for text in &src.font_texts {
        details(&mut out, text);
    }

    // 7. Crates, then the standard library.
    out.push_str(&format!("<h2>{}</h2>\n", w.must("h_crates", none)?));
    para(&mut out, w.get("crates_1", &[("count", src.crates.len().to_string())])?);
    let head = [w.must("th_crate", none)?, w.must("th_version", none)?, w.must("th_offers", none)?, w.must("th_used", none)?];
    let rows: Vec<Vec<String>> = src.crates.iter().map(|c| vec![c.name.clone(), c.version.clone(), c.offers.clone(), c.used.clone()]).collect();
    table(&mut out, "crates", &head, &rows);
    let nofile = src.nofile();
    if !nofile.is_empty() {
        para(&mut out, w.get("crates_nofile", &[("names", escape(&nofile.join(", ")))])?);
    }
    out.push_str(&format!("<h3>{}</h3>\n", w.must("crates_full", none)?));
    for c in &src.crates {
        for text in &c.texts {
            details(&mut out, text);
        }
    }
    out.push_str(&format!(
        "<p>{} <a href=\"{STD_PAGE}\">{}</a></p>\n",
        w.must("std_1", &[("version", escape(&src.toolchain.version))])?,
        w.must("std_link", none)?
    ));

    // 8. Browser files.
    out.push_str(&format!("<h2>{}</h2>\n", w.must("h_browser", none)?));
    para(&mut out, w.get("loader_1", &[("count", src.loaders.len().to_string())])?);
    let head = [w.must("th_path", none)?, w.must("th_from", none)?, w.must("th_license", none)?];
    let rows: Vec<Vec<String>> = src.loaders.iter().map(|l| vec![l.path.clone(), l.source.clone(), l.license.clone()]).collect();
    table(&mut out, "loaders", &head, &rows);
    para(&mut out, w.get("loader_own", none)?);
    para(&mut out, w.get("loader_swap", none)?);

    out.push_str("</main>\n</body>\n</html>\n");
    Ok(out)
}

// ---------------------------------------------------------------------------------------------
// Write and check

/// The page of a language in the repository.
pub fn page_path(repo: &Path, lang: Lang) -> PathBuf {
    repo.join(lang.set()).join(PAGE)
}

/// Writes both pages; gives one line for each.
pub fn write_pages(repo: &Path) -> Result<Vec<String>, String> {
    let src = gather(repo)?;
    let mut lines = Vec::new();
    for lang in LANGS {
        let page = render(&src, lang)?;
        let path = page_path(repo, lang);
        fs::write(&path, page.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))?;
        lines.push(format!("wrote {}/{PAGE} ({} bytes)", lang.set(), page.len()));
    }
    Ok(lines)
}

/// Compares the bytes a file should have with the file; names the first differing byte.
pub fn compare(want: &[u8], path: &Path, name: &str) -> Result<(), String> {
    let have = fs::read(path).map_err(|e| format!("{name}: {e}"))?;
    if have == want {
        return Ok(());
    }
    let at = have.iter().zip(want).position(|(a, b)| a != b).unwrap_or(have.len().min(want.len()));
    Err(format!("{name} differs from what the writer gives: {} bytes, want {}, first difference at byte {at}", have.len(), want.len()))
}

/// Check mode: both committed pages equal what the writer would write, and both copies of the
/// toolchain notice file are byte-same to it. Gives one line for each file checked.
pub fn check_pages(repo: &Path) -> Result<Vec<String>, String> {
    let src = gather(repo)?;
    let notice = fs::read(&src.toolchain.notice).map_err(|e| e.to_string())?;
    let mut lines = Vec::new();
    let mut errors = Vec::new();
    for lang in LANGS {
        let page = render(&src, lang)?;
        let name = format!("{}/{PAGE}", lang.set());
        match compare(page.as_bytes(), &page_path(repo, lang), &name) {
            Ok(()) => lines.push(format!("{name}: the same as written ({} bytes)", page.len())),
            Err(e) => errors.push(e),
        }
        let name = format!("{}/{STD_PAGE}", lang.set());
        match compare(&notice, &repo.join(lang.set()).join(STD_PAGE), &name) {
            Ok(()) => lines.push(format!("{name}: byte-same to the toolchain's {STD_IN_TOOLCHAIN} ({} bytes, rustc {})", notice.len(), src.toolchain.version)),
            Err(e) => errors.push(e),
        }
    }
    if errors.is_empty() {
        Ok(lines)
    } else {
        Err(errors.join("\n"))
    }
}
