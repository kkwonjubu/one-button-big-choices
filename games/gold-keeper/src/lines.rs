//! The two result lines, as meanings. The words come in a later step.

use crate::rules::{Event, LossKind, LossTiming, Match};

/// The "one thing to fix" line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixLine {
    /// The worst loss was gold that expired at the end of the match.
    ExpiredAtEnd { gold: u32 },
    /// The worst loss was reached after a recall pressed this many ticks after the warning
    /// (negative: before it), `to_arrival` ticks before the hunter's arrival (1 to 30). The
    /// screen shows `to_arrival` in seconds with one decimal (G29 2.1); the reference file
    /// still writes the ticks after the warning.
    ReachedAfterLateRecall { gold: u32, ticks_after_warning: i64, to_arrival: u32 },
    /// The worst loss was reached with no recall; the hunter came this many ticks after the
    /// warning.
    ReachedNoRecall { gold: u32, ticks_after_warning: u32 },
    /// Many wasted presses: their count, and that one press recalls.
    WastedPresses { count: u32 },
    /// The score is 0: gold piles up while you stay in the camp.
    StayToPile,
    /// No loss; the best single kept sortie (the earlier one if two kept the same gold).
    BestSortie { sortie: u32, gold: u32 },
}

impl FixLine {
    /// The kind and two numbers of the line, as the autoplay reference file writes them
    /// (`<kind>:<a>:<b>`, G3 section 1). Tenths of a second drop the fraction.
    pub fn code(&self) -> (&'static str, i64, i64) {
        match *self {
            FixLine::ExpiredAtEnd { gold } => ("expired", i64::from(gold), 0),
            FixLine::ReachedAfterLateRecall {
                gold,
                ticks_after_warning,
                ..
            } => ("late", i64::from(gold), ticks_after_warning.div_euclid(6)),
            FixLine::ReachedNoRecall {
                gold,
                ticks_after_warning,
            } => ("norecall", i64::from(gold), i64::from(ticks_after_warning / 6)),
            FixLine::WastedPresses { count } => ("wasted", i64::from(count), 0),
            FixLine::StayToPile => ("empty", 0, 0),
            FixLine::BestSortie { sortie, gold } => ("best", i64::from(sortie), i64::from(gold)),
        }
    }
}

/// Choose the "one thing to fix" line for an ended match (section 8 of the spec).
pub fn fix_line(m: &Match) -> FixLine {
    if let Some(w) = m.worst_loss() {
        return match (w.kind, w.timing) {
            (LossKind::Expired, _) => FixLine::ExpiredAtEnd { gold: w.gold },
            (LossKind::Reached, LossTiming::Press { after_warning }) => {
                // The recall of the same sortie as the worst loss (G29 2.1).
                let to_arrival = m
                    .recalls()
                    .iter()
                    .rev()
                    .find(|r| r.sortie == w.sortie)
                    .map_or(0, |r| r.to_arrival);
                FixLine::ReachedAfterLateRecall {
                    gold: w.gold,
                    ticks_after_warning: after_warning,
                    to_arrival,
                }
            }
            (LossKind::Reached, LossTiming::Hunter { after_warning }) => FixLine::ReachedNoRecall {
                gold: w.gold,
                ticks_after_warning: after_warning,
            },
            (LossKind::Reached, LossTiming::None) => FixLine::ReachedNoRecall {
                gold: w.gold,
                ticks_after_warning: 0,
            },
        };
    }
    let wasted = m.counts().wasted;
    let all = m.match_presses() as u32;
    if wasted >= 10 && wasted * 2 >= all {
        return FixLine::WastedPresses { count: wasted };
    }
    if m.score() == 0 {
        return FixLine::StayToPile;
    }
    let mut best: Option<(u32, u32)> = None;
    for (_, e) in m.events() {
        if let Event::Kept { sortie, gold } = *e {
            if best.map_or(true, |(_, g)| gold > g) {
                best = Some((sortie, gold));
            }
        }
    }
    match best {
        Some((sortie, gold)) => FixLine::BestSortie { sortie, gold },
        None => FixLine::StayToPile,
    }
}

/// Tenths of a second for a tick count, rounded to the nearest tenth.
pub fn tenths(ticks: i64) -> i64 {
    // 6 ticks are one tenth of a second.
    if ticks >= 0 {
        (ticks + 3) / 6
    } else {
        -((-ticks + 3) / 6)
    }
}

/// The "to the best" line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BestLine {
    /// No earlier score for this seed.
    First,
    /// A new best, higher by this much.
    NewBest { by: u32 },
    /// The same as the best.
    SameAsBest,
    /// Below the best by this much.
    Below { by: u32 },
}

/// Compare the score with the best earlier score for the same seed.
pub fn best_line(score: u32, best_before: Option<u32>) -> BestLine {
    match best_before {
        None => BestLine::First,
        Some(b) if score > b => BestLine::NewBest { by: score - b },
        Some(b) if score == b => BestLine::SameAsBest,
        Some(b) => BestLine::Below { by: b - score },
    }
}
