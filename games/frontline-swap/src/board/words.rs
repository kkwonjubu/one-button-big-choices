//! The words of docs/spec/G10a_frontline_swap_words_sound.md, sections 1 to 3: the two word
//! sets (English by default, Korean with the build option `korean`), their placeholders, the
//! characters of the font, the text sizes, the one glyph plan of both word sets and all sizes,
//! and a line of text on the screen. Both files are built into the program, so the checks can
//! look at both in either build. A pure part: no window.

use std::collections::BTreeSet;

use glyph_sheet::{Layout, Quad};

use super::{step_for, Rgba};
use crate::Unit;

/// The English word file, written from the table of G10a section 2.
pub const ENGLISH: &str = include_str!("../words_en.tsv");
/// The Korean word file, byte for byte `docs/spec/G10a_words_ko.tsv`.
pub const KOREAN: &str = include_str!("../words_ko.tsv");

/// The 45 keys of G10a section 2, in the order of the table, without the grey line's key (G35 2.1).
pub const KEYS: [&str; 45] = [
    "title",
    "loading",
    "tag_preview",
    "band_start",
    "unit_big",
    "unit_small",
    "start_1",
    "start_2",
    "start_line",
    "hud_distance",
    "hud_wasted",
    "btn_swap",
    "btn_hint",
    "will_fall",
    "unit_down",
    "pop_both",
    "pop_fell",
    "pop_back",
    "pop_wasted",
    "sign_took",
    "res_title",
    "res_distance",
    "fall_crossing",
    "fall_other",
    "fall_nobody",
    "fall_none",
    "next_crossing",
    "next_other",
    "next_nobody",
    "next_none",
    "res_again",
    "res_enter_name",
    "name_title",
    "name_sub",
    "name_sub_run",
    "name_empty",
    "name_next",
    "key_del",
    "key_ok",
    "name_line",
    "board_title",
    "board_seed",
    "board_mine",
    "rotate",
    "btn_games",
];

/// The word set of a build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    English,
    Korean,
}

impl Lang {
    pub const BOTH: [Lang; 2] = [Lang::English, Lang::Korean];

    /// The set of this build: Korean with the build option `korean`, else English.
    pub fn active() -> Lang {
        if cfg!(feature = "korean") {
            Lang::Korean
        } else {
            Lang::English
        }
    }

    pub fn file(self) -> &'static str {
        match self {
            Lang::English => ENGLISH,
            Lang::Korean => KOREAN,
        }
    }
}

/// A value put into a placeholder. `{secs}` and `{m}` have one decimal, so they are given in
/// tenths; all other numbers are whole.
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

/// Shown as the next whole number up (HP and damage, given in tenths).
pub fn up(tenths: i32) -> i64 {
    i64::from(tenths.max(0) + 9) / 10
}

/// Metres with one decimal, to the nearest tenth, from mm.
pub fn metres(mm: u64) -> Value<'static> {
    Value::Tenths(((mm + 50) / 100) as i64)
}

/// One parsed word file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    pub lang: Lang,
    entries: Vec<(String, String)>,
}

impl Words {
    /// A header line `key<TAB>text`, then one `key<TAB>text` line per key, no blank lines.
    pub fn parse(lang: Lang, file: &str) -> Result<Words, String> {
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
            let (key, text) = line.split_once('\t').ok_or_else(|| format!("line {n} has no tab"))?;
            if text.contains('\t') {
                return Err(format!("line {n} has more than one tab"));
            }
            entries.push((key.to_string(), text.to_string()));
        }
        Ok(Words { lang, entries })
    }

    pub fn of(lang: Lang) -> Words {
        Words::parse(lang, lang.file()).expect("the built-in word file parses")
    }

    /// The word set of this build.
    pub fn active() -> Words {
        Words::of(Lang::active())
    }

    /// The keys in file order.
    pub fn keys(&self) -> Vec<&str> {
        self.entries.iter().map(|(k, _)| k.as_str()).collect()
    }

    /// The text of a key with its placeholders.
    pub fn raw(&self, key: &str) -> &str {
        self.entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, t)| t.as_str())
            .unwrap_or_else(|| panic!("no word for key {key}"))
    }

    /// The text of a key with its placeholders filled; one without a value stays as written.
    pub fn text(&self, key: &str, values: &[(&str, Value)]) -> String {
        fill(self.raw(key), values)
    }

    /// The name of a unit in this set.
    pub fn unit(&self, unit: Unit) -> &str {
        self.raw(match unit {
            Unit::Big => "unit_big",
            Unit::Small => "unit_small",
        })
    }

    /// The visible text of every key, each placeholder filled with digits (the glyph check).
    pub fn visible_with_digits(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|(_, t)| {
                let names = placeholders(t);
                let values: Vec<(&str, Value)> = names.iter().map(|n| (n.as_str(), Value::Text("0123456789"))).collect();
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

/// A Korean letter: Hangul syllables, jamo and compatibility jamo.
pub fn is_hangul(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x11FF | 0x3130..=0x318F | 0xA960..=0xA97F | 0xAC00..=0xD7AF | 0xD7B0..=0xD7FF)
}

pub fn has_hangul(text: &str) -> bool {
    text.chars().any(is_hangul)
}

/// Characters that must be in the font besides the word files (G5 section 3).
pub const EXTRA_CHARS: &str = "0123456789+-.,:;()#! ";

fn be16(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from(u16::from_be_bytes([*b.get(o)?, *b.get(o + 1)?])))
}

fn be32(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_be_bytes([*b.get(o)?, *b.get(o + 1)?, *b.get(o + 2)?, *b.get(o + 3)?]))
}

/// The characters a font file maps to a glyph, from its Unicode `cmap` table (format 12, or
/// format 4).
#[derive(Clone, Debug, Default)]
pub struct CharMap {
    /// (first, last, glyph of first): format 12 groups, or format 4 segments with a delta.
    ranges: Vec<(u32, u32, u32)>,
    /// Format 4 single characters looked up through the glyph array.
    singles: BTreeSet<u32>,
}

impl CharMap {
    pub fn parse(b: &[u8]) -> Result<CharMap, String> {
        let tables = be16(b, 4).ok_or("short file")? as usize;
        let cmap = (0..tables)
            .find_map(|i| {
                let r = 12 + 16 * i;
                (b.get(r..r + 4)? == b"cmap").then(|| be32(b, r + 8))?
            })
            .ok_or("no cmap table")? as usize;
        let count = be16(b, cmap + 2).ok_or("cmap")? as usize;
        let (mut f12, mut f4) = (None, None);
        for i in 0..count {
            let r = cmap + 4 + 8 * i;
            let (platform, encoding) = (be16(b, r).ok_or("cmap")?, be16(b, r + 2).ok_or("cmap")?);
            let sub = cmap + be32(b, r + 4).ok_or("cmap")? as usize;
            if platform == 0 || (platform == 3 && (encoding == 1 || encoding == 10)) {
                match be16(b, sub) {
                    Some(12) => f12 = Some(sub),
                    Some(4) => f4 = Some(sub),
                    _ => {}
                }
            }
        }
        let mut map = CharMap::default();
        if let Some(sub) = f12 {
            let n = be32(b, sub + 12).ok_or("cmap 12")? as usize;
            for i in 0..n {
                let g = sub + 16 + 12 * i;
                let (first, last, glyph) = (be32(b, g).ok_or("cmap 12")?, be32(b, g + 4).ok_or("cmap 12")?, be32(b, g + 8).ok_or("cmap 12")?);
                map.ranges.push((first, last, glyph));
            }
        } else if let Some(sub) = f4 {
            let seg = (be16(b, sub + 6).ok_or("cmap 4")? / 2) as usize;
            let ends = sub + 14;
            let starts = ends + 2 * seg + 2;
            let deltas = starts + 2 * seg;
            let offsets = deltas + 2 * seg;
            for i in 0..seg {
                let end = be16(b, ends + 2 * i).ok_or("cmap 4")?;
                let start = be16(b, starts + 2 * i).ok_or("cmap 4")?;
                let delta = be16(b, deltas + 2 * i).ok_or("cmap 4")?;
                let ro = be16(b, offsets + 2 * i).ok_or("cmap 4")? as usize;
                for c in start..=end.min(0xFFFE) {
                    let g = if ro == 0 {
                        (c + delta) & 0xFFFF
                    } else {
                        let raw = be16(b, offsets + 2 * i + ro + 2 * (c - start) as usize).unwrap_or(0);
                        if raw == 0 {
                            0
                        } else {
                            (raw + delta) & 0xFFFF
                        }
                    };
                    if g != 0 {
                        map.singles.insert(c);
                    }
                }
            }
        } else {
            return Err("no Unicode character map of format 4 or 12".to_string());
        }
        Ok(map)
    }

    /// Whether the font maps the character to a glyph other than the missing glyph.
    pub fn has(&self, c: char) -> bool {
        let cp = c as u32;
        self.singles.contains(&cp)
            || self.ranges.iter().any(|&(first, last, glyph)| (first..=last).contains(&cp) && glyph + (cp - first) != 0)
    }
}

/// Text with Korean letters uses only these steps ...
pub const KOREAN_STEPS: [u16; 3] = [16, 26, 40];
/// ... and this one only for the letters of `sign_took`.
pub const SIGN_STEP: u16 = 84;
/// A centred line wider than this is drawn smaller.
pub const FIT_WIDTH: f64 = 900.0;

/// G35 2.2: the size of the lines of the result screen that say what went wrong and what to do.
pub const FIX_SIZE: f64 = 32.0;

/// G35 2.3: the keys of those lines, the keys of the word files and the keys of the lines as
/// they are drawn (`fall_line`, its second line `fall_rest`, and `next_line`).
pub const FIX_KEYS: [&str; 11] = [
    "fall_crossing",
    "fall_other",
    "fall_nobody",
    "fall_none",
    "next_crossing",
    "next_other",
    "next_nobody",
    "next_none",
    "fall_line",
    "fall_rest",
    "next_line",
];

/// The step a text of a key is drawn from at a size: for Korean letters the nearest of 16, 26,
/// 40 (84 for `sign_took`); else the nearest step of the ladder. G35 2.3, in place of the
/// nearest of G10a section 3 for the lines of `FIX_KEYS`: their Korean letters come from the
/// smallest of 16, 26, 40 that is not smaller than the size (40 at 32 px), so never from a
/// picture made smaller than the line.
pub fn word_step(key: &str, size: f64, text: &str) -> u16 {
    if !has_hangul(text) {
        return step_for(size);
    }
    if key == "sign_took" {
        return SIGN_STEP;
    }
    if FIX_KEYS.contains(&key) {
        let last = KOREAN_STEPS[KOREAN_STEPS.len() - 1];
        return KOREAN_STEPS.into_iter().find(|&s| f64::from(s) >= size).unwrap_or(last);
    }
    let mut best = KOREAN_STEPS[0];
    for s in KOREAN_STEPS {
        if (f64::from(s) - size).abs() < (f64::from(best) - size).abs() {
            best = s;
        }
    }
    best
}

/// The sizes at which the game draws a key in a set (G10a sections 2 and 4 to 6, G10b sections
/// 3 to 6). Keys of G11 and the window title are not drawn in this step.
pub fn sizes(key: &str, lang: Lang) -> &'static [f64] {
    let korean = lang == Lang::Korean;
    match key {
        "loading" => &[28.0],
        "tag_preview" => &[30.0],
        "band_start" => &[44.0],
        "unit_big" | "unit_small" => &[22.0],
        "start_1" if korean => &[38.0],
        "start_1" => &[34.0],
        "start_2" => &[28.0],
        "start_line" => &[26.0],
        "hud_distance" => &[30.0],
        "hud_wasted" => &[28.0],
        "btn_swap" if korean => &[38.0],
        "btn_swap" => &[30.0],
        "btn_hint" => &[16.0],
        // G37 F3, in place of the 20 px of G10a section 5.
        "will_fall" if korean => &[40.0],
        "will_fall" => &[38.0],
        "unit_down" => &[22.0],
        "pop_both" | "pop_fell" | "pop_back" | "pop_wasted" => &[34.0],
        // 84 in a match, 63 in the preview (G26 2.5).
        "sign_took" => &[84.0, 63.0],
        "res_title" => &[30.0],
        "res_distance" => &[135.0],
        // G35 2.2, in place of the 24 px of G10a section 6.
        "fall_crossing" | "fall_other" | "fall_nobody" | "fall_none" | "next_crossing" | "next_other" | "next_nobody" | "next_none" => &[FIX_SIZE],
        "res_again" | "res_enter_name" => &[28.0],
        "name_title" => &[44.0],
        "name_sub" | "name_sub_run" => &[20.0],
        "name_empty" | "name_next" => &[24.0],
        "key_del" | "key_ok" => &[34.0],
        "name_line" => &[30.0],
        "board_title" | "board_mine" => &[22.0],
        "board_seed" => &[16.0],
        // Drawn from the step of 40 px at any window width (`upright::ROTATE_STEP_SIZE`).
        "rotate" => &[40.0],
        _ => &[],
    }
}

/// The letters and digits of a name, and the name of a match without one.
pub const NAME_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-";

/// Texts of G10b that are not words of the files: (the key they are drawn under, size, the
/// characters they can show). The name and the keys of the keypad, and the three columns of
/// the rows of the BEST 3 box.
pub const PAGE_TEXTS: [(&str, f64, &str); 5] = [
    ("name", 64.0, "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_"),
    ("key_char", 34.0, "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"),
    ("board_rank", 26.0, "123"),
    ("board_name", 26.0, NAME_CHARS),
    ("board_distance", 26.0, "0123456789. m"),
];

/// The texts a key can show in a set, for the plan: `{unit}` and `{other}` with each unit name,
/// `{name}` with every letter and digit of a name and the minus, every other placeholder with
/// all digits, the point and the minus.
pub fn sample_texts(words: &Words, key: &str) -> Vec<String> {
    let raw = words.raw(key);
    let digits = Value::Text("0123456789.-");
    let mut out = Vec::new();
    for unit in Unit::BOTH {
        let (name, other) = (words.unit(unit), words.unit(unit.other()));
        let names = placeholders(raw);
        let values: Vec<(&str, Value)> = names
            .iter()
            .map(|n| match n.as_str() {
                "unit" => ("unit", Value::Text(name)),
                "other" => ("other", Value::Text(other)),
                "name" => ("name", Value::Text(NAME_CHARS)),
                _ => (n.as_str(), digits),
            })
            .collect();
        let filled = fill(raw, &values);
        if !out.contains(&filled) {
            out.push(filled);
        }
    }
    out
}

/// The one plan given while loading: the steps and characters of the G9 board, and every key of
/// both word sets at every size it is drawn at, from the step that text is drawn from.
pub fn word_plan() -> Vec<(u16, Vec<char>)> {
    let mut plan = super::view::view_plan();
    let mut add = |step: u16, text: &str| {
        let i = match plan.iter().position(|(s, _)| *s == step) {
            Some(i) => i,
            None => {
                plan.push((step, Vec::new()));
                plan.len() - 1
            }
        };
        for c in text.chars() {
            if !plan[i].1.contains(&c) {
                plan[i].1.push(c);
            }
        }
    };
    for lang in Lang::BOTH {
        let words = Words::of(lang);
        for key in KEYS {
            for &size in sizes(key, lang) {
                for text in sample_texts(&words, key) {
                    add(word_step(key, size, &text), &text);
                }
            }
        }
    }
    for (key, size, chars) in PAGE_TEXTS {
        add(word_step(key, size, chars), chars);
    }
    plan.sort_by_key(|(s, _)| *s);
    for (_, chars) in &mut plan {
        chars.sort_unstable();
    }
    plan
}

/// The glyph layout of the one plan, built without a window.
pub fn word_glyph_sheets() -> glyph_sheet::Sheets {
    word_glyph_sheets_of(super::FONT_BYTES)
}

/// The same from the bytes of the font (the web page loads the font as a file).
pub fn word_glyph_sheets_of(font: &[u8]) -> glyph_sheet::Sheets {
    glyph_sheet::build(font, &word_plan()).unwrap_or_else(|e| panic!("glyph sheets: {e}"))
}

/// One line of words on the screen, drawn from `step` and scaled to `size`.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub key: &'static str,
    pub text: String,
    pub size: f64,
    pub step: u16,
    /// The left edge, or the centre when `centred`.
    pub x: f64,
    pub baseline: f64,
    pub centred: bool,
    pub colour: Rgba,
}

/// The width of a text drawn from `step` at `size`: the sum of the glyph advances, scaled.
pub fn width_at(layout: &Layout, step: u16, text: &str, size: f64) -> f64 {
    let scale = size / f64::from(step);
    text.chars().filter_map(|c| layout.glyph(step, c)).map(|g| f64::from(g.advance) * scale).sum()
}

impl Label {
    /// A line with its left edge at `x`.
    pub fn left(key: &'static str, text: String, size: f64, x: f64, baseline: f64, colour: Rgba) -> Label {
        let step = word_step(key, size, &text);
        Label { key, text, size, step, x, baseline, centred: false, colour }
    }

    /// A line centred on `x`; wider than 900 px it is drawn smaller so that it fits.
    pub fn centred(layout: &Layout, key: &'static str, text: String, size: f64, x: f64, baseline: f64, colour: Rgba) -> Label {
        let step = word_step(key, size, &text);
        let w = width_at(layout, step, &text, size);
        let size = if w > FIT_WIDTH { size * FIT_WIDTH / w } else { size };
        Label { key, text, size, step, x, baseline, centred: true, colour }
    }

    pub fn width(&self, layout: &Layout) -> f64 {
        width_at(layout, self.step, &self.text, self.size)
    }

    /// The left edge of the pen.
    pub fn pen_x(&self, layout: &Layout) -> f64 {
        if self.centred {
            self.x - self.width(layout) / 2.0
        } else {
            self.x
        }
    }

    /// The glyph quads, and the characters the plan lacks at this step.
    pub fn quads(&self, layout: &Layout) -> (Vec<Quad>, Vec<char>) {
        let scale = self.size / f64::from(self.step);
        layout.quads(self.step, &self.text, self.pen_x(layout) as f32, self.baseline as f32, scale as f32)
    }

    /// The box (x, y, w, h) of its glyphs; none for a line without pixels.
    pub fn glyph_box(&self, layout: &Layout) -> Option<(f64, f64, f64, f64)> {
        let (quads, _) = self.quads(layout);
        let mut it = quads.iter().map(|q| q.dest);
        let first = it.next()?;
        let (mut x0, mut y0, mut x1, mut y1) = (first.0, first.1, first.0 + first.2, first.1 + first.3);
        for (x, y, w, h) in it {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x + w);
            y1 = y1.max(y + h);
        }
        Some((f64::from(x0), f64::from(y0), f64::from(x1 - x0), f64::from(y1 - y0)))
    }

    /// The box of the pen: from the pen to the sum of the advances, and the glyphs' height.
    pub fn pen_box(&self, layout: &Layout) -> Option<(f64, f64, f64, f64)> {
        let (_, y, _, h) = self.glyph_box(layout)?;
        Some((self.pen_x(layout), y, self.width(layout), h))
    }
}
