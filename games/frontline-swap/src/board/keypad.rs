//! The name keypad of docs/spec/G10b_frontline_swap_web_board.md, section 4 (input as G6
//! section 4), and the name line of the start band (section 3). A pure part: taps and physical
//! keys go in, the name comes out, and the layer to draw is a list of pictures with the parts
//! of the overlap check, so every key and text box is checked without a window.

use glyph_sheet::Layout;

use super::scores::{Layer, Part, GOLD, NAME_MAX};
use super::screen::GREY;
use super::words::{width_at, word_step, Label, Value, Words};
use super::{at, Rgba, Shape, SCREEN_H, SCREEN_W, WHITE};

/// One cell is this big, with this gap, and the first cell's top-left corner is here.
pub const CELL: (f64, f64) = (84.0, 66.0);
pub const CELL_GAP: f64 = 6.0;
pub const FIRST_CELL: (f64, f64) = (33.0, 160.0);
/// The rows of letter and digit keys; the last row also has DEL from column 6 and OK from
/// column 8, each 174 x 66.
pub const ROWS: [&str; 4] = ["1234567890", "ABCDEFGHIJ", "KLMNOPQRST", "UVWXYZ"];
pub const DEL_COLUMN: usize = 6;
pub const OK_COLUMN: usize = 8;
/// For the first 0.5 s after the keypad opens no input counts.
pub const QUIET_MICROS: u64 = 500_000;
/// After a refused OK the hint is steady for 1.5 s.
pub const REFUSED_MICROS: u64 = 1_500_000;
/// The next place and the hint blink every 0.5 s.
pub const BLINK_MICROS: u64 = 500_000;
/// A cell shows as pressed for this long after it counted.
pub const PRESSED_MICROS: u64 = 100_000;
/// The layer over the whole virtual screen.
pub const LAYER: Rgba = [10, 13, 18, 255];
pub const LAYER_SHARE: f64 = 0.94;
pub const DEL_ORANGE: Rgba = [255, 160, 50, 255];
/// The size of the words of the keys and of the name.
pub const KEY_SIZE: f64 = 34.0;
pub const NAME_SIZE: f64 = 64.0;
pub const NAME_BASELINE: f64 = 136.0;
/// The name line of the start band: its box and its words (G19 2.2, in place of the box
/// y 222..262 and the base line 250 of G10b section 3). The box is also its tap area. G24 2.1:
/// the box starts 3 px lower (it was y 196..232) and is 34 px high, so that it keeps at least
/// 4 px from every line of the band and 6 px from every bar (G38 F4, in place of every column
/// and number); its left and right edges stay. The words are drawn at 28 px (they were 30) on
/// the base line 224 (it was 223), so that they lie inside the box without touching its edge.
pub const NAME_LINE_BOX: (f64, f64, f64, f64) = (180.0, 199.0, 600.0, 34.0);
pub const NAME_LINE_SIZE: f64 = 28.0;
pub const NAME_LINE_BASELINE: f64 = 224.0;
/// The width of the edge of the name line box, drawn inside the box.
pub const NAME_LINE_EDGE: f64 = 1.0;

/// A key of the keypad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Del,
    Ok,
}

/// A physical key, by its place on the keyboard (so an input method does not get in the way).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Physical {
    /// A letter key A-Z or a digit key 0-9 (the top row or the number pad).
    Char(char),
    Backspace,
    /// Space or Enter.
    Accept,
}

/// A physical key going down, with whether Ctrl, Alt or Cmd was held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyIn {
    pub key: Physical,
    pub ctrl_alt_cmd: bool,
}

impl KeyIn {
    pub fn plain(key: Physical) -> KeyIn {
        KeyIn { key, ctrl_alt_cmd: false }
    }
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

fn in_rect(p: (f64, f64), r: (f64, f64, f64, f64)) -> bool {
    p.0 >= r.0 && p.0 < r.0 + r.2 && p.1 >= r.1 && p.1 < r.1 + r.3
}

/// The key under a tap (virtual screen); `None` outside the cells.
pub fn key_at(p: (f64, f64)) -> Option<Key> {
    cells().into_iter().find(|(_, r)| in_rect(p, *r)).map(|(k, _)| k)
}

/// Whether a tap lands on the name line of the start band.
pub fn on_name_line(p: (f64, f64)) -> bool {
    in_rect(p, NAME_LINE_BOX)
}

/// The keypad while it is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keypad {
    name: String,
    /// Real time since it opened, in microseconds.
    micros: u64,
    /// The time of the last refused OK.
    refused: Option<u64>,
    /// The last key that counted, and when.
    pressed: Option<(Key, u64)>,
}

impl Keypad {
    /// Open the keypad with a name to start from (empty for a new name).
    pub fn open(name: &str) -> Keypad {
        Keypad { name: name.to_string(), micros: 0, refused: None, pressed: None }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Real time since it opened, in microseconds.
    pub fn micros(&self) -> u64 {
        self.micros
    }

    /// Add the real time of a frame.
    pub fn advance(&mut self, micros: u64) {
        self.micros += micros;
    }

    /// Whether the hint is steady after a refused OK now.
    pub fn refused_now(&self) -> bool {
        self.refused.is_some_and(|t| self.micros - t < REFUSED_MICROS)
    }

    /// Whether the blinking things are on now.
    pub fn blink_on(&self) -> bool {
        (self.micros / BLINK_MICROS) % 2 == 0
    }

    /// The key shown as pressed now.
    pub fn pressed_now(&self) -> Option<Key> {
        self.pressed.filter(|&(_, t)| self.micros - t < PRESSED_MICROS).map(|(k, _)| k)
    }

    /// One key; `Some(name)` when it accepts the name.
    fn press(&mut self, k: Key) -> Option<String> {
        self.pressed = Some((k, self.micros));
        match k {
            Key::Char(c) => {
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
                    self.refused = Some(self.micros);
                    None
                } else {
                    Some(self.name.clone())
                }
            }
        }
    }

    /// The input of one frame: taps on the cells (outside them they do nothing), then physical
    /// keys in the order they were pressed; keys held with Ctrl, Alt or Cmd type nothing.
    /// Nothing counts in the first 0.5 s. Returns the name when it is accepted.
    pub fn input(&mut self, taps: &[(f64, f64)], keys: &[KeyIn]) -> Option<String> {
        if self.micros < QUIET_MICROS {
            return None;
        }
        let from_keys = keys.iter().filter(|k| !k.ctrl_alt_cmd).map(|k| match k.key {
            Physical::Char(c) => Key::Char(c.to_ascii_uppercase()),
            Physical::Backspace => Key::Del,
            Physical::Accept => Key::Ok,
        });
        let presses: Vec<Key> = taps.iter().filter_map(|p| key_at(*p)).chain(from_keys).collect();
        for k in presses {
            if let Some(name) = self.press(k) {
                return Some(name);
            }
        }
        None
    }
}

/// The left edge and width of the name field: as wide as 8 underscores at 64 px, centred at
/// x 480.
pub fn name_field(layout: &Layout) -> (f64, f64) {
    let one = width_at(layout, word_step("name", NAME_SIZE, "_"), "_", NAME_SIZE);
    let w = one * NAME_MAX as f64;
    (SCREEN_W / 2.0 - w / 2.0, w)
}

/// What the keypad draws over the screen: the layer, the title and the line under it, the
/// name and its places, the cells with their words, and the hint. `distance` is the distance
/// of the match when the keypad opened from a result screen (in mm).
pub fn keypad_layer(k: &Keypad, distance: Option<u64>, w: &Words, layout: &Layout) -> Layer {
    let mut layer = Layer::default();
    layer.shape("name_layer", Shape::Rect { x: 0.0, y: 0.0, w: SCREEN_W, h: SCREEN_H, colour: at(LAYER, LAYER_SHARE) });
    let centred = |key, text, size, y, colour| Label::centred(layout, key, text, size, SCREEN_W / 2.0, y, colour);
    layer.text_part(layout, "name_title", centred("name_title", w.text("name_title", &[]), 44.0, 50.0, WHITE));
    let sub = match distance {
        Some(mm) => centred("name_sub_run", w.text("name_sub_run", &[("m", super::words::metres(mm))]), 20.0, 76.0, GREY),
        None => centred("name_sub", w.text("name_sub", &[]), 20.0, 76.0, GREY),
    };
    layer.text_part(layout, "name_sub", sub);

    // The name, left-aligned in its field; a 4 px line under each empty place.
    let (left, field_w) = name_field(layout);
    let place_w = field_w / NAME_MAX as f64;
    if !k.name.is_empty() {
        layer.text_part(layout, "name", Label::left("name", k.name.clone(), NAME_SIZE, left, NAME_BASELINE, GOLD));
    }
    for i in k.name.len()..NAME_MAX {
        let next = i == k.name.len();
        if next && !k.blink_on() {
            continue;
        }
        let colour = if next { GOLD } else { at(WHITE, 0.35) };
        let line = (left + i as f64 * place_w + 3.0, NAME_BASELINE + 8.0, place_w - 6.0, 4.0);
        layer.shape("name_place", Shape::Rect { x: line.0, y: line.1, w: line.2, h: line.3, colour });
        layer.parts.push(Part { name: format!("name place {}", i + 1), area: line, inner: Vec::new() });
    }

    // The keys.
    let pressed = k.pressed_now();
    for (key, r) in cells() {
        let (x, y, cw, ch) = r;
        let fill = if pressed == Some(key) { 0.22 } else { 0.07 };
        layer.shape("key_cell", Shape::Rect { x, y, w: cw, h: ch, colour: at(WHITE, fill) });
        layer.shape("key_cell", Shape::Edge { x, y, w: cw, h: ch, thickness: 2.0, colour: at(WHITE, 0.30) });
        let (lk, text, colour): (&'static str, String, Rgba) = match key {
            Key::Char(c) => ("key_char", c.to_string(), WHITE),
            Key::Del => ("key_del", w.text("key_del", &[]), DEL_ORANGE),
            Key::Ok => ("key_ok", w.text("key_ok", &[]), if k.name.is_empty() { GREY } else { GOLD }),
        };
        // The words centred in the cell: the middle of the capital height on the middle line.
        let l = Label::centred(layout, lk, text, KEY_SIZE, x + cw / 2.0, y + ch / 2.0 + 0.36 * KEY_SIZE, colour);
        let inner: Vec<_> = l.glyph_box(layout).into_iter().collect();
        layer.label(l);
        let name = match key {
            Key::Char(c) => format!("key {c}"),
            Key::Del => "key DEL".to_string(),
            Key::Ok => "key OK".to_string(),
        };
        layer.parts.push(Part { name, area: r, inner });
    }

    // The hint under the keys.
    if k.name.is_empty() {
        if k.refused_now() || k.blink_on() {
            layer.text_part(layout, "name_empty", centred("name_empty", w.text("name_empty", &[]), 24.0, 488.0, GOLD));
        }
    } else {
        layer.text_part(layout, "name_next", centred("name_next", w.text("name_next", &[]), 24.0, 488.0, WHITE));
    }
    layer
}

/// The name line of the start band: a box with a 1 px white edge at 25% and `name_line`.
pub fn name_line(name: &str, w: &Words, layout: &Layout) -> Layer {
    let mut layer = Layer::default();
    let (x, y, bw, bh) = NAME_LINE_BOX;
    layer.shape("name_line", Shape::Edge { x, y, w: bw, h: bh, thickness: NAME_LINE_EDGE, colour: at(WHITE, 0.25) });
    let l = Label::centred(layout, "name_line", w.text("name_line", &[("name", Value::Text(name))]), NAME_LINE_SIZE, SCREEN_W / 2.0, NAME_LINE_BASELINE, WHITE);
    let inner: Vec<_> = l.glyph_box(layout).into_iter().collect();
    layer.label(l);
    layer.parts.push(Part { name: "name line".to_string(), area: NAME_LINE_BOX, inner });
    layer
}
