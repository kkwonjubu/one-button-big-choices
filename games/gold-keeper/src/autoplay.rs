//! Test players. Each one presses on the start screen to begin, then follows its own rule.

use crate::rules::{Match, Phase};
use crate::{MATCH_TICKS, RECALL_TICKS};

/// The six autoplayers of the spec.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Autoplayer {
    /// Presses every 6 ticks (0.1 s).
    Mash,
    /// Presses in Camp 18 ticks (0.3 s) after the warning tick.
    React,
    /// Presses in Camp at arrival - 36 ticks (the 30 of Recall plus 6 spare).
    Ideal,
    /// First sortie: presses in Camp at arrival - 24 (too late); later sorties like Ideal.
    LateThenIdeal,
    /// Presses in Camp at camp timer 180, the earliest tick a warning can show.
    Early,
    /// Never presses in the match.
    Never,
}

/// Every autoplayer, in a fixed order.
pub const ALL: [Autoplayer; 6] = [
    Autoplayer::Mash,
    Autoplayer::React,
    Autoplayer::Ideal,
    Autoplayer::LateThenIdeal,
    Autoplayer::Early,
    Autoplayer::Never,
];

/// Ticks before the arrival at which Ideal presses.
pub const IDEAL_MARGIN: u32 = RECALL_TICKS + 6;
/// Ticks before the arrival at which LateThenIdeal presses in its first sortie.
pub const LATE_MARGIN: u32 = 24;
/// Ticks after the warning at which React presses.
pub const REACT_DELAY: u32 = 18;
/// Camp timer at which Early presses.
pub const EARLY_TICK: u32 = 180;
/// Mash presses every this many ticks.
pub const MASH_EVERY: u32 = 6;

impl Autoplayer {
    pub fn name(self) -> &'static str {
        match self {
            Autoplayer::Mash => "Mash",
            Autoplayer::React => "React",
            Autoplayer::Ideal => "Ideal",
            Autoplayer::LateThenIdeal => "LateThenIdeal",
            Autoplayer::Early => "Early",
            Autoplayer::Never => "Never",
        }
    }

    /// Whether this player presses in the step that is about to run.
    pub fn presses(self, m: &Match) -> bool {
        match m.phase() {
            Phase::Ready => true,
            Phase::Over => false,
            phase => {
                if self == Autoplayer::Mash {
                    return m.clock() > 0 && m.clock() % MASH_EVERY == 0;
                }
                if phase != Phase::Camp {
                    return false;
                }
                let Some(plan) = m.current_plan() else {
                    return false;
                };
                let t = m.camp_timer();
                match self {
                    Autoplayer::Mash | Autoplayer::Never => false,
                    Autoplayer::React => t == plan.warning + REACT_DELAY,
                    Autoplayer::Ideal => t == plan.arrival - IDEAL_MARGIN,
                    Autoplayer::LateThenIdeal => {
                        if m.sortie() == 1 {
                            t == plan.arrival - LATE_MARGIN
                        } else {
                            t == plan.arrival - IDEAL_MARGIN
                        }
                    }
                    Autoplayer::Early => t == EARLY_TICK,
                }
            }
        }
    }
}

/// Play one whole match with an autoplayer and return it, ended.
pub fn play(seed: u64, player: Autoplayer) -> Match {
    play_with(seed, |m| player.presses(m))
}

/// Play one whole match where `presses` decides each step, and return it, ended.
pub fn play_with(seed: u64, mut presses: impl FnMut(&Match) -> bool) -> Match {
    let mut m = Match::new(seed);
    // A start press must come; no player waits forever, and the clock is bounded.
    let mut guard = 0u32;
    while !m.is_over() {
        let p = presses(&m);
        m.step(p);
        guard += 1;
        assert!(guard <= MATCH_TICKS + 100_000, "the match did not end");
    }
    m
}
