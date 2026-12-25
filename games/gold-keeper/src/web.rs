//! The page around the game (G6): the materials it loads, the stored board, the name flow with
//! the keypad, the BEST 3 board box and the upright pause. `Page` is pure apart from its store:
//! frames of input go in, sounds and a `Frame` come out, so the whole flow is tested natively
//! with a store in memory. In the browser the store is the page's local storage (`WebStore`).
//! The web page is also part of the booth set of G11 (`booth`): the GAMES button, the idle
//! return and the shared name.

pub mod booth;
pub mod shell;

use crate::board::{Board, Got, Row, Store, NO_NAME};
use booth::{clean_name, micros, on_button, Booth, BoothOut, Leave, MENU_ADDRESS, NAME_KEY};
use crate::font::{Align, FontMetrics};
use crate::keypad::{keypad_layer, KeyIn, Keypad};
use crate::pacing::Pacer;
use crate::rules::Phase;
use crate::screens::{
    frame, result_frame, result_items, result_lines, start_box_frame, Edge, FilledBox, Frame, Game, Rgba, TextItem,
    GOLD, RESULT_PRESS_DELAY, SKY_BLUE, WHITE,
};
use crate::sheet::{ClipId, Rig, SheetData, P2};
use crate::sound::Cue;
use crate::upright::UprightGate;
use crate::view::Stage;
use crate::words::{Value, Words};

/// The files the game loads, as paths under `materials/`. The web set has each of them under
/// `assets/` at the same path.
pub const FONT_FILE: &str = "font/c9_ko_subset.otf";
pub const ART_DIR: &str = "gold-keeper/art";
pub const BG_FILE: &str = "gold-keeper/art/bg.png";
/// The sounds, in the order of `SoundId::ALL`.
pub const SOUND_FILES: [&str; 9] = [
    "sound/whoosh.wav",
    "sound/wind.wav",
    "sound/latch.wav",
    "sound/click.wav",
    "sound/step_0.wav",
    "sound/step_1.wav",
    "sound/step_2.wav",
    "sound/step_3.wav",
    "sound/step_4.wav",
];
/// The license texts that go next to the files they cover: (path under `assets/`, path under
/// `materials/`).
pub const LICENSE_FILES: [(&str, &str); 3] = [
    ("font/LICENSE_OFL_noto_sans_cjk.txt", "licenses/LICENSE_OFL_noto_sans_cjk.txt"),
    ("sound/LICENSE_kenney_rpg.txt", "licenses/LICENSE_kenney_rpg.txt"),
    ("sound/LICENSE_kenney_impact.txt", "licenses/LICENSE_kenney_impact.txt"),
];

/// Every file of `web/gold-and-gone/assets/`: (path under `assets/`, path under `materials/`).
pub fn asset_files() -> Vec<(String, String)> {
    let mut out = vec![(FONT_FILE.to_string(), FONT_FILE.to_string())];
    for id in ClipId::ALL {
        for ext in ["txt", "png"] {
            let p = format!("{ART_DIR}/{}.{ext}", id.file_stem());
            out.push((p.clone(), p));
        }
    }
    out.push((BG_FILE.to_string(), BG_FILE.to_string()));
    out.extend(SOUND_FILES.iter().map(|p| (p.to_string(), p.to_string())));
    out.extend(LICENSE_FILES.iter().map(|(a, m)| (a.to_string(), m.to_string())));
    out
}

/// The materials of the game, loaded.
pub struct Materials {
    pub font: Vec<u8>,
    /// Frame data and sheets of the nine clips, in the order of `ClipId::ALL`.
    pub data: Vec<String>,
    pub sheets: Vec<Vec<u8>>,
    pub bg: Vec<u8>,
    /// In the order of `SoundId::ALL`.
    pub sounds: Vec<Vec<u8>>,
}

#[cfg(not(target_arch = "wasm32"))]
macro_rules! material {
    ($p:literal) => {
        include_bytes!(concat!("../../../materials/", $p)).to_vec()
    };
}

impl Materials {
    /// The materials built into the native program.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn built_in() -> Materials {
        let data = [
            material!("gold-keeper/art/scout_idle.txt"),
            material!("gold-keeper/art/scout_look.txt"),
            material!("gold-keeper/art/scout_pick.txt"),
            material!("gold-keeper/art/scout_run.txt"),
            material!("gold-keeper/art/scout_stop.txt"),
            material!("gold-keeper/art/hunter_run.txt"),
            material!("gold-keeper/art/hunter_stop.txt"),
            material!("gold-keeper/art/hunter_reach.txt"),
            material!("gold-keeper/art/hunter_lost.txt"),
        ];
        Materials {
            font: material!("font/c9_ko_subset.otf"),
            data: data.into_iter().map(|b| String::from_utf8(b).expect("frame data is text")).collect(),
            sheets: vec![
                material!("gold-keeper/art/scout_idle.png"),
                material!("gold-keeper/art/scout_look.png"),
                material!("gold-keeper/art/scout_pick.png"),
                material!("gold-keeper/art/scout_run.png"),
                material!("gold-keeper/art/scout_stop.png"),
                material!("gold-keeper/art/hunter_run.png"),
                material!("gold-keeper/art/hunter_stop.png"),
                material!("gold-keeper/art/hunter_reach.png"),
                material!("gold-keeper/art/hunter_lost.png"),
            ],
            bg: material!("gold-keeper/art/bg.png"),
            sounds: vec![
                material!("sound/whoosh.wav"),
                material!("sound/wind.wav"),
                material!("sound/latch.wav"),
                material!("sound/click.wav"),
                material!("sound/step_0.wav"),
                material!("sound/step_1.wav"),
                material!("sound/step_2.wav"),
                material!("sound/step_3.wav"),
                material!("sound/step_4.wav"),
            ],
        }
    }

    /// Load the materials from files under `prefix` (`assets/` in the browser), with the
    /// engine's file loader; the font is already loaded (it draws the loading word).
    pub async fn fetch(prefix: &str, font: Vec<u8>) -> Result<Materials, String> {
        async fn get(prefix: &str, path: &str) -> Result<Vec<u8>, String> {
            macroquad::file::load_file(&format!("{prefix}{path}"))
                .await
                .map_err(|e| format!("{path}: {e}"))
        }
        let mut data = Vec::new();
        let mut sheets = Vec::new();
        for id in ClipId::ALL {
            let text = get(prefix, &format!("{ART_DIR}/{}.txt", id.file_stem())).await?;
            data.push(String::from_utf8(text).map_err(|e| e.to_string())?);
            sheets.push(get(prefix, &format!("{ART_DIR}/{}.png", id.file_stem())).await?);
        }
        let mut sounds = Vec::new();
        for p in SOUND_FILES {
            sounds.push(get(prefix, p).await?);
        }
        Ok(Materials {
            font,
            data,
            sheets,
            bg: get(prefix, BG_FILE).await?,
            sounds,
        })
    }

    /// The nine clips' data.
    pub fn rig(&self) -> Result<Rig, String> {
        let clips = self
            .data
            .iter()
            .zip(ClipId::ALL)
            .map(|(t, id)| SheetData::parse(t).map_err(|e| format!("{}: {e}", id.file_stem())))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Rig { clips })
    }
}

/// The input of one frame of the page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrameInput {
    /// The one button: Space, a left click or a new touch.
    pub press: bool,
    /// Where clicks and new touches landed, on the virtual screen.
    pub taps: Vec<P2>,
    /// Physical keys in the order they were pressed.
    pub keys: Vec<KeyIn>,
    /// Enter was pressed.
    pub enter: bool,
    /// Esc went down (G11: the GAMES button).
    pub escape: bool,
    /// Input for the idle count of G11: a key went down, or a mouse button or a finger is down
    /// (going down or held). Moving the mouse is not input.
    pub active: bool,
}

impl FrameInput {
    /// Whether this frame has input for the idle count.
    pub fn any(&self) -> bool {
        self.active || self.press || self.enter || self.escape || !self.taps.is_empty() || !self.keys.is_empty()
    }
}

/// Where the keypad was opened from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeypadFrom {
    Result,
    StartBox,
}

/// The name button of the start box (G6 section 5).
pub const NAME_BUTTON: (f64, f64, f64, f64) = (480.0, 588.0, 500.0, 62.0);
/// The BEST 3 board box (G6 section 6).
pub const BOARD_BOX: (f64, f64, f64, f64) = (444.0, 424.0, 520.0, 196.0);
/// Base lines of the three board rows.
pub const BOARD_ROWS: [f64; 3] = [492.0, 524.0, 556.0];
/// This match's row and its band pulse every 0.5 s.
pub const PULSE_SECONDS: f64 = 0.5;

/// The page: the game, the store and board, the name and the keypad, the pacer and the
/// upright gate.
pub struct Page<S: Store> {
    game: Game,
    store: S,
    board: Board,
    name: Option<String>,
    keypad: Option<(Keypad, KeypadFrom)>,
    /// This match's row as it is stored now.
    mine: Option<Row>,
    /// The best for this seed before this match's row was added.
    best_before: Option<u32>,
    pacer: Pacer,
    gate: UprightGate,
    booth: Booth,
}

impl<S: Store> Page<S> {
    /// A page visit: the board is got from the store once at the start. No booth (the native
    /// window).
    pub fn new(seed: u64, mut store: S) -> Page<S> {
        let board = Board::open(&mut store);
        Page {
            game: Game::new(seed),
            store,
            board,
            name: None,
            keypad: None,
            mine: None,
            best_before: None,
            pacer: Pacer::new(),
            gate: UprightGate::new(),
            booth: Booth::off(),
        }
    }

    /// A page visit of the booth set (the web page): as `new`, and the shared name is got
    /// once at the start; if there is one, it is the name of this visit from the first match on.
    pub fn with_booth(seed: u64, store: S) -> Page<S> {
        let mut page = Page::new(seed, store);
        page.name = match page.store.get(NAME_KEY) {
            Got::Value(v) => clean_name(&v),
            Got::NoKey | Got::Failed => None,
        };
        page.booth = Booth::on();
        page
    }

    pub fn booth(&self) -> &Booth {
        &self.booth
    }

    /// Hold the idle count of the booth at 0, or let it run again from 0 (G12 sections 3 and
    /// 5.1: held until the ready signal, and while a help screen stays up).
    pub fn hold_idle(&mut self, held: bool) {
        self.booth.hold(held);
    }

    /// What the page has to do outside the game (write or clear the name, change the page).
    pub fn booth_out(&mut self) -> Vec<BoothOut> {
        self.booth.take()
    }

    /// Whether the page was told to change: from then on it takes no input, stores nothing and
    /// starts nothing.
    pub fn leaving(&self) -> bool {
        self.booth.leaving().is_some()
    }

    /// The "next player" signal: go to the menu at once, also in the middle of a match (that
    /// match is not stored).
    pub fn next_player(&mut self) {
        self.booth.go(MENU_ADDRESS, Leave::NextPlayer);
    }

    /// Whether a match is running (not the preview, the start box or the result screen).
    pub fn match_running(&self) -> bool {
        !matches!(self.game.real().phase(), Phase::Ready | Phase::Over)
    }

    /// Whether the GAMES button shows: in the booth, no match running and the keypad closed.
    /// It stays while the page goes away by it.
    pub fn games_button_shown(&self) -> bool {
        self.booth.is_on()
            && !self.match_running()
            && self.keypad.is_none()
            && matches!(self.booth.leaving(), None | Some(Leave::Button))
    }

    pub fn game(&self) -> &Game {
        &self.game
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    pub fn store_mut(&mut self) -> &mut S {
        &mut self.store
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn keypad(&self) -> Option<&Keypad> {
        self.keypad.as_ref().map(|(k, _)| k)
    }

    /// This match's row as it is stored now.
    pub fn mine(&self) -> Option<&Row> {
        self.mine.as_ref()
    }

    pub fn best_before(&self) -> Option<u32> {
        self.best_before
    }

    /// Whether the window was upright at the last frame.
    pub fn upright(&self) -> bool {
        self.gate.paused()
    }

    fn on_start_box(&self) -> bool {
        self.game.real().phase() == Phase::Ready && self.game.preview().is_none()
    }

    /// One frame of `dt` seconds in a window of `width` x `height`, at the browser time
    /// `now_ms`. Returns the sounds to play.
    pub fn frame(&mut self, dt: f64, width: f64, height: f64, input: &FrameInput, stage: &Stage, now_ms: u64) -> Vec<Cue> {
        if self.leaving() {
            return Vec::new();
        }
        let Some(dt) = self.gate.frame(width, height, dt) else {
            // Upright: no time and no input; the idle count starts from 0 when turned back.
            self.booth.frame(0, false, false);
            return Vec::new();
        };
        if self.games_button_shown() && (input.escape || input.taps.iter().any(|p| on_button(*p))) {
            // The GAMES button: not a game press, no keypad, in no count.
            self.booth.go(MENU_ADDRESS, Leave::Button);
            return Vec::new();
        }
        if self.booth.frame(micros(dt), !self.match_running(), input.any()) {
            return Vec::new();
        }
        let mut press = input.press;
        if let Some((kp, from)) = &mut self.keypad {
            // The keypad has the input; the one button does not go on to the game.
            press = false;
            let from = *from;
            if let Some(name) = kp.input(&input.taps, &input.keys) {
                self.keypad = None;
                self.set_name(name, from);
            }
        } else if self.on_start_box()
            && self.name.is_some()
            && (input.enter || input.taps.iter().any(|p| in_rect(*p, NAME_BUTTON)))
        {
            // The name line is a button; this tap does not start the match.
            press = false;
            self.keypad = Some((Keypad::open(self.name.as_deref().unwrap_or("")), KeypadFrom::StartBox));
        }
        let mut cues = Vec::new();
        for p in self.pacer.frame(dt, press) {
            cues.extend(self.tick(p, stage, now_ms));
        }
        cues
    }

    /// One fixed tick.
    pub fn tick(&mut self, press: bool, stage: &Stage, now_ms: u64) -> Vec<Cue> {
        if let Some((kp, _)) = &mut self.keypad {
            kp.tick();
            return Vec::new();
        }
        if self.game.real().is_over() && self.name.is_none() {
            // The first result screen of the visit: a press from 1.0 s on opens the keypad.
            if press && self.game.over_ticks() >= RESULT_PRESS_DELAY {
                self.keypad = Some((Keypad::open(""), KeypadFrom::Result));
                return Vec::new();
            }
            return self.game.tick(false, stage);
        }
        let finished = self.game.finished();
        let cues = self.game.tick(press, stage);
        if self.game.finished() > finished {
            self.match_end(now_ms);
        }
        cues
    }

    /// The match is over: add it at once, with the current name or `---`.
    fn match_end(&mut self, now_ms: u64) {
        let real = self.game.real();
        let row = Row {
            name: self.name.clone().unwrap_or_else(|| NO_NAME.to_string()),
            score: u64::from(real.score()),
            seed: real.seed(),
            ms: now_ms,
        };
        self.best_before = self.board.match_end(&mut self.store, row.clone()).map(|b| b as u32);
        self.mine = Some(row);
    }

    /// OK on the keypad: set the name; from the result screen also rename this match's row.
    fn set_name(&mut self, name: String, from: KeypadFrom) {
        if from == KeypadFrom::Result {
            if let Some(row) = self.mine.clone() {
                if let Some(renamed) = self.board.rename(&mut self.store, &row, &name) {
                    self.mine = Some(renamed);
                } else {
                    // The row is gone: nothing is added back; it still shows the name.
                    self.mine = Some(Row { name: name.clone(), ..row });
                }
            }
        }
        self.booth.name_given(&name);
        self.name = Some(name);
    }

    /// What this frame shows.
    pub fn frame_state(&self, stage: &Stage, words: &Words, fm: &FontMetrics) -> Frame {
        let real = self.game.real();
        let mut f = if real.is_over() {
            self.result_frame(stage, words, fm)
        } else if self.on_start_box() {
            let mut f = start_box_frame(real, stage, words, fm);
            if let Some(name) = &self.name {
                let (boxes, edges, texts) = name_button(name, words);
                f.boxes.extend(boxes);
                f.edges.extend(edges);
                f.texts.extend(texts);
            }
            f
        } else {
            frame(&self.game, stage, words, fm)
        };
        if let Some((kp, _)) = &self.keypad {
            let (boxes, edges, texts) = keypad_layer(kp, words, fm);
            f.dark = 0.98;
            f.boxes = boxes;
            f.edges = edges;
            f.bands.clear();
            f.texts = texts;
            f.press_dot = None;
            f.red_flash = 0.0;
        }
        f
    }

    /// The result screen with the board box; before a name is given its last line asks for
    /// one.
    fn result_frame(&self, stage: &Stage, words: &Words, fm: &FontMetrics) -> Frame {
        let real = self.game.real();
        let mut f = result_frame(real, self.best_before, stage, words, fm);
        let mut lines = result_lines(real, self.best_before, words);
        if self.name.is_none() {
            if let Some(last) = lines.iter_mut().find(|l| l.0 == "res_again") {
                last.0 = "res_enter_name";
                last.1 = words.text("res_enter_name", &[("seed", Value::Whole(real.seed() as i64))]);
            }
        }
        f.texts = result_items(lines, fm);
        let t = f64::from(self.game.over_ticks()) / 60.0;
        let (boxes, texts) = board_box(&self.board, self.mine.as_ref(), real.seed(), t, words);
        f.boxes.extend(boxes);
        f.texts.extend(texts);
        f
    }
}

/// A point of a window of `width` x `height` pixels on the 1280 x 720 virtual screen, which
/// fills the window scaled by min(width/1280, height/720) and centred.
pub fn to_virtual(p: P2, width: f64, height: f64) -> P2 {
    use crate::view::{SCREEN_H, SCREEN_W};
    let s = (width / SCREEN_W).min(height / SCREEN_H);
    let (ox, oy) = ((width - SCREEN_W * s) / 2.0, (height - SCREEN_H * s) / 2.0);
    P2::new((p.x - ox) / s, (p.y - oy) / s)
}

fn in_rect(p: P2, r: (f64, f64, f64, f64)) -> bool {
    p.x >= r.0 && p.x < r.0 + r.2 && p.y >= r.1 && p.y < r.1 + r.3
}

fn item(key: &'static str, text: String, size: f64, colour: Rgba, x: f64, baseline: f64, align: Align) -> TextItem {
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

/// The name button of the start box: dark slate fill (90%), a thin gold edge (50%) and
/// `name_line` 24 px white centred at x 730, base line 628.
pub fn name_button(name: &str, words: &Words) -> (Vec<FilledBox>, Vec<Edge>, Vec<TextItem>) {
    (
        vec![(NAME_BUTTON, [0.15, 0.18, 0.23, 0.9])],
        vec![(NAME_BUTTON, [GOLD[0], GOLD[1], GOLD[2], 0.5], 1.5)],
        vec![item("name_line", words.text("name_line", &[("name", Value::Text(name))]), 24.0, WHITE, 730.0, 628.0, Align::Centre)],
    )
}

/// 0 .. 1 .. 0 every `PULSE_SECONDS`, at `t` seconds.
pub fn pulse(t: f64) -> f64 {
    0.5 - 0.5 * (2.0 * std::f64::consts::PI * t / PULSE_SECONDS).cos()
}

/// The BEST 3 board box under the result box (G6 section 6), `t` seconds after the match
/// ended: the box and this match's band, and the words.
pub fn board_box(board: &Board, mine: Option<&Row>, seed: u64, t: f64, words: &Words) -> (Vec<FilledBox>, Vec<TextItem>) {
    let mut boxes: Vec<FilledBox> = vec![(BOARD_BOX, [0.0, 0.0, 0.0, 0.88])];
    let mut texts = vec![item("board_title", words.text("board_title", &[]), 22.0, SKY_BLUE, 704.0, 456.0, Align::Centre)];
    let p = pulse(t);
    let rank = board.rank(seed);
    let mine_place = mine.and_then(|m| board.place(m));
    for (i, (row, baseline)) in rank.iter().zip(BOARD_ROWS).enumerate() {
        let is_mine = mine_place == Some(i + 1);
        let colour = if is_mine {
            [GOLD[0], GOLD[1], GOLD[2], (0.6 + 0.4 * p) as f32]
        } else {
            WHITE
        };
        if is_mine {
            boxes.push(((456.0, baseline - 26.0, 496.0, 32.0), [GOLD[0], GOLD[1], GOLD[2], (0.10 + 0.18 * p) as f32]));
        }
        texts.push(item("board_rank", (i + 1).to_string(), 26.0, colour, 476.0, baseline, Align::Left));
        texts.push(item("board_name", row.name.clone(), 26.0, colour, 516.0, baseline, Align::Left));
        texts.push(item("board_score", row.score.to_string(), 26.0, colour, 936.0, baseline, Align::Right));
    }
    if let (Some(place), Some(m)) = (mine_place, mine) {
        if place > BOARD_ROWS.len() {
            let text = words.text(
                "board_mine",
                &[("rank", Value::Whole(place as i64)), ("name", Value::Text(&m.name)), ("score", Value::Whole(m.score as i64))],
            );
            texts.push(item("board_mine", text, 22.0, GOLD, 704.0, 602.0, Align::Centre));
        }
    }
    (boxes, texts)
}

/// The local storage of the browser, through the two small JavaScript files of the page.
#[cfg(target_arch = "wasm32")]
pub mod browser {
    use crate::board::{Got, Store};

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
            // SAFETY: the pointers and lengths are of live buffers of this call.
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
