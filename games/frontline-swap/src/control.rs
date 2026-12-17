//! The match control of docs/spec/G8_frontline_swap_match_input.md, sections 2 to 4: from the
//! real time of a frame and its presses to rules steps, the order of presses, the preview
//! before the first match, and the drawn places of the units. Around it the page of
//! docs/spec/G10b_frontline_swap_web_board.md (`Page`): the stored scores, the name flow with
//! the keypad, and the upright pause. The web page is also part of the booth set of
//! docs/spec/G11_booth_flow.md (`booth`): the GAMES button, the idle return and the shared name.
//! A pure part: no window.
//!
//! Time is counted in whole millionths of a step (`UNITS_PER_STEP`), so 1/60 s is exactly one
//! step and the sums of frame times do not drift.

pub mod booth;
pub mod shell;

use crate::board::keypad::{on_name_line, KeyIn, Keypad};
use crate::board::scores::{Board, Got, Row, Store, NO_NAME};
use booth::{clean_name, micros, on_button, Booth, BoothOut, Leave, MENU_ADDRESS, NAME_KEY};
use crate::board::upright::UprightGate;
use crate::{HandSetUp, Hit, HitSize, Match, Phase, Unit};

/// One rules step in units of the time count.
pub const UNITS_PER_STEP: u64 = 1_000_000;
/// Steps a second.
pub const STEPS_PER_SECOND: f64 = 60.0;
/// One frame adds at most this many steps (0.1 s); time above that is dropped.
pub const FRAME_LIMIT_STEPS: u64 = 6;
/// Real time in Over before a press goes to Ready, in microseconds.
pub const REPLAY_AFTER_MICROS: u64 = 1_500_000;

/// The x of the front place and of the back place.
pub const FRONT_X: f64 = 420.0;
pub const BACK_X: f64 = 300.0;
/// Share of what is left that a drawn place moves in one step, and while a crossing is on.
pub const FOLLOW: f64 = 0.45;
pub const FOLLOW_CROSSING: f64 = 0.25;

/// The preview (section 4): its set-up clock, the clock before whose step it presses, the
/// clock at which it starts again, and its one hit.
pub const PREVIEW_START: u32 = 30;
pub const PREVIEW_PRESS: u32 = 71;
pub const PREVIEW_END: u32 = 141;
pub const PREVIEW_HIT: Hit = Hit {
    clock: 96,
    size: HitSize::Big,
};

/// The time of a frame in units of the time count (negative and non-finite times are 0).
pub fn units_of(seconds: f64) -> u64 {
    if seconds.is_finite() && seconds > 0.0 {
        (seconds * STEPS_PER_SECOND * UNITS_PER_STEP as f64).round() as u64
    } else {
        0
    }
}

fn micros_of(seconds: f64) -> u64 {
    if seconds.is_finite() && seconds > 0.0 {
        (seconds * 1_000_000.0).round() as u64
    } else {
        0
    }
}

/// One press of the one button. Space and the pointer (mouse or touch) are told apart only
/// so that one frame can hold one of each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Space,
    Pointer,
}

/// What the window saw in a frame, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawInput {
    /// The Space key went down; `repeat` when the system repeats a held key.
    SpaceDown { repeat: bool },
    SpaceUp,
    /// The left mouse button went down (the engine also sends this for a touch).
    MouseDown,
    MouseUp,
    TouchDown(u64),
    TouchMove(u64),
    TouchUp(u64),
}

/// The one button (section 3): from what the window saw in a frame to the presses of that
/// frame. Space gives at most one press a frame and none while it is held; mouse and touch
/// together give at most one; letting go does nothing.
#[derive(Clone, Debug, Default)]
pub struct Buttons {
    space_held: bool,
}

impl Buttons {
    pub fn new() -> Buttons {
        Buttons::default()
    }

    /// The presses of one frame: Space first, then the pointer.
    pub fn frame(&mut self, raw: &[RawInput]) -> Vec<Press> {
        let mut space = false;
        let mut pointer = false;
        for r in raw {
            match *r {
                RawInput::SpaceDown { repeat } => {
                    if !repeat && !self.space_held {
                        space = true;
                    }
                    self.space_held = true;
                }
                RawInput::SpaceUp => self.space_held = false,
                RawInput::MouseDown | RawInput::TouchDown(_) => pointer = true,
                RawInput::MouseUp | RawInput::TouchMove(_) | RawInput::TouchUp(_) => {}
            }
        }
        let mut out = Vec::new();
        if space {
            out.push(Press::Space);
        }
        if pointer {
            out.push(Press::Pointer);
        }
        out
    }
}

/// The drawn places of the two units (section 5.1): they belong to the view and move once per
/// rules step toward their places.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Places {
    big: f64,
    small: f64,
}

impl Places {
    /// Both units exactly at their places, with `front` in front.
    pub fn at_rest(front: Unit) -> Places {
        let (big, small) = match front {
            Unit::Big => (FRONT_X, BACK_X),
            Unit::Small => (BACK_X, FRONT_X),
        };
        Places { big, small }
    }

    /// Places as given (G9 check 2: units drawn where the view keeps them, mid crossing too).
    pub fn given(big: f64, small: f64) -> Places {
        Places { big, small }
    }

    pub fn x(&self, unit: Unit) -> f64 {
        match unit {
            Unit::Big => self.big,
            Unit::Small => self.small,
        }
    }

    /// One step: each unit moves toward its place by 45% of what is left, or 25% when the
    /// step was in a crossing.
    pub fn follow(&mut self, front: Unit, crossing: bool) {
        let share = if crossing { FOLLOW_CROSSING } else { FOLLOW };
        for unit in Unit::BOTH {
            let target = if unit == front { FRONT_X } else { BACK_X };
            let x = match unit {
                Unit::Big => &mut self.big,
                Unit::Small => &mut self.small,
            };
            *x += (target - *x) * share;
        }
    }
}

/// One rules step of a match with its drawn places.
fn step_with_places(m: &mut Match, places: &mut Places) {
    let crossing = m.crossing() > 0;
    m.step();
    places.follow(m.front(), crossing);
}

/// The set-up of the preview (section 4).
pub fn preview_set_up() -> HandSetUp {
    HandSetUp {
        seed: 0,
        clock: PREVIEW_START,
        front: Unit::Small,
        hp: [Unit::Big.full_hp(), Unit::Small.full_hp()],
        hits: vec![PREVIEW_HIT],
    }
}

/// The preview: its own rules instance, pressed once by itself before the step at clock 71,
/// started again from the set-up when its clock reaches 141.
#[derive(Clone, Debug)]
pub struct Preview {
    m: Match,
    places: Places,
    carry: u64,
    /// Steps since the preview began, over all loops.
    steps: u64,
    loops: u32,
}

impl Preview {
    pub fn new() -> Preview {
        Preview {
            m: Match::by_hand(preview_set_up()),
            places: Places::at_rest(Unit::Small),
            carry: 0,
            steps: 0,
            loops: 0,
        }
    }

    pub fn rules(&self) -> &Match {
        &self.m
    }

    pub fn places(&self) -> Places {
        self.places
    }

    /// Steps since the preview began, over all loops.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Loops begun again so far.
    pub fn loops(&self) -> u32 {
        self.loops
    }

    /// One preview step: its own press before the step at clock 71; back to the set-up when
    /// the clock reaches 141.
    pub fn step(&mut self) {
        if self.m.clock() == PREVIEW_PRESS {
            self.m.press();
        }
        step_with_places(&mut self.m, &mut self.places);
        self.steps += 1;
        if self.m.clock() == PREVIEW_END {
            self.m = Match::by_hand(preview_set_up());
            self.places = Places::at_rest(Unit::Small);
            self.loops += 1;
        }
    }

    /// The pacing of section 2 for the preview. Returns the steps made.
    pub fn frame(&mut self, units: u64) -> u32 {
        self.carry += units.min(FRAME_LIMIT_STEPS * UNITS_PER_STEP);
        let mut n = 0;
        while self.carry >= UNITS_PER_STEP {
            self.carry -= UNITS_PER_STEP;
            self.step();
            n += 1;
        }
        n
    }
}

impl Default for Preview {
    fn default() -> Preview {
        Preview::new()
    }
}

/// What a frame did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameReport {
    /// Rules steps of the real match.
    pub steps: u32,
    /// Presses that went to the rules (start, swap or wasted).
    pub to_rules: u32,
    /// Presses in Over that went to Ready.
    pub replays: u32,
    /// Presses in Over that did nothing.
    pub ignored: u32,
}

/// The match control: the real match of one seed, the pacing, the presses and the preview.
#[derive(Clone, Debug)]
pub struct Control {
    seed: u64,
    real: Match,
    places: Places,
    carry: u64,
    /// Real time since the frame in which the match ended, in microseconds.
    over_micros: u64,
    preview: Option<Preview>,
    started: bool,
    /// Matches begun again after Over (G9: the view starts its marks again with each match).
    replays: u64,
}

impl Control {
    /// The game as it opens: a match of `seed` in Ready, with the preview.
    pub fn new(seed: u64) -> Control {
        Control::with_match(Match::new(seed), true)
    }

    /// A control around a given match in Ready or Walking (for tests of the edges); a press
    /// in Over goes to a new match of its seed.
    pub fn with_match(m: Match, preview: bool) -> Control {
        let places = Places::at_rest(m.front());
        Control {
            seed: m.seed(),
            real: m,
            places,
            carry: 0,
            over_micros: 0,
            preview: preview.then(Preview::new),
            started: !preview,
            replays: 0,
        }
    }

    /// How many times a press in Over has begun a new match.
    pub fn replays(&self) -> u64 {
        self.replays
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The real match.
    pub fn real(&self) -> &Match {
        &self.real
    }

    /// The drawn places of the real match.
    pub fn places(&self) -> Places {
        self.places
    }

    /// The preview while it runs (before the first start press).
    pub fn preview(&self) -> Option<&Preview> {
        self.preview.as_ref()
    }

    /// Time gathered and not yet a step, in units of the time count.
    pub fn carry(&self) -> u64 {
        self.carry
    }

    /// Real seconds since the frame in which the match ended (0 outside Over).
    pub fn over_seconds(&self) -> f64 {
        self.over_micros as f64 / 1_000_000.0
    }

    /// One frame: `seconds` of real time and the presses of the frame. The presses are handled
    /// first, one by one, each by the phase it finds; then the steps.
    pub fn frame(&mut self, seconds: f64, presses: &[Press]) -> FrameReport {
        let mut report = FrameReport::default();
        if self.real.phase() == Phase::Over {
            self.over_micros += micros_of(seconds);
        }
        for _ in presses {
            match self.real.phase() {
                Phase::Ready => {
                    // The start press (G7 section 3, also the first swap); it ends the preview.
                    self.real.press();
                    self.preview = None;
                    self.started = true;
                    report.to_rules += 1;
                }
                Phase::Walking => {
                    self.real.press();
                    report.to_rules += 1;
                }
                Phase::Over => {
                    if self.over_micros >= REPLAY_AFTER_MICROS {
                        // A new match of the same seed in Ready; it starts nothing and is not
                        // counted.
                        self.real = Match::new(self.seed);
                        self.places = Places::at_rest(self.real.front());
                        self.carry = 0;
                        self.over_micros = 0;
                        self.replays += 1;
                        report.replays += 1;
                    } else {
                        report.ignored += 1;
                    }
                }
            }
        }
        let units = units_of(seconds);
        if let Some(p) = self.preview.as_mut() {
            p.frame(units);
        }
        if self.real.phase() != Phase::Walking {
            self.carry = 0;
            return report;
        }
        self.carry += units.min(FRAME_LIMIT_STEPS * UNITS_PER_STEP);
        while self.carry >= UNITS_PER_STEP {
            self.carry -= UNITS_PER_STEP;
            step_with_places(&mut self.real, &mut self.places);
            report.steps += 1;
            if self.real.phase() == Phase::Over {
                // The steps left in this frame are dropped; the 1.5 s count from here.
                self.carry = 0;
                self.over_micros = 0;
                break;
            }
        }
        report
    }

    /// Whether a press in Over goes to Ready now (1.5 s after the match ended).
    pub fn replay_ready(&self) -> bool {
        self.real.phase() == Phase::Over && self.over_micros >= REPLAY_AFTER_MICROS
    }

    /// True once the first start press came (no preview after that).
    pub fn started(&self) -> bool {
        self.started
    }

    /// In Over: the 1.5 s before a press goes to Ready start again from now (G10b section 3,
    /// after OK on the name keypad).
    pub fn restart_over_wait(&mut self) {
        if self.real.phase() == Phase::Over {
            self.over_micros = 0;
        }
    }
}

/// The input of one frame of the page (G10b): the presses of the one button, where taps landed
/// on the virtual screen, the physical keys for the keypad in their order, and Enter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PageInput {
    pub presses: Vec<Press>,
    pub taps: Vec<(f64, f64)>,
    pub keys: Vec<KeyIn>,
    pub enter: bool,
    /// Esc went down (G11: the GAMES button).
    pub escape: bool,
    /// Input for the idle count of G11: a key went down, or a mouse button or a finger is down
    /// (going down or held). Moving the mouse is not input.
    pub active: bool,
}

impl PageInput {
    /// Whether this frame has input for the idle count.
    pub fn any(&self) -> bool {
        self.active || self.enter || self.escape || !self.presses.is_empty() || !self.taps.is_empty() || !self.keys.is_empty()
    }
}

/// Where the keypad was opened from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeypadFrom {
    Result,
    StartBand,
}

/// The page around the match (docs/spec/G10b_frontline_swap_web_board.md, sections 2, 3 and
/// 6): the match control, the stored scores, the name and its keypad, and the upright pause.
/// Pure apart from its store: frames of input go in, and the screen reads the state.
#[derive(Clone, Debug)]
pub struct Page<S: Store> {
    control: Control,
    store: S,
    board: Board,
    name: Option<String>,
    keypad: Option<(Keypad, KeypadFrom)>,
    /// This match's row as it is stored now.
    mine: Option<Row>,
    gate: UprightGate,
    booth: Booth,
}

impl<S: Store> Page<S> {
    /// A page visit: the game of `seed` with its preview; the board is got from the store once.
    /// No booth (the native window).
    pub fn new(seed: u64, store: S) -> Page<S> {
        Page::with_control(Control::new(seed), store)
    }

    /// The same around a given match control (for the tests and the pictures).
    pub fn with_control(control: Control, mut store: S) -> Page<S> {
        let board = Board::open(&mut store);
        Page { control, store, board, name: None, keypad: None, mine: None, gate: UprightGate::new(), booth: Booth::off() }
    }

    /// A page visit of the booth set (the web page): as `new`, and the shared name is got once
    /// at the start; if there is one, it is the name of this visit from the first match on.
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

    /// Whether a match is running (not the preview, the start band or the result screen).
    pub fn match_running(&self) -> bool {
        self.control.real().phase() == Phase::Walking
    }

    /// Whether the GAMES button shows: in the booth, no match running and the keypad closed.
    /// It stays, pressed, while the page goes away by it.
    pub fn games_button_shown(&self) -> bool {
        self.booth.is_on()
            && !self.match_running()
            && self.keypad.is_none()
            && matches!(self.booth.leaving(), None | Some(Leave::Button))
    }

    /// Whether the GAMES button is drawn pressed (the page goes away by it).
    pub fn games_button_pressed(&self) -> bool {
        self.booth.leaving() == Some(Leave::Button)
    }

    pub fn control(&self) -> &Control {
        &self.control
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

    pub fn keypad_from(&self) -> Option<KeypadFrom> {
        self.keypad.as_ref().map(|(_, f)| *f)
    }

    /// This match's row as it is stored now.
    pub fn mine(&self) -> Option<&Row> {
        self.mine.as_ref()
    }

    /// Whether the window was upright at the last frame.
    pub fn upright(&self) -> bool {
        self.gate.paused()
    }

    /// The start band: Ready after a match (no preview).
    pub fn on_start_band(&self) -> bool {
        self.control.real().phase() == Phase::Ready && self.control.preview().is_none()
    }

    /// The name line shows on the start band once a name is given, while the keypad is closed.
    pub fn name_line_shown(&self) -> bool {
        self.on_start_band() && self.name.is_some() && self.keypad.is_none()
    }

    /// One frame of `seconds` in a window of `width` x `height`, at the browser time `now_ms`.
    /// `None` while the window is upright: nothing moves and the input is dropped. Otherwise
    /// the seconds the frame used (0 on the first frame after turning back) and what the match
    /// control did.
    pub fn frame(&mut self, seconds: f64, width: f64, height: f64, input: &PageInput, now_ms: u64) -> Option<(f64, FrameReport)> {
        if self.leaving() {
            // Told to change: no input, no time, nothing stored or started.
            return Some((0.0, FrameReport::default()));
        }
        let Some(seconds) = self.gate.frame(width, height, seconds) else {
            // Upright: the idle count starts from 0 when the phone is turned back.
            self.booth.frame(0, false, false);
            return None;
        };
        if self.games_button_shown() && (input.escape || input.taps.iter().any(|p| on_button(*p))) {
            // The GAMES button: not a game press, no keypad, in no count.
            self.booth.go(MENU_ADDRESS, Leave::Button);
            return Some((0.0, FrameReport::default()));
        }
        if self.booth.frame(micros(seconds), !self.match_running(), input.any()) {
            return Some((0.0, FrameReport::default()));
        }
        if let Some((kp, from)) = &mut self.keypad {
            // The keypad has the input; no press goes to the match.
            let from = *from;
            let report = self.control.frame(seconds, &[]);
            kp.advance(micros_of(seconds));
            if let Some(name) = kp.input(&input.taps, &input.keys) {
                self.keypad = None;
                self.set_name(name, from);
            }
            return Some((seconds, report));
        }
        if self.name_line_shown() && (input.enter || input.taps.iter().any(|p| on_name_line(*p))) {
            // The name line is a button; this tap does not start the match.
            let report = self.control.frame(seconds, &[]);
            let name = self.name.clone().unwrap_or_default();
            self.keypad = Some((Keypad::open(&name), KeypadFrom::StartBand));
            return Some((seconds, report));
        }
        if self.control.real().phase() == Phase::Over && self.name.is_none() {
            // The first result screen of the visit: from 1.5 s on a press opens the keypad.
            let report = self.control.frame(seconds, &[]);
            if !input.presses.is_empty() && self.control.replay_ready() {
                self.keypad = Some((Keypad::open(""), KeypadFrom::Result));
            }
            return Some((seconds, report));
        }
        let over_before = self.control.real().phase() == Phase::Over;
        let report = self.control.frame(seconds, &input.presses);
        if !over_before && self.control.real().phase() == Phase::Over {
            self.match_end(now_ms);
        }
        Some((seconds, report))
    }

    /// The match is over: add it at once, with the current name or `---`.
    fn match_end(&mut self, now_ms: u64) {
        let real = self.control.real();
        let row = Row {
            name: self.name.clone().unwrap_or_else(|| NO_NAME.to_string()),
            mm: real.distance(),
            seed: real.seed(),
            ms: now_ms,
        };
        self.board.match_end(&mut self.store, row.clone());
        self.mine = Some(row);
    }

    /// OK on the keypad: set the name; from the result screen also rename this match's row and
    /// start the 1.5 s again.
    fn set_name(&mut self, name: String, from: KeypadFrom) {
        if from == KeypadFrom::Result {
            if let Some(row) = self.mine.clone() {
                self.mine = Some(match self.board.rename(&mut self.store, &row, &name) {
                    Some(renamed) => renamed,
                    // The row is gone: nothing is added back; it still shows the name.
                    None => Row { name: name.clone(), ..row },
                });
            }
            self.control.restart_over_wait();
        }
        self.booth.name_given(&name);
        self.name = Some(name);
    }
}
