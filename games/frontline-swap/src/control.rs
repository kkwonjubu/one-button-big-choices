//! The match control of docs/spec/G8_frontline_swap_match_input.md, sections 2 to 4: from the
//! real time of a frame and its presses to rules steps, the order of presses, the preview
//! before the first match, and the drawn places of the units. A pure part: no window.
//!
//! Time is counted in whole millionths of a step (`UNITS_PER_STEP`), so 1/60 s is exactly one
//! step and the sums of frame times do not drift.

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
}
