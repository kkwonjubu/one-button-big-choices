//! The two word sets (G5 sections 1 and 2): one `key<TAB>text` file per language next to the
//! game source. English is the default; the Korean set comes with the build option `korean`.
//! Both files are built into the program, so the checks can look at both in either build.

use std::collections::BTreeSet;

/// The English word file, written from the table of G5 section 2.
pub const ENGLISH: &str = include_str!("words_en.tsv");
/// The Korean word file, byte for byte the same as `docs/spec/G5_words_ko.tsv`.
pub const KOREAN: &str = include_str!("words_ko.tsv");

/// The keys of G5 section 2, in the order of the table.
pub const KEYS: [&str; 40] = [
    "title",
    "loading",
    "tag_preview",
    "band_start",
    "start_1",
    "start_2",
    "hud_kept",
    "btn_bank",
    "btn_hint",
    "map_label",
    "pop_kept",
    "pop_lost",
    "pop_wasted",
    "lost_wait",
    "res_title",
    "fix_expired",
    "fix_late",
    "fix_never",
    "fix_wasted",
    "fix_zero",
    "fix_best",
    "best_first",
    "best_new",
    "best_same",
    "best_below",
    "res_counts",
    "res_again",
    "name_title",
    "name_sub",
    "name_empty",
    "name_next",
    "key_del",
    "key_ok",
    "name_line",
    "start_line",
    "res_enter_name",
    "board_title",
    "board_mine",
    "rotate",
    "btn_games",
];

/// Which word set this build shows.
pub fn active_text() -> &'static str {
    if cfg!(feature = "korean") {
        KOREAN
    } else {
        ENGLISH
    }
}

/// A value put into a placeholder. `{secs}` is shown with one decimal (G5 section 1), so it
/// is given in tenths of a second; all other numbers are whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value<'a> {
    Whole(i64),
    Tenths(i64),
    Text(&'a str),
}

impl Value<'_> {
    fn show(&self) -> String {
        match *self {
            Value::Whole(n) => n.to_string(),
            Value::Tenths(t) => {
                let sign = if t < 0 { "-" } else { "" };
                format!("{sign}{}.{}", t.abs() / 10, t.abs() % 10)
            }
            Value::Text(s) => s.to_string(),
        }
    }
}

/// One parsed word file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    entries: Vec<(String, String)>,
}

impl Words {
    /// Parse a word file: a header line `key<TAB>text`, then one `key<TAB>text` line per key,
    /// no blank lines.
    pub fn parse(file: &str) -> Result<Words, String> {
        let mut lines = file.lines();
        if lines.next() != Some("key\ttext") {
            return Err("the first line is not the header key<TAB>text".to_string());
        }
        let mut entries = Vec::new();
        for (i, line) in lines.enumerate() {
            let n = i + 2;
            if line.is_empty() {
                return Err(format!("line {n} is blank"));
            }
            let (key, text) = line
                .split_once('\t')
                .ok_or_else(|| format!("line {n} has no tab"))?;
            if text.contains('\t') {
                return Err(format!("line {n} has more than one tab"));
            }
            entries.push((key.to_string(), text.to_string()));
        }
        Ok(Words { entries })
    }

    /// The word set of this build.
    pub fn active() -> Words {
        Words::parse(active_text()).expect("the built-in word file parses")
    }

    /// The keys in file order (a key may show up twice in a broken file).
    pub fn keys(&self) -> Vec<&str> {
        self.entries.iter().map(|(k, _)| k.as_str()).collect()
    }

    /// The raw text of a key, with its placeholders.
    pub fn raw(&self, key: &str) -> &str {
        self.entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, t)| t.as_str())
            .unwrap_or_else(|| panic!("no word for key {key}"))
    }

    /// The text of a key with its placeholders filled. A placeholder without a value stays as
    /// it is written, so a missing value shows on screen instead of vanishing.
    pub fn text(&self, key: &str, values: &[(&str, Value)]) -> String {
        fill(self.raw(key), values)
    }

    /// The visible text of every key, each placeholder filled with digits (for the glyph check).
    pub fn visible_with_digits(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|(_, t)| {
                let names = placeholders(t);
                let values: Vec<(&str, Value)> = names
                    .iter()
                    .map(|n| (n.as_str(), Value::Text("0123456789")))
                    .collect();
                fill(t, &values)
            })
            .collect()
    }
}

/// Fill `{name}` placeholders.
pub fn fill(text: &str, values: &[(&str, Value)]) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) => {
                let name = &after[..close];
                match values.iter().find(|(n, _)| *n == name) {
                    Some((_, v)) => out.push_str(&v.show()),
                    None => {
                        out.push('{');
                        out.push_str(name);
                        out.push('}');
                    }
                }
                rest = &after[close + 1..];
            }
            None => {
                out.push_str(&rest[open..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// The placeholder names of a text.
pub fn placeholders(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) => {
                names.insert(after[..close].to_string());
                rest = &after[close + 1..];
            }
            None => break,
        }
    }
    names
}

/// Whether a character is a Korean letter (Hangul syllables, jamo and compatibility jamo).
pub fn is_hangul(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x11FF | 0x3130..=0x318F | 0xA960..=0xA97F | 0xAC00..=0xD7AF | 0xD7B0..=0xD7FF)
}

/// Whether a text has Korean letters.
pub fn has_hangul(text: &str) -> bool {
    text.chars().any(is_hangul)
}
