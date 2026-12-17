//! Gold Keeper: the rules of one match.
//!
//! This crate holds only the rules: fixed ticks, the phases of a sortie, the seeded plan of
//! each sortie, gold, the end of the match, what the match reports, the result lines (as
//! meanings, not words) and the autoplayers used by the tests. There is no window, drawing,
//! sound or storage in the rules.
//!
//! The play view (G4) is built on top: `view` turns a rules state into a drawing state (a
//! pure function, tested without a window), `pacing` turns real time into ticks, `sheet`
//! reads the frame data files, and `render` draws with the engine.
//!
//! The words, screens and sound (G5) are built the same way: `words` holds the two word
//! sets, `font` the size ladder and text widths from the font file, `screens` the start,
//! match and result screens as pure frames, and `sound` the pure sound rules.
//!
//! The web page (G6) adds `board` (the stored scores and their two modes), `keypad` (the name
//! keypad), `upright` (the upright-phone pause) and `web` (the page around the game: the
//! materials it loads, the name flow and the BEST 3 board box, and the browser's storage).

pub mod autoplay;
pub mod board;
pub mod font;
pub mod keypad;
pub mod lines;
pub mod pacing;
pub mod plan;
pub mod render;
pub mod rules;
pub mod screens;
pub mod sheet;
pub mod sound;
pub mod upright;
pub mod view;
pub mod web;
pub mod words;

pub use autoplay::{play, play_with, Autoplayer};
pub use lines::{best_line, fix_line, tenths, BestLine, FixLine};
pub use plan::{gold_at, Plan, SplitMix64};
pub use rules::{
    Counts, Event, LossKind, LossTiming, Match, Outcome, Phase, Press, Recall, WorstLoss,
};

/// Ticks per second of the fixed step.
pub const TICKS_PER_SECOND: u32 = 60;
/// Length of one match in ticks of match clock (45 s).
pub const MATCH_TICKS: u32 = 2700;
/// Length of the Outbound phase (1.0 s).
pub const OUTBOUND_TICKS: u32 = 60;
/// Length of the Recall phase (0.5 s).
pub const RECALL_TICKS: u32 = 30;
/// Length of the Homeward phase (0.8 s).
pub const HOMEWARD_TICKS: u32 = 48;
/// Length of the Lost phase (2.0 s).
pub const LOST_TICKS: u32 = 120;

/// The default seed of the game, chosen by acceptance check 11 of the spec and kept fixed by
/// a test.
pub const DEFAULT_SEED: u64 = 1207;
