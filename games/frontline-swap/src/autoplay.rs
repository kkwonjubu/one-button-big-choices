//! The five autoplayers of section 9. Each gives the start press; after that it looks at the
//! match before each step, from clock 0 on, and gives at most one press.

use crate::{Match, Phase, Unit};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Autoplayer {
    /// Never presses again, so BIG stays in front until it falls.
    Idle,
    /// Presses at every clock that is a multiple of 6, clock 0 included.
    Mash,
    /// Presses at every clock that is a multiple of 15, clock 0 included.
    SlowMash,
    /// Swaps 22 steps before a hit when that helps (`planner_press`).
    Planner,
    /// Keeps SMALL in front until the first fall, then plays like Planner.
    EarlyFall,
}

/// All autoplayers, in the order of the reference file.
pub const ALL: [Autoplayer; 5] = [
    Autoplayer::Idle,
    Autoplayer::Mash,
    Autoplayer::SlowMash,
    Autoplayer::Planner,
    Autoplayer::EarlyFall,
];

/// Steps before the nearest hit at which Planner decides.
pub const PLANNER_LEAD: u32 = 22;
/// Planner also swaps when the one behind has more than this much more HP (tenths).
pub const PLANNER_MARGIN: i32 = 150;

impl Autoplayer {
    /// The name used in the reference file.
    pub fn name(self) -> &'static str {
        match self {
            Autoplayer::Idle => "Idle",
            Autoplayer::Mash => "Mash",
            Autoplayer::SlowMash => "SlowMash",
            Autoplayer::Planner => "Planner",
            Autoplayer::EarlyFall => "EarlyFall",
        }
    }

    /// Whether it presses before the next step (the start press is given by `play`).
    pub fn presses(self, m: &Match) -> bool {
        match self {
            Autoplayer::Idle => false,
            Autoplayer::Mash => m.clock() % 6 == 0,
            Autoplayer::SlowMash => m.clock() % 15 == 0,
            Autoplayer::Planner => planner_press(m),
            Autoplayer::EarlyFall => {
                if m.falls().is_empty() {
                    m.both_stand() && m.crossing() == 0 && m.front() == Unit::Big
                } else {
                    planner_press(m)
                }
            }
        }
    }
}

/// Planner: only when both stand, no crossing is on and the nearest hit in view lands in
/// exactly 22 steps. It swaps if the front unit would fall to that hit and the one behind
/// would not; or if the one behind would not fall and has more than 150 more HP than the
/// front unit.
pub fn planner_press(m: &Match) -> bool {
    if !m.both_stand() || m.crossing() != 0 {
        return false;
    }
    let Some(hit) = m.hits_in_view().first() else {
        return false;
    };
    if hit.clock != m.clock() + PLANNER_LEAD {
        return false;
    }
    let damage = hit.size.damage();
    let front = m.hp(m.front());
    let behind = m.hp(m.behind());
    let front_falls = front - damage <= 0;
    let behind_falls = behind - damage <= 0;
    (front_falls && !behind_falls) || (!behind_falls && behind > front + PLANNER_MARGIN)
}

/// Play a whole match of `seed` with an autoplayer.
pub fn play(seed: u64, player: Autoplayer) -> Match {
    play_with(Match::new(seed), player)
}

/// Play a given match (in Ready) to its end with an autoplayer.
pub fn play_with(mut m: Match, player: Autoplayer) -> Match {
    m.press();
    while m.phase() != Phase::Over {
        if player.presses(&m) {
            m.press();
        }
        m.step();
    }
    m
}
