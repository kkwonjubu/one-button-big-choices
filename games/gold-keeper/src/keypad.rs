//! The name keypad (G6 section 4): a full screen of keys for a name of 1 to 8 letters and
//! digits. Pure: taps and keys go in, the name comes out, and the layer to draw is a list of
//! boxes, edges and words, so every key and text box is checked without a window.

use crate::board::NAME_MAX;
use crate::font::{Align, FontMetrics};
use crate::screens::{Edge, FilledBox, Rgba, TextItem, GOLD, GREY, WHITE};
use crate::sheet::P2;
use crate::words::Words;

/// One cell is this big, with this gap, and the first cell's top-left corner is here.
pub const CELL: (f64, f64) = (112.0, 88.0);
pub const CELL_GAP: f64 = 8.0;
pub const FIRST_CELL: (f64, f64) = (44.0, 213.0);
/// The rows of letter and digit keys; the last row also has DEL at column 6 and OK at
/// column 8, each two cells wide.
pub const ROWS: [&str; 4] = ["1234567890", "ABCDEFGHIJ", "KLMNOPQRST", "UVWXYZ"];
pub const DEL_COLUMN: usize = 6;
pub const OK_COLUMN: usize = 8;
/// For the first 0.5 s after the keypad opens no input counts.
pub const QUIET_TICKS: u32 = 30;
/// After a refused OK the hint is bigger and steady for 1.5 s.
pub const REFUSED_TICKS: u32 = 90;
/// The `_` after the name blinks every 0.5 s.
pub const BLINK_TICKS: u32 = 30;

/// A key of the keypad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Del,
    Ok,
}

/// A physical key, in the order it was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyIn {
    /// A letter or digit typed (lower case is taken as upper case).
    Char(char),
    Backspace,
    /// Space or Enter.
    Accept,
}

/// The rectangle (x, y, w, h) of a cell `cells` wide at a row and column.
fn cell_rect(row: usize, col: usize, cells: usize) -> (f64, f64, f64, f64) {
    let x = FIRST_CELL.0 + col as f64 * (CELL.0 + CELL_GAP);
    let y = FIRST_CELL.1 + row as f64 * (CELL.1 + CELL_GAP);
    let w = CELL.0 * cells as f64 + CELL_GAP * (cells as f64 - 1.0);
    (x, y, w, CELL.1)
}

/// Every key with its cell.
pub fn cells() -> Vec<(Key, (f64, f64, f64, f64))> {
    let mut out = Vec::new();
    for (row, keys) in ROWS.iter().enumerate() {
        for (col, c) in keys.chars().enumerate() {
            out.push((Key::Char(c), cell_rect(row, col, 1)));
        }
    }
    out.push((Key::Del, cell_rect(3, DEL_COLUMN, 2)));
    out.push((Key::Ok, cell_rect(3, OK_COLUMN, 2)));
    out
}

/// The key under a tap (virtual screen); `None` outside the cells.
pub fn key_at(p: P2) -> Option<Key> {
    cells()
        .into_iter()
        .find(|(_, (x, y, w, h))| p.x >= *x && p.x < x + w && p.y >= *y && p.y < y + h)
        .map(|(k, _)| k)
}

/// The keypad while it is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keypad {
    name: String,
    /// Ticks since it opened.
    ticks: u32,
    /// The tick of the last refused OK.
    refused: Option<u32>,
}

impl Keypad {
    /// Open the keypad with a name to start from (empty for a new name).
    pub fn open(name: &str) -> Keypad {
        Keypad {
            name: name.to_string(),
            ticks: 0,
            refused: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn ticks(&self) -> u32 {
        self.ticks
    }

    /// One fixed tick.
    pub fn tick(&mut self) {
        self.ticks += 1;
    }

    /// Whether the hint shows a refused OK now.
    pub fn refused_now(&self) -> bool {
        self.refused.is_some_and(|t| self.ticks - t < REFUSED_TICKS)
    }

    /// One key; `Some(name)` when it accepts the name.
    fn press(&mut self, k: Key) -> Option<String> {
        match k {
            Key::Char(c) => {
                let c = c.to_ascii_uppercase();
                if (c.is_ascii_uppercase() || c.is_ascii_digit()) && self.name.len() < NAME_MAX {
                    self.name.push(c);
                }
                None
            }
            Key::Del => {
                self.name.pop();
                None
            }
            Key::Ok => {
                if self.name.is_empty() {
                    self.refused = Some(self.ticks);
                    None
                } else {
                    Some(self.name.clone())
                }
            }
        }
    }

    /// The input of one frame: taps on the cells, then physical keys in the order they were
    /// pressed. Nothing counts in the first 0.5 s. Returns the name when it is accepted.
    pub fn input(&mut self, taps: &[P2], keys: &[KeyIn]) -> Option<String> {
        if self.ticks < QUIET_TICKS {
            return None;
        }
        let presses = taps.iter().filter_map(|p| key_at(*p)).chain(keys.iter().map(|k| match k {
            KeyIn::Char(c) => Key::Char(*c),
            KeyIn::Backspace => Key::Del,
            KeyIn::Accept => Key::Ok,
        }));
        for k in presses.collect::<Vec<_>>() {
            if let Some(name) = self.press(k) {
                return Some(name);
            }
        }
        None
    }
}

const SLATE: Rgba = [0.15, 0.18, 0.23, 1.0];
const SLATE_EDGE: Rgba = [0.42, 0.48, 0.56, 1.0];
const DARK_RED: Rgba = [0.46, 0.1, 0.1, 1.0];
const OK_GREEN: Rgba = [0.16, 0.56, 0.26, 1.0];
const OK_GREY: Rgba = [0.34, 0.36, 0.4, 1.0];

/// A text "centred at y": its base line 0.36 sizes below y.
fn centred_on(cy: f64, size: f64) -> f64 {
    cy + crate::screens::CAP_CENTRE * size
}

fn text(key: &'static str, text: String, size: f64, colour: Rgba, x: f64, baseline: f64, align: Align) -> TextItem {
    TextItem {
        key,
        text,
        size,
        colour,
        x,
        baseline,
        align,
    }
}

/// What the keypad draws over the 98% black: cell boxes and the name line, cell edges, and
/// the words.
pub fn keypad_layer(k: &Keypad, words: &Words, fm: &FontMetrics) -> (Vec<FilledBox>, Vec<Edge>, Vec<TextItem>) {
    let mut boxes: Vec<FilledBox> = vec![((390.0, 183.0, 500.0, 3.0), [GOLD[0], GOLD[1], GOLD[2], 0.7])];
    let mut edges: Vec<Edge> = Vec::new();
    let mut texts = vec![
        text("name_title", words.text("name_title", &[]), 44.0, WHITE, 640.0, centred_on(66.0, 44.0), Align::Centre),
        text("name_sub", words.text("name_sub", &[]), 20.0, GREY, 640.0, centred_on(108.0, 20.0), Align::Centre),
    ];
    let name_w = fm.width(&k.name, 64.0);
    if !k.name.is_empty() {
        texts.push(text("name", k.name.clone(), 64.0, GOLD, 640.0, 173.0, Align::Centre));
    }
    if k.name.len() < NAME_MAX && (k.ticks / BLINK_TICKS) % 2 == 0 {
        texts.push(text("cursor", "_".to_string(), 64.0, GOLD, 640.0 + name_w / 2.0, 173.0, Align::Left));
    }
    for (key, r) in cells() {
        let (x, y, w, h) = r;
        let (fill, label, size, label_key): (Rgba, String, f64, &'static str) = match key {
            Key::Char(c) => (SLATE, c.to_string(), 38.0, "key_char"),
            Key::Del => (DARK_RED, words.text("key_del", &[]), 30.0, "key_del"),
            Key::Ok => (if k.name.is_empty() { OK_GREY } else { OK_GREEN }, words.text("key_ok", &[]), 30.0, "key_ok"),
        };
        boxes.push((r, fill));
        edges.push((r, SLATE_EDGE, 2.0));
        texts.push(text(label_key, label, size, WHITE, x + w / 2.0, centred_on(y + h / 2.0, size), Align::Centre));
    }
    if k.name.is_empty() {
        let (size, alpha) = if k.refused_now() {
            (26.0, 1.0)
        } else {
            let t = f64::from(k.ticks) / 60.0;
            (24.0, 0.7 + 0.3 * (2.0 * std::f64::consts::PI * t).cos())
        };
        let c = [GOLD[0], GOLD[1], GOLD[2], alpha as f32];
        texts.push(text("name_empty", words.text("name_empty", &[]), size, c, 640.0, centred_on(640.0, size), Align::Centre));
    } else {
        texts.push(text("name_next", words.text("name_next", &[]), 24.0, WHITE, 640.0, centred_on(640.0, 24.0), Align::Centre));
    }
    (boxes, edges, texts)
}
