//! The sound rules of G5 section 7: a pure function of the real match before and after one
//! tick says what to play. The player only plays what it returns; the preview never asks.

use crate::rules::{Match, Phase};
use crate::sheet::ClipId;
use crate::view::{view_state, Stage};

/// The sound files of `materials/sound/` (G1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SoundId {
    Whoosh,
    Wind,
    Latch,
    Click,
    Step(u8),
}

impl SoundId {
    /// All sounds, in the order the player loads them.
    pub const ALL: [SoundId; 9] = [
        SoundId::Whoosh,
        SoundId::Wind,
        SoundId::Latch,
        SoundId::Click,
        SoundId::Step(0),
        SoundId::Step(1),
        SoundId::Step(2),
        SoundId::Step(3),
        SoundId::Step(4),
    ];

    pub fn index(self) -> usize {
        match self {
            SoundId::Whoosh => 0,
            SoundId::Wind => 1,
            SoundId::Latch => 2,
            SoundId::Click => 3,
            SoundId::Step(n) => 4 + usize::from(n),
        }
    }
}

/// One sound to play now, at a volume 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub sound: SoundId,
    pub volume: f64,
}

/// Ticks from the latch of a Lost to its click.
pub const LOST_CLICK_TICKS: u32 = 21;
/// A footstep falls on run frames that are a multiple of this.
pub const STEP_EVERY: i64 = 32;

/// The hunter's run frame on this tick, if it is drawn with its run clip (G4 section 4).
fn run_frame(m: &Match, stage: &Stage) -> Option<usize> {
    let v = view_state(m, stage);
    v.hunter
        .filter(|h| h.clip == ClipId::HunterRun)
        .map(|h| h.frame)
}

/// The sounds of one tick of the real match, from its state before and after the tick.
pub fn sounds(before: &Match, after: &Match, stage: &Stage) -> Vec<Cue> {
    let mut out = Vec::new();
    let (b, a) = (before.phase(), after.phase());
    let entered = |p: Phase| b != p && a == p;
    if entered(Phase::Recall) {
        out.push(Cue {
            sound: SoundId::Whoosh,
            volume: 0.8,
        });
    }
    if entered(Phase::Homeward) {
        out.push(Cue {
            sound: SoundId::Wind,
            volume: 0.7,
        });
    }
    if entered(Phase::Lost) {
        out.push(Cue {
            sound: SoundId::Latch,
            volume: 0.6,
        });
    }
    if b == Phase::Lost
        && a == Phase::Lost
        && before.phase_timer() < LOST_CLICK_TICKS
        && after.phase_timer() >= LOST_CLICK_TICKS
    {
        out.push(Cue {
            sound: SoundId::Click,
            volume: 0.6,
        });
    }
    if b == Phase::Homeward && a == Phase::Outbound {
        out.push(Cue {
            sound: SoundId::Click,
            volume: 0.4,
        });
    }
    // A footstep: the hunter is drawn with its run clip on a frame that is a multiple of 32,
    // and it was not on that same frame before (a held picture does not step again). The
    // files take turns by the footstep's number since the warning.
    if let Some(f) = run_frame(after, stage) {
        let new_frame = run_frame(before, stage) != Some(f);
        if f as i64 % STEP_EVERY == 0 && new_frame {
            let v = view_state(after, stage);
            let t = v.hunter_t.unwrap_or(0);
            let big_t = after.current_plan().map_or(1, |p| i64::from(p.approach));
            let n = (t - big_t + 2).div_euclid(STEP_EVERY).rem_euclid(5) as u8;
            let progress = after.hunter_progress().unwrap_or(0.0);
            out.push(Cue {
                sound: SoundId::Step(n),
                volume: 0.45 + 0.55 * progress,
            });
        }
    }
    out
}
