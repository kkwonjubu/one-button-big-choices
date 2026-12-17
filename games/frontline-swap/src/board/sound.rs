//! The sound of docs/spec/G10a_frontline_swap_words_sound.md, section 7: which sounds a stretch
//! of the real match makes, chosen by a pure function of the G7 events and the states before
//! and after; and the order in which the footstep files take turns and late sounds wait. No
//! sound is loaded or played here: the window plays what `Player::due` returns.

use super::view::{hunter_scale, ClipData, RUN_PX_PER_STEP};
use crate::{Event, Hit, HitSize, Match, Phase, MATCH_STEPS, VIEW_STEPS};

/// A sound as section 7 names it; `Step` is the next of `step_0` .. `step_4` in turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Whoosh,
    Click,
    Latch,
    Step,
}

/// The files of `materials/sound/`, in the order of `File::index`.
pub const FILES: [&str; 8] = [
    "whoosh.wav",
    "click.ogg",
    "latch.ogg",
    "step_0.wav",
    "step_1.wav",
    "step_2.wav",
    "step_3.wav",
    "step_4.wav",
];

/// One sound file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum File {
    Whoosh,
    Click,
    Latch,
    Step(u8),
}

impl File {
    pub fn index(self) -> usize {
        match self {
            File::Whoosh => 0,
            File::Click => 1,
            File::Latch => 2,
            File::Step(k) => 3 + usize::from(k % 5),
        }
    }
}

/// One sound chosen: what, how loud, how many ticks of the view clock after now, and the match
/// clock of the event or state that made it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub sound: Sound,
    pub volume: f64,
    pub delay: u64,
    pub clock: u32,
}

pub const SWAP_VOLUME: f64 = 0.8;
pub const HIT_VOLUME: f64 = 0.4;
pub const BLOCK_VOLUME: f64 = 0.6;
pub const FALL_VOLUME: f64 = 0.6;
pub const STAND_VOLUME: f64 = 0.4;
/// The click of a fall comes this many ticks after its latch.
pub const FALL_CLICK_DELAY: u64 = 21;
/// A footstep each time the run position passes a multiple of this.
pub const FOOT_EVERY: f64 = 32.0;

/// The volume of a footstep `steps_before` steps before its hit lands: 0.45 + 0.55 x p,
/// p = 1 - steps before landing / 96.
pub fn footstep_volume(steps_before: u32) -> f64 {
    let p = 1.0 - f64::from(steps_before) / f64::from(VIEW_STEPS);
    0.45 + 0.55 * p
}

/// The run position of a hunter at e = 96 - steps before landing: e x 2.5 / (STEP x s).
pub fn run_position(e: u32, size: HitSize, run: &ClipData) -> f64 {
    f64::from(e) * RUN_PX_PER_STEP / (run.step * hunter_scale(size, run))
}

/// The nearest hit in view at clock `c` (G7: not landed yet, landing at c + 96 or earlier):
/// hits land at their own clock, so it is the first hit of the list at c or later.
fn nearest_at(hits: &[Hit], c: u32) -> Option<Hit> {
    hits.iter().find(|h| h.clock >= c).filter(|h| h.clock <= c + VIEW_STEPS).copied()
}

/// The clocks of the Walking states from `before` to `after` (a start press makes the state
/// at clock 0; each step makes one), and whether `before` was itself one.
fn walking_states(before: &Match, after: &Match) -> (bool, Vec<u32>) {
    let was = before.phase() == Phase::Walking;
    let first = match before.phase() {
        Phase::Ready if after.phase() != Phase::Ready => 0,
        Phase::Walking => before.clock() + 1,
        _ => return (was, Vec::new()),
    };
    let clocks = (first..=after.clock()).filter(|&c| c < MATCH_STEPS).collect();
    (was, clocks)
}

/// The sounds of the real match from state `before` to state `after` of the same match (one
/// press, one step or a frame of both): section 7, row by row. `run` is the data of
/// `hunter_run`; without it (the plain board of G8) there are no footsteps.
pub fn sounds(before: &Match, after: &Match, run: Option<&ClipData>) -> Vec<Cue> {
    let mut cues = Vec::new();
    let cue = |sound, volume, delay, clock| Cue { sound, volume, delay, clock };
    let big = HitSize::Big.damage();
    let mut clicked_crossing: Option<u32> = None;
    for &(clock, e) in after.log().get(before.log().len()..).unwrap_or(&[]) {
        match e {
            Event::Swapped => cues.push(cue(Sound::Whoosh, SWAP_VOLUME, 0, clock)),
            Event::Landed { damage, crossing, .. } if damage != big => {
                // One hit in a crossing strikes both units and makes one click.
                if !(crossing && clicked_crossing == Some(clock)) {
                    cues.push(cue(Sound::Click, HIT_VOLUME, 0, clock));
                }
                if crossing {
                    clicked_crossing = Some(clock);
                }
            }
            Event::Blocked { .. } => cues.push(cue(Sound::Latch, BLOCK_VOLUME, 0, clock)),
            Event::Fell { .. } => {
                cues.push(cue(Sound::Latch, FALL_VOLUME, 0, clock));
                cues.push(cue(Sound::Click, FALL_VOLUME, FALL_CLICK_DELAY, clock));
            }
            Event::StoodUp { .. } => cues.push(cue(Sound::Click, STAND_VOLUME, 0, clock)),
            // A big hit lands with the sound of its block or fall; in a crossing without a fall
            // it has none. A wasted press and the end have none.
            Event::Landed { .. } | Event::WastedPress | Event::MatchOver => {}
        }
    }
    if let Some(run) = run {
        let (was, clocks) = walking_states(before, after);
        let mut last = if was { nearest_at(before.hits(), before.clock()) } else { None };
        for c in clocks {
            let now = nearest_at(after.hits(), c);
            if let Some(h) = now {
                let before_landing = h.clock - c;
                if (1..=VIEW_STEPS).contains(&before_landing) {
                    let e = VIEW_STEPS - before_landing;
                    let new = last != Some(h);
                    let passes = e > 0
                        && (run_position(e, h.size, run) / FOOT_EVERY).floor()
                            > (run_position(e - 1, h.size, run) / FOOT_EVERY).floor();
                    if new || passes {
                        cues.push(cue(Sound::Step, footstep_volume(before_landing), 0, c));
                    }
                }
            }
            last = now;
        }
    }
    cues
}

/// What the window plays: the footstep files in turn, and the late sounds when their tick
/// comes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Player {
    next_step: u8,
    waiting: Vec<(u64, File, f64)>,
}

impl Player {
    pub fn new() -> Player {
        Player::default()
    }

    /// The cues chosen at view tick `tick` go in; out come the files to play now, with their
    /// volume.
    pub fn due(&mut self, tick: u64, cues: &[Cue]) -> Vec<(File, f64)> {
        for c in cues {
            let file = match c.sound {
                Sound::Whoosh => File::Whoosh,
                Sound::Click => File::Click,
                Sound::Latch => File::Latch,
                Sound::Step => {
                    let k = self.next_step;
                    self.next_step = (k + 1) % 5;
                    File::Step(k)
                }
            };
            self.waiting.push((tick + c.delay, file, c.volume));
        }
        let (now, later): (Vec<_>, Vec<_>) = self.waiting.drain(..).partition(|(at, _, _)| *at <= tick);
        self.waiting = later;
        now.into_iter().map(|(_, f, v)| (f, v)).collect()
    }
}
