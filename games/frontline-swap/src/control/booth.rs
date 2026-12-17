//! The booth set of docs/spec/G11_booth_flow.md: the GAMES button, the idle return and the
//! shared name. `Booth` is the pure part of the flow: time, inputs and the stored name go in;
//! "go to the menu", "clear the name" and "write the name" come out as `BoothOut`. In the
//! browser the page-change script `booth.js` carries them out; the native window has no booth.

use glyph_sheet::Layout;

use crate::board::scores::{Layer, Part};
use crate::board::words::{Label, Words};
use crate::board::{at, Rgba, Shape, WHITE};

/// The menu page, from a game page (section 1).
pub const MENU_ADDRESS: &str = "../index.html";
/// Time without input before the page goes back to the menu: 20 s, in microseconds.
pub const IDLE_MICROS: u64 = 20_000_000;
/// The local storage key of the shared name.
pub const NAME_KEY: &str = "booth.v1.name";
/// The local storage key of the "next player" signal (read by `booth.js`).
pub const RESET_KEY: &str = "booth.v1.reset";
/// At most this many letters and digits in a name.
pub const NAME_MAX: usize = 8;

/// A stored value as a name: other characters dropped, small letters made capitals, the first
/// 8 kept; `None` when nothing is left.
pub fn clean_name(value: &str) -> Option<String> {
    let name: String = value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .take(NAME_MAX)
        .collect();
    (!name.is_empty()).then_some(name)
}

/// Whether an address is a relative path on the same site (section 5): no scheme, not starting
/// with `/` or a blank, and no backslash or control character anywhere.
pub fn address_ok(address: &str) -> bool {
    let Some(first) = address.chars().next() else {
        return false;
    };
    if first == '/' || first.is_whitespace() {
        return false;
    }
    if address.chars().any(|c| c == '\\' || c.is_control()) {
        return false;
    }
    // A scheme is a colon before the first slash, question mark or hash.
    match address.find([':', '/', '?', '#']) {
        Some(i) => !address[i..].starts_with(':'),
        None => true,
    }
}

/// Seconds of a frame as whole microseconds, so the idle count does not drift.
pub fn micros(seconds: f64) -> u64 {
    (seconds.max(0.0) * 1_000_000.0).round() as u64
}

/// What the page has to do outside the game, in this order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoothOut {
    /// Write the name to `NAME_KEY`.
    WriteName(String),
    /// Remove `NAME_KEY`.
    ClearName,
    /// Change the page to this address, with a replace.
    Go(String),
}

/// Why the page goes away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leave {
    /// The GAMES button: a tap on it or Esc.
    Button,
    /// 20 s without input outside a match.
    Idle,
    /// Another window changed `RESET_KEY`.
    NextPlayer,
}

/// The booth flow of one page visit. Off in the native window: no button, no idle return.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Booth {
    on: bool,
    idle: u64,
    held: bool,
    leaving: Option<Leave>,
    out: Vec<BoothOut>,
}

impl Booth {
    /// The native window: nothing of the booth.
    pub fn off() -> Booth {
        Booth::default()
    }

    /// A web page of the booth set.
    pub fn on() -> Booth {
        Booth { on: true, ..Booth::default() }
    }

    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Why the page was told to change, once it was.
    pub fn leaving(&self) -> Option<Leave> {
        self.leaving
    }

    /// Time without input so far.
    pub fn idle_micros(&self) -> u64 {
        self.idle
    }

    /// One frame of `micros`. `counting`: no match runs and the window is not upright; `input`:
    /// a key, a mouse button or a finger went down or is held in this frame. True when the
    /// page goes away now: then the name is cleared first.
    pub fn frame(&mut self, micros: u64, counting: bool, input: bool) -> bool {
        if !self.on || self.leaving.is_some() {
            return false;
        }
        if self.held || !counting || input {
            self.idle = 0;
            return false;
        }
        self.idle += micros;
        if self.idle >= IDLE_MICROS {
            self.out.push(BoothOut::ClearName);
            return self.go(MENU_ADDRESS, Leave::Idle);
        }
        false
    }

    /// Hold the idle count at 0 (`true`), or let it run again (`false`). Either way the count
    /// starts again from 0: the page holds it until the ready signal of the page shell (G12
    /// section 3), and keeps holding it when the answer says that a help screen stays up
    /// (G12 section 5.1).
    pub fn hold(&mut self, held: bool) {
        self.held = held;
        self.idle = 0;
    }

    /// Tell the page to change to `address`. Refused (and the page stays) when the booth is
    /// off, the page is already leaving, or the address is not a relative one.
    pub fn go(&mut self, address: &str, why: Leave) -> bool {
        if !self.on || self.leaving.is_some() || !address_ok(address) {
            return false;
        }
        self.leaving = Some(why);
        self.out.push(BoothOut::Go(address.to_string()));
        true
    }

    /// OK on the keypad: the name goes to the shared key.
    pub fn name_given(&mut self, name: &str) {
        if self.on && self.leaving.is_none() {
            self.out.push(BoothOut::WriteName(name.to_string()));
        }
    }

    /// What is left to do, oldest first.
    pub fn take(&mut self) -> Vec<BoothOut> {
        std::mem::take(&mut self.out)
    }
}

/// The GAMES button (section 2): x 18..162, y 82..130 as x, y, w, h.
pub const BUTTON: (f64, f64, f64, f64) = (18.0, 82.0, 144.0, 48.0);
/// The box: black 60%, 85% while pressed.
pub const BUTTON_FILL: f64 = 0.60;
pub const BUTTON_FILL_PRESSED: f64 = 0.85;
/// The 2 px white edge at 70%.
pub const BUTTON_EDGE: f64 = 0.70;
/// `btn_games` 26 px white, centred at x 108, base line 115.
pub const WORD_SIZE: f64 = 26.0;
pub const WORD_X: f64 = 108.0;
pub const WORD_BASELINE: f64 = 115.0;

const BLACK: Rgba = [0, 0, 0, 255];

/// Whether a tap lands on the button (its edges included).
pub fn on_button(p: (f64, f64)) -> bool {
    let (x, y, w, h) = BUTTON;
    p.0 >= x && p.0 <= x + w && p.1 >= y && p.1 <= y + h
}

/// The button as a layer of pictures: the box, its edge, a white triangle pointing left (tip at
/// (33, 106), base x 51, 22 high) and the word; one part, with the box of the word inside it.
pub fn games_button(pressed: bool, w: &Words, layout: &Layout) -> Layer {
    let mut layer = Layer::default();
    let (x, y, bw, bh) = BUTTON;
    let fill = if pressed { BUTTON_FILL_PRESSED } else { BUTTON_FILL };
    layer.shape("btn_games", Shape::Rect { x, y, w: bw, h: bh, colour: at(BLACK, fill) });
    layer.shape("btn_games", Shape::Edge { x, y, w: bw, h: bh, thickness: 2.0, colour: at(WHITE, BUTTON_EDGE) });
    layer.shape("btn_games", Shape::Triangle { a: (33.0, 106.0), b: (51.0, 95.0), c: (51.0, 117.0), colour: WHITE });
    let word = Label::centred(layout, "btn_games", w.text("btn_games", &[]), WORD_SIZE, WORD_X, WORD_BASELINE, WHITE);
    let inner: Vec<_> = word.glyph_box(layout).into_iter().collect();
    layer.label(word);
    layer.parts.push(Part { name: "GAMES button".to_string(), area: BUTTON, inner });
    layer
}

/// The page-change script of the page (`booth.js`).
#[cfg(target_arch = "wasm32")]
pub mod browser {
    extern "C" {
        fn booth_go(address: *const u8, len: u32) -> i32;
        fn booth_reset_seen() -> i32;
        fn booth_remove(key: *const u8, len: u32);
    }

    /// The version of the page-change script this program expects.
    #[no_mangle]
    pub extern "C" fn booth_crate_version() -> u32 {
        1
    }

    /// Change the page to `address` with a replace; false when the script refused it.
    pub fn go(address: &str) -> bool {
        // SAFETY: the pointer and length are of a live string of this call.
        unsafe { booth_go(address.as_ptr(), address.len() as u32) == 1 }
    }

    /// Whether another window changed the "next player" key since this page opened.
    pub fn reset_seen() -> bool {
        // SAFETY: a plain call into the page's script.
        unsafe { booth_reset_seen() == 1 }
    }

    /// Remove a key of the local storage (nothing when storage is blocked).
    pub fn remove(key: &str) {
        // SAFETY: the pointer and length are of a live string of this call.
        unsafe { booth_remove(key.as_ptr(), key.len() as u32) }
    }
}
