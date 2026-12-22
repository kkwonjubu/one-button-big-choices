//! Stored scores of docs/spec/G10b_frontline_swap_web_board.md, section 2 (as G6 section 2): one
//! key in the browser's local storage holds every finished match as a line of name, distance in
//! millimetres, seed and time. Also the BEST 3 box of the result screen (section 5). A pure
//! part: the store is a trait, so the rules of the two modes are tested with stores that work,
//! fail to get, or fail to set.

use std::collections::BTreeMap;

use glyph_sheet::Layout;

use super::screen::GREY;
use super::view::{Draw, Picture, What};
use super::words::{metres, width_at, word_step, Label, Value, Words};
use super::{at, Rgba, Shape, LIGHT_BLUE, WHITE};

/// The one local storage key of Frontline Swap.
pub const KEY: &str = "frontline-swap.v1.board";
/// The header line (without its LF).
pub const HEADER: &str = "name\tmm\tseed\tms";
/// The name of a match stored before a name was given.
pub const NO_NAME: &str = "---";
/// A name has 1 to this many letters and digits.
pub const NAME_MAX: usize = 8;

/// What getting a key answered (the three answers of the storage plugin).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Got {
    /// The stored string.
    Value(String),
    /// The key is not there.
    NoKey,
    /// Storage is blocked or getting failed.
    Failed,
}

/// Local storage as the game sees it.
pub trait Store {
    fn get(&mut self, key: &str) -> Got;
    /// Set a string; does nothing when storage is blocked or full.
    fn set(&mut self, key: &str, value: &str);
}

/// A store in memory where getting and setting both work (the native game, the pictures and
/// the tests).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MapStore {
    map: BTreeMap<String, String>,
}

impl MapStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// The value of a key, if set.
    pub fn value(&self, key: &str) -> Option<&str> {
        self.map.get(key).map(String::as_str)
    }

    /// Put a value in directly (as another tab or the board page would).
    pub fn put(&mut self, key: &str, value: &str) {
        self.map.insert(key.to_string(), value.to_string());
    }

    /// Take a key out directly.
    pub fn remove(&mut self, key: &str) {
        self.map.remove(key);
    }
}

impl Store for MapStore {
    fn get(&mut self, key: &str) -> Got {
        match self.map.get(key) {
            Some(v) => Got::Value(v.clone()),
            None => Got::NoKey,
        }
    }

    fn set(&mut self, key: &str, value: &str) {
        self.map.insert(key.to_string(), value.to_string());
    }
}

/// One finished match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    /// The distance walked with both standing, in millimetres.
    pub mm: u64,
    pub seed: u64,
    /// The browser's time in milliseconds when the match ended.
    pub ms: u64,
}

impl Row {
    /// The row as its line, without the LF.
    pub fn line(&self) -> String {
        format!("{}\t{}\t{}\t{}", self.name, self.mm, self.seed, self.ms)
    }
}

fn whole(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// One line as a row; `None` when it does not parse (not four columns, a number that is not a
/// whole number, an empty name). The header does not parse.
pub fn parse_line(line: &str) -> Option<Row> {
    let cols: Vec<&str> = line.split('\t').collect();
    if cols.len() != 4 || cols[0].is_empty() {
        return None;
    }
    Some(Row {
        name: cols[0].to_string(),
        mm: whole(cols[1])?,
        seed: whole(cols[2])?,
        ms: whole(cols[3])?,
    })
}

/// The rows of a stored value, in their order; lines that do not parse are skipped.
pub fn parse(value: &str) -> Vec<Row> {
    value.split('\n').filter_map(parse_line).collect()
}

/// The stored form of a list: the header line, then one line per row, each ending with LF.
pub fn format(rows: &[Row]) -> String {
    let mut out = String::with_capacity(32 * (rows.len() + 1));
    out.push_str(HEADER);
    out.push('\n');
    for r in rows {
        out.push_str(&r.line());
        out.push('\n');
    }
    out
}

/// Whether a name is 1 to 8 upper-case letters A-Z and digits 0-9.
pub fn valid_name(name: &str) -> bool {
    (1..=NAME_MAX).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

/// Where the list lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The stored list is got again before every write, and checked after it.
    Storage,
    /// This page keeps its own list in memory.
    Memory,
}

/// The list of finished matches of this page, and its mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    mode: Mode,
    rows: Vec<Row>,
}

impl Board {
    /// The list when the page starts: the stored list; "no such key" is an empty list; "could
    /// not get" starts empty in memory mode.
    pub fn open(store: &mut impl Store) -> Board {
        match store.get(KEY) {
            Got::Value(v) => Board { mode: Mode::Storage, rows: parse(&v) },
            Got::NoKey => Board { mode: Mode::Storage, rows: Vec::new() },
            Got::Failed => Board { mode: Mode::Memory, rows: Vec::new() },
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// In storage mode, get the stored list again before a write. "Could not get" keeps the
    /// current list and goes to memory mode at once.
    fn get_again(&mut self, store: &mut impl Store) {
        if self.mode != Mode::Storage {
            return;
        }
        match store.get(KEY) {
            Got::Value(v) => self.rows = parse(&v),
            Got::NoKey => self.rows.clear(),
            Got::Failed => self.mode = Mode::Memory,
        }
    }

    /// Write the whole list, then get the key again; whether it holds what was written.
    fn write(&self, store: &mut impl Store) -> bool {
        let value = format(&self.rows);
        store.set(KEY, &value);
        store.get(KEY) == Got::Value(value)
    }

    /// The end of a match: get the list again (storage mode), add the row and write. In
    /// storage mode a failed check enters memory mode; in memory mode the whole memory list is
    /// written once here, and storage mode comes back when the check passes.
    pub fn match_end(&mut self, store: &mut impl Store, row: Row) {
        self.get_again(store);
        self.rows.push(row);
        self.mode = if self.write(store) { Mode::Storage } else { Mode::Memory };
    }

    /// Give the row `row` the name `name`: only that row (the first with the same full line),
    /// found again after getting the list again in storage mode, or in the memory list. If it
    /// is gone, nothing is added back. Returns the renamed row when it was found.
    pub fn rename(&mut self, store: &mut impl Store, row: &Row, name: &str) -> Option<Row> {
        self.get_again(store);
        let i = self.rows.iter().position(|r| r == row)?;
        self.rows[i].name = name.to_string();
        let renamed = self.rows[i].clone();
        if self.mode == Mode::Storage && !self.write(store) {
            self.mode = Mode::Memory;
        }
        Some(renamed)
    }

    /// The rank of a seed: its rows, distance high to low, equal distances in list order.
    pub fn rank(&self, seed: u64) -> Vec<&Row> {
        let mut rows: Vec<&Row> = self.rows.iter().filter(|r| r.seed == seed).collect();
        rows.sort_by(|a, b| b.mm.cmp(&a.mm));
        rows
    }

    /// The place (1 = first) of `row` in the rank of its seed, if it is in the list.
    pub fn place(&self, row: &Row) -> Option<usize> {
        self.rank(row.seed).iter().position(|r| *r == row).map(|i| i + 1)
    }
}

/// The gold of this match's row, the name and the name keypad.
pub const GOLD: Rgba = [255, 200, 60, 255];
/// The sky blue of the box title.
pub const SKY_BLUE: Rgba = LIGHT_BLUE;
/// Base line of the box title and the seed (the box lies in the space y 172..314).
pub const TITLE_BASELINE: f64 = 194.0;
/// Base lines of the three rows.
pub const ROW_BASELINES: [f64; 3] = [224.0, 252.0, 280.0];
/// Base line of `board_mine`, below rank 3.
pub const MINE_BASELINE: f64 = 310.0;
/// This match's row changes between 100% and 45% every 0.5 s (ticks of 1/60 s).
pub const ROW_BLINK_TICKS: u64 = 30;

/// One part of a screen for the overlap check of check 9: its box, and the boxes that must
/// lie inside it (the words of a key cell or of a band).
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub area: (f64, f64, f64, f64),
    pub inner: Vec<(f64, f64, f64, f64)>,
}

/// Whether two boxes share an area (touching edges do not count).
pub fn overlap(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// Whether `inner` lies inside `outer`.
pub fn holds(outer: (f64, f64, f64, f64), inner: (f64, f64, f64, f64)) -> bool {
    inner.0 >= outer.0 && inner.1 >= outer.1 && inner.0 + inner.2 <= outer.0 + outer.2 && inner.1 + inner.3 <= outer.1 + outer.3
}

/// The parts that overlap each other, and the parts whose words do not lie inside them.
pub fn part_problems(parts: &[Part]) -> Vec<String> {
    let mut out = Vec::new();
    for (i, a) in parts.iter().enumerate() {
        for b in &parts[i + 1..] {
            if overlap(a.area, b.area) {
                out.push(format!("{} {:?} overlaps {} {:?} (x, y, w, h)", a.name, a.area, b.name, b.area));
            }
        }
        for inner in &a.inner {
            if !holds(a.area, *inner) {
                out.push(format!("words of {} not inside it", a.name));
            }
        }
    }
    out
}

/// Collects the pictures and the parts of a layer.
#[derive(Default)]
pub struct Layer {
    pub items: Vec<Picture>,
    pub parts: Vec<Part>,
}

impl Layer {
    pub fn label(&mut self, l: Label) {
        self.items.push(Picture { what: What::Word(l.key), draw: Draw::Label(l) });
    }

    pub fn shape(&mut self, key: &'static str, s: Shape) {
        self.items.push(Picture { what: What::WordBox(key), draw: Draw::Shape(s) });
    }

    /// A line of words that is a part of its own.
    pub fn text_part(&mut self, layout: &Layout, name: &str, l: Label) {
        if let Some(b) = l.glyph_box(layout) {
            self.parts.push(Part { name: name.to_string(), area: b, inner: Vec::new() });
        }
        self.label(l);
    }
}

/// A line drawn with its right edge at `x`.
pub fn right_aligned(layout: &Layout, key: &'static str, text: String, size: f64, x: f64, baseline: f64, colour: Rgba) -> Label {
    let step = word_step(key, size, &text);
    let w = width_at(layout, step, &text, size);
    Label { key, text, size, step, x: x - w, baseline, centred: false, colour }
}

/// The BEST 3 box of the result screen (section 5), `ticks` (1/60 s) after the result screen
/// began: the rank of `seed` in `board`, with `mine` (this match's row as stored now) marked.
pub fn best3(board: &Board, mine: Option<&Row>, seed: u64, ticks: u64, w: &Words, layout: &Layout) -> Layer {
    let mut layer = Layer::default();
    layer.text_part(layout, "board_title", Label::left("board_title", w.text("board_title", &[]), 22.0, 290.0, TITLE_BASELINE, SKY_BLUE));
    layer.text_part(
        layout,
        "board_seed",
        // G27 2.7: the box says "same match", not the seed; the rank is still the one of `seed`.
        Label::left("board_seed", w.text("board_seed", &[]), 16.0, 380.0, TITLE_BASELINE, GREY),
    );
    let rank = board.rank(seed);
    let mine_place = mine.and_then(|m| board.place(m));
    let bright = (ticks / ROW_BLINK_TICKS) % 2 == 0;
    for (i, baseline) in ROW_BASELINES.into_iter().enumerate() {
        let row = rank.get(i);
        let is_mine = row.is_some() && mine_place == Some(i + 1);
        let colour = match (row, is_mine) {
            (_, true) => at(GOLD, if bright { 1.0 } else { 0.45 }),
            (Some(_), false) => WHITE,
            (None, false) => GREY,
        };
        let name = row.map_or(NO_NAME.to_string(), |r| r.name.clone());
        let labels = [
            Label::left("board_rank", (i + 1).to_string(), 26.0, 290.0, baseline, colour),
            Label::left("board_name", name, 26.0, 334.0, baseline, colour),
        ];
        let mut boxes: Vec<(f64, f64, f64, f64)> = labels.iter().filter_map(|l| l.glyph_box(layout)).collect();
        let dist = row.map(|r| {
            let text = format!("{} m", metres_text(r.mm));
            right_aligned(layout, "board_distance", text, 26.0, 670.0, baseline, colour)
        });
        if let Some(d) = &dist {
            boxes.extend(d.glyph_box(layout));
        }
        let band = (278.0, baseline - 22.0, 404.0, 28.0);
        if is_mine {
            layer.shape("board_mine_band", Shape::Rect { x: band.0, y: band.1, w: band.2, h: band.3, colour: at(GOLD, 0.14) });
            layer.parts.push(Part { name: format!("board row {} with its band", i + 1), area: band, inner: boxes });
        } else {
            // A row without a band: the box around its words.
            if let Some(area) = union(&boxes) {
                layer.parts.push(Part { name: format!("board row {}", i + 1), area, inner: Vec::new() });
            }
        }
        for l in labels {
            layer.label(l);
        }
        if let Some(d) = dist {
            layer.label(d);
        }
    }
    if let (Some(place), Some(m)) = (mine_place, mine) {
        if place > ROW_BASELINES.len() {
            let text = w.text(
                "board_mine",
                &[("rank", Value::Whole(place as i64)), ("name", Value::Text(&m.name)), ("m", metres(m.mm))],
            );
            let l = Label::centred(layout, "board_mine", text, 22.0, 480.0, MINE_BASELINE, GOLD);
            layer.text_part(layout, "board_mine", l);
        }
    }
    layer
}

/// The local storage of the browser, through `local_store.js` of the page. That file is a
/// byte-same copy of the one of the Gold Keeper page, so its plugin keeps its name
/// (`gold_keeper_store`) and the names of its functions; the engine's loader asks the program
/// for the plugin's version under that name.
#[cfg(target_arch = "wasm32")]
pub mod browser {
    use super::{Got, Store};

    extern "C" {
        fn gk_store_get(key: *const u8, key_len: u32) -> i32;
        fn gk_store_take(buf: *mut u8, len: u32);
        fn gk_store_set(key: *const u8, key_len: u32, value: *const u8, value_len: u32);
        fn gk_now_ms() -> f64;
    }

    /// The version of the storage plugin this program expects.
    #[no_mangle]
    pub extern "C" fn gold_keeper_store_crate_version() -> u32 {
        1
    }

    /// The page's local storage.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct WebStore;

    impl Store for WebStore {
        fn get(&mut self, key: &str) -> Got {
            // SAFETY: the pointer and length are of a live string of this call.
            let n = unsafe { gk_store_get(key.as_ptr(), key.len() as u32) };
            match n {
                -1 => Got::NoKey,
                n if n < 0 => Got::Failed,
                n => {
                    let mut buf = vec![0u8; n as usize];
                    // SAFETY: the buffer is n bytes long, as the plugin said.
                    unsafe { gk_store_take(buf.as_mut_ptr(), n as u32) };
                    match String::from_utf8(buf) {
                        Ok(s) => Got::Value(s),
                        Err(_) => Got::Failed,
                    }
                }
            }
        }

        fn set(&mut self, key: &str, value: &str) {
            // SAFETY: the pointers and lengths are of live strings of this call.
            unsafe { gk_store_set(key.as_ptr(), key.len() as u32, value.as_ptr(), value.len() as u32) }
        }
    }

    /// The browser's time in milliseconds.
    pub fn now_ms() -> u64 {
        // SAFETY: a plain call into the page's plugin.
        unsafe { gk_now_ms() as u64 }
    }
}

/// Metres with one decimal, from mm (as `{m}` of the word files).
pub fn metres_text(mm: u64) -> String {
    let t = (mm + 50) / 100;
    format!("{}.{}", t / 10, t % 10)
}

/// The box around boxes.
pub fn union(boxes: &[(f64, f64, f64, f64)]) -> Option<(f64, f64, f64, f64)> {
    let first = boxes.first()?;
    let (mut x0, mut y0, mut x1, mut y1) = (first.0, first.1, first.0 + first.2, first.1 + first.3);
    for b in &boxes[1..] {
        x0 = x0.min(b.0);
        y0 = y0.min(b.1);
        x1 = x1.max(b.0 + b.2);
        y1 = y1.max(b.1 + b.3);
    }
    Some((x0, y0, x1 - x0, y1 - y0))
}
