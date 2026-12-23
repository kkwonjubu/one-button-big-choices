//! The screens of docs/spec/G10a_frontline_swap_words_sound.md, sections 4 to 6: the words of
//! the preview, the start band, the words of a match with its pop-up words and the sign of a
//! blocked big hit, and the result screen, laid over the picture board of G9. A pure part: the
//! window draws what `screen` returns.

use glyph_sheet::Layout;

use super::keypad::{keypad_layer, name_line, KeyIn, Physical, NAME_LINE_EDGE, ROWS as KEYPAD_ROWS};
use super::scores::{best3, format, MapStore, Part as PagePart, Row, Store, KEY};
use super::view::{picture_board, Art, Draw, Look, Opaque, Picture, Pictures, What, RING_TICKS, TAG_SIZE, TAG_TEXT};
use super::words::{metres, up, width_at, word_step, Label, Lang, Value, Words, FIX_SIZE};
use super::{
    at, bar_box, mark_kind, unit_colour, MarkKind, Part, Rgba, Shape, View, LIGHT_GREY, RED, SCREEN_H, SCREEN_W, WHITE,
};
use crate::control::booth::{games_button, BUTTON};
use crate::control::{Control, KeypadFrom, Page, PageInput, Places, Press, FRONT_X};
use crate::{fix_line, Event, Fall, FixLine, HitSize, Match, Phase, Unit};

pub const YELLOW: Rgba = [255, 217, 51, 255];
pub const SIGN_YELLOW: Rgba = [255, 217, 0, 255];
pub const PALE_BLUE: Rgba = [200, 230, 255, 255];
pub const WASTED_ORANGE: Rgba = [240, 170, 90, 255];
pub const POP_ORANGE: Rgba = [255, 153, 51, 255];
pub const GREY: Rgba = [150, 150, 158, 255];
pub const BLACK: Rgba = [0, 0, 0, 255];
pub const RESULT_LAYER: Rgba = [15, 18, 23, 255];

/// Ticks (1/60 s of the view clock) of the pop-up words and the sign.
pub const BOTH_TICKS: u64 = 72;
pub const FELL_TICKS: u64 = 90;
pub const BACK_TICKS: u64 = 60;
pub const POP_FADE: u64 = 60;
pub const WASTED_TICKS: u64 = 42;
pub const SIGN_TICKS: u64 = 60;
pub const SHORT_FADE: u64 = 18;
/// The pop-up words: 34 px, the oldest at base line 120, each next one 36 px lower.
pub const POP_SIZE: f64 = 34.0;
pub const POP_FIRST: f64 = 120.0;
pub const POP_GAP: f64 = 36.0;

/// The start band (G19 2.2, in place of G10a 4.2): its top and height, and the base lines of
/// `start_1`, `start_2` and `start_line`. The sizes stay (34 px, Korean 38; 28; 26). G22 2.1:
/// `start_line` stands 3 px lower than in G19 2.2 (185), so that the lines of the band keep at
/// least 4 px from each other in both languages. `start_2` cannot go higher: in the booth set the
/// GAMES button of G11 ends at y 130 over the left end of the long English line.
pub const START_BAND: (f64, f64) = (70.0, 170.0);
pub const START_BASELINES: [f64; 3] = [120.0, 154.0, 188.0];
/// The least gap between two lines of the start band (G22 2.1).
pub const BAND_LINE_GAP: f64 = 4.0;
/// The top of the sign box in a match (G19 2.3, in place of "top at y 118" of G10a section 5).
pub const SIGN_TOP: f64 = 100.0;
/// The size of the words of the sign in a match (G10a section 5).
pub const SIGN_SIZE: f64 = 84.0;
/// G26 2.5: the sign of the preview is a little smaller, its words at 63 px (three quarters of
/// 84), its box, edge and inner spaces smaller by the same factor; centred on x 480 with its top
/// at y 34. In place of the place of G10a section 5, 16 px right of the tag, which is gone.
pub const PREVIEW_SIGN_SIZE: f64 = 63.0;
pub const PREVIEW_SIGN_TOP: f64 = 34.0;
/// `pop_wasted` (G19 2.4, in place of the row of G10a section 5): 34 px, its right edge at
/// x 936 (the right edge of the swap button), base line 48, at the top right where nothing else
/// is drawn in a match.
pub const WASTED_SIZE: f64 = 34.0;
pub const WASTED_RIGHT: f64 = 936.0;
pub const WASTED_BASELINE: f64 = 48.0;

/// The key of a unit's name.
pub fn unit_key(unit: Unit) -> &'static str {
    match unit {
        Unit::Big => "unit_big",
        Unit::Small => "unit_small",
    }
}

/// One pop-up word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pop {
    pub key: &'static str,
    pub unit: Option<Unit>,
    pub start: u64,
    pub lasts: u64,
}

/// The words made from the events of the real match on the view clock: the pop-up words and
/// the last wasted press. A new match made ready clears them; the end of a match does not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Talk {
    tick: u64,
    source: Option<(Option<u32>, u64)>,
    seen: usize,
    pops: Vec<Pop>,
    wasted: Option<u64>,
    both_at: Option<u32>,
}

impl Talk {
    pub fn new() -> Talk {
        Talk::default()
    }

    /// After `look.frame` of the same frame: the events of the frame at the look's tick.
    pub fn frame(&mut self, look: &Look, c: &Control) {
        let key = (c.preview().map(|p| p.loops()), c.replays());
        self.watch(look.tick(), View::of(c).m, key, c.preview().is_none());
    }

    /// The same without the control: `key` names the match on the screen; `real` is false for
    /// the preview, which has no pop-up words.
    pub fn watch(&mut self, tick: u64, m: &Match, key: (Option<u32>, u64), real: bool) {
        self.tick = tick;
        if self.source != Some(key) {
            self.source = Some(key);
            self.seen = 0;
            self.pops.clear();
            self.wasted = None;
            self.both_at = None;
        }
        let log = m.log();
        for &(clock, e) in log.get(self.seen..).unwrap_or(&[]) {
            if !real {
                continue;
            }
            let pop = |key, unit, lasts| Pop { key, unit, start: tick, lasts };
            match e {
                Event::Landed { crossing: true, .. } => {
                    // One hit in a crossing strikes two units and makes one pop-up word.
                    if self.both_at != Some(clock) {
                        self.pops.push(pop("pop_both", None, BOTH_TICKS));
                    }
                    self.both_at = Some(clock);
                }
                Event::Fell { unit } => self.pops.push(pop("pop_fell", Some(unit), FELL_TICKS)),
                Event::StoodUp { unit } => self.pops.push(pop("pop_back", Some(unit), BACK_TICKS)),
                Event::WastedPress => self.wasted = Some(tick),
                _ => {}
            }
        }
        self.seen = log.len();
        self.pops.retain(|p| tick < p.start + p.lasts);
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// The pop-up words shown now, oldest first, each with its opacity (fading over its last
    /// second).
    pub fn shown(&self) -> Vec<(Pop, f64)> {
        self.pops
            .iter()
            .filter(|p| self.tick < p.start + p.lasts)
            .map(|p| (*p, fade(p.start + p.lasts - self.tick, POP_FADE)))
            .collect()
    }

    /// Words as given, for the checks of G19: at view clock `tick` (at least 6), the pop-up
    /// words of `pops` (key and unit, oldest first), each begun 6 ticks before, and a wasted
    /// press 6 ticks before when `wasted`.
    pub fn given(tick: u64, pops: &[(&'static str, Option<Unit>)], wasted: bool) -> Talk {
        let lasts = |key: &str| match key {
            "pop_both" => BOTH_TICKS,
            "pop_fell" => FELL_TICKS,
            _ => BACK_TICKS,
        };
        let start = tick.saturating_sub(6);
        Talk {
            tick,
            source: None,
            seen: 0,
            pops: pops.iter().map(|&(key, unit)| Pop { key, unit, start, lasts: lasts(key) }).collect(),
            wasted: wasted.then_some(start),
            both_at: None,
        }
    }

    /// Ticks since the last wasted press.
    pub fn wasted_ago(&self) -> Option<u64> {
        self.tick.checked_sub(self.wasted?)
    }

    /// The opacity of `pop_wasted`, while it shows.
    pub fn wasted_shown(&self) -> Option<f64> {
        let ago = self.tick.checked_sub(self.wasted?)?;
        (ago < WASTED_TICKS).then(|| fade(WASTED_TICKS - ago, SHORT_FADE))
    }
}

/// Opacity with `left` ticks to go, fading over the last `over` ticks.
pub fn fade(left: u64, over: u64) -> f64 {
    (left as f64 / over as f64).min(1.0)
}

/// The sign: the unit that took the last blocked big hit in the last second, and its opacity.
pub fn sign_of(look: &Look) -> Option<(Unit, f64)> {
    Unit::BOTH
        .iter()
        .filter_map(|&u| look.blocked_ago(u).filter(|&a| a < SIGN_TICKS).map(|a| (u, a)))
        .min_by_key(|&(_, a)| a)
        .map(|(u, a)| (u, fade(SIGN_TICKS - a, SHORT_FADE)))
}

/// Seconds of a match clock with one decimal (clock / 60, to the nearest tenth), in tenths.
pub fn secs_tenths(clock: u32) -> i64 {
    i64::from((clock + 3) / 6)
}

/// The fall line and the next line of the result screen (G7 section 8 cases).
pub fn fix_texts(fix: &FixLine, w: &Words) -> (String, String) {
    match fix {
        FixLine::NoFall => (w.text("fall_none", &[]), w.text("next_none", &[])),
        FixLine::Crossing(f) | FixLine::Other(f) | FixLine::Nobody(f) => {
            let unit = w.unit(f.unit);
            let other = w.unit(f.unit.other());
            let values = [
                ("secs", Value::Tenths(secs_tenths(f.clock))),
                ("dmg", Value::Whole(up(f.damage))),
                ("hp", Value::Whole(up(f.hp_before))),
                ("other_hp", Value::Whole(up(f.other_hp.unwrap_or(0)))),
                ("unit", Value::Text(unit)),
                ("other", Value::Text(other)),
            ];
            let (fall, next) = match fix {
                FixLine::Crossing(_) => ("fall_crossing", "next_crossing"),
                FixLine::Other(_) => ("fall_other", "next_other"),
                _ => ("fall_nobody", "next_nobody"),
            };
            (w.text(fall, &values), w.text(next, &values))
        }
    }
}

/// The base lines of `res_title` and `res_distance` on the result screen (G10a section 6).
pub const TITLE_BASELINE: f64 = 52.0;
pub const DISTANCE_BASELINE: f64 = 165.0;
/// The size of `res_again` and `res_enter_name` (G10a section 6, G10b section 3).
pub const AGAIN_SIZE: f64 = 28.0;

/// G35 2.2: the least space between the letters of any two lines of the result screen, the
/// least space under `board_mine` to the first line that says what went wrong, and the least
/// spaces over and under its last line (`res_again` or `res_enter_name`).
pub const RESULT_LINE_GAP: f64 = 4.0;
pub const MINE_LINE_BELOW: f64 = 16.0;
pub const LAST_LINE_ABOVE: f64 = 24.0;
pub const LAST_LINE_BELOW: f64 = 16.0;

/// G35 2.2: the places of the lines that say what went wrong and what to do (their base lines,
/// top to bottom) and of the last line, for one language and one number of lines.
#[derive(Clone, Debug, PartialEq)]
pub struct ResultPlaces {
    pub fix: Vec<f64>,
    pub again: f64,
}

/// G35 2.2, in place of the base lines of G10a section 6 for the fall line, the next line,
/// the grey line and `res_again`: three lines after a fall, two with `fall_none`, from base line to
/// base line 39 px in English and 38 px in Korean in both cases (the least that keeps 4 px
/// between the letters of two lines); the two stand where the middle of the three is. The first
/// of the three stands so low that `MINE_LINE_BELOW` stay free under `board_mine` (base line 310)
/// when the board shows it, with any name that can be typed on the keypad: its letters reach
/// about 26.7 px over the base line in English and 27.2 px in Korean, and the letter of the
/// keypad that reaches lowest in `board_mine` (Q, by `lowest_keypad_letter`) ends 4.6 px under
/// its base line in English and 4.2 px in Korean, so the least whole base lines are 358 in both.
/// The last line has one place in each language, for `res_again` and `res_enter_name` alike, with
/// more than `LAST_LINE_ABOVE` over it and `LAST_LINE_BELOW` under it.
pub fn result_places(lang: Lang, lines: usize) -> ResultPlaces {
    let (three, two, again) = match lang {
        Lang::English => ([358.0, 397.0, 436.0], [377.0, 416.0], 493.0),
        Lang::Korean => ([358.0, 396.0, 434.0], [375.0, 413.0], 493.0),
    };
    ResultPlaces { fix: if lines == 2 { two.to_vec() } else { three.to_vec() }, again }
}

/// G35 2.2: the text of a fall on its two lines. The first ends with the first colon of the
/// text; the second starts with the first letter after it, so the space after the colon is on
/// neither line. Made from the text with its values filled in.
pub fn fall_lines(text: &str) -> (String, String) {
    let (head, rest) = text.split_once(':').unwrap_or_else(|| panic!("a text of a fall has a colon: {text:?}"));
    (format!("{head}:"), rest.trim_start().to_string())
}

/// G35 2.2: the lines that say what went wrong and what to do, top to bottom, each with the key
/// it is drawn under and its colour: after a fall its text on two lines (yellow) and the next
/// line (white); with `fall_none` that text and `next_none`, one line each.
pub fn fix_lines(fix: &FixLine, w: &Words) -> Vec<(&'static str, String, Rgba)> {
    let (fall, next) = fix_texts(fix, w);
    match fix {
        FixLine::NoFall => vec![("fall_line", fall, YELLOW), ("next_line", next, WHITE)],
        _ => {
            let (head, rest) = fall_lines(&fall);
            vec![("fall_line", head, YELLOW), ("fall_rest", rest, YELLOW), ("next_line", next, WHITE)]
        }
    }
}

/// The lines of the result screen for a fix line and a distance (mm), top to bottom, at the
/// places of `result_places`; `res_again` only when `again`.
pub fn result_labels(fix: &FixLine, mm: u64, again: bool, w: &Words, layout: &Layout) -> Vec<Label> {
    let places = result_places(w.lang, fix_lines(fix, w).len());
    result_labels_at(fix, mm, again, w, layout, &places)
}

/// The same at given places (the checks of G35 3 move them).
pub fn result_labels_at(fix: &FixLine, mm: u64, again: bool, w: &Words, layout: &Layout, places: &ResultPlaces) -> Vec<Label> {
    let c = |key, text, size, y, colour| Label::centred(layout, key, text, size, SCREEN_W / 2.0, y, colour);
    let mut lines = vec![
        c("res_title", w.text("res_title", &[]), 30.0, TITLE_BASELINE, LIGHT_GREY),
        c("res_distance", w.text("res_distance", &[("m", metres(mm))]), 135.0, DISTANCE_BASELINE, WHITE),
    ];
    for ((key, text, colour), &y) in fix_lines(fix, w).into_iter().zip(&places.fix) {
        lines.push(c(key, text, FIX_SIZE, y, colour));
    }
    if again {
        lines.push(c("res_again", w.text("res_again", &[]), AGAIN_SIZE, places.again, YELLOW));
    }
    lines
}

/// The lines of the result screen, top to bottom; `res_again` only once a press counts. No line
/// names the seed (G27 2.7), and none gives the counts of the match (G35 2.1).
pub fn result_lines(m: &Match, again: bool, w: &Words, layout: &Layout) -> Vec<Label> {
    result_labels(&fix_line(m), m.distance(), again, w, layout)
}

/// G35 2.2: the lines that are not drawn while the name keypad lies over the result screen.
pub const UNDER_KEYPAD_HIDDEN: [&str; 5] = ["fall_line", "fall_rest", "next_line", "res_again", "res_enter_name"];

/// G35 2.2 and (g): the lines of a result screen as the boxes of the letters the game draws
/// them with, top to bottom: `res_title`, `res_distance`, the title line of the BEST 3 box
/// (`board_title` with `board_seed`), each row of the box (its rank, name and distance),
/// `board_mine`, the lines of `fix_lines` and the last line. The GAMES button is not a line.
pub fn result_line_boxes(p: &Pictures, layout: &Layout) -> Vec<(String, Area)> {
    let mut out: Vec<(String, Area)> = Vec::new();
    let mut title: Option<Area> = None;
    let mut rows: Vec<(f64, Area)> = Vec::new();
    for i in &p.items {
        let (What::Word(k), Draw::Label(l)) = (i.what, &i.draw) else { continue };
        let Some(b) = l.glyph_box(layout) else { continue };
        match k {
            "res_title" | "res_distance" | "board_mine" | "fall_line" | "fall_rest" | "next_line" | "res_again" | "res_enter_name" => out.push((k.to_string(), b)),
            "board_title" | "board_seed" => title = Some(title.map_or(b, |t| union(t, b))),
            "board_rank" | "board_name" | "board_distance" => match rows.iter_mut().find(|(y, _)| *y == l.baseline) {
                Some(r) => r.1 = union(r.1, b),
                None => rows.push((l.baseline, b)),
            },
            _ => {}
        }
    }
    if let Some(t) = title {
        out.push(("board title line".to_string(), t));
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (k, (_, b)) in rows.into_iter().enumerate() {
        out.push((format!("board row {}", k + 1), b));
    }
    out.sort_by(|a, b| a.1 .1.total_cmp(&b.1 .1));
    out
}

/// G35 2.2: the gaps of a result screen. Every two lines of `result_line_boxes` keep
/// `RESULT_LINE_GAP` from each other; under `board_mine` `MINE_LINE_BELOW` stay free to the
/// highest part of the letters of `fall_line`; over the last line `LAST_LINE_ABOVE` stay free
/// from the lowest part of the letters of the next line, and under it `LAST_LINE_BELOW` to the
/// bottom of the screen. Each gap names its limit. The rows of the BEST 3 box stand as before
/// G35: with a name of the letter that reaches lowest (`lowest_keypad_letter`) in the upper of two
/// rows, less than `RESULT_LINE_GAP` stays between them, and G35 check 3 does not claim it there.
pub fn result_gaps(p: &Pictures, layout: &Layout) -> Vec<Gap> {
    let lines = result_line_boxes(p, layout);
    let mut out = Vec::new();
    for (i, a) in lines.iter().enumerate() {
        out.extend(gaps_to(a, &lines[i + 1..], RESULT_LINE_GAP, false));
    }
    if let (Some((_, mine)), Some((_, first))) = (lines.iter().find(|(k, _)| k == "board_mine"), lines.iter().find(|(k, _)| k == "fall_line")) {
        let free = first.1 - (mine.1 + mine.3);
        out.push(Gap { a: "board_mine (lowest letters)".to_string(), b: "fall_line (highest letters)".to_string(), gap: free, least: MINE_LINE_BELOW, above: false });
    }
    if let Some((k, last)) = lines.iter().find(|(k, _)| k == "res_again" || k == "res_enter_name") {
        if let Some((_, next)) = lines.iter().find(|(k, _)| k == "next_line") {
            let free = last.1 - (next.1 + next.3);
            out.push(Gap { a: "next_line (lowest letters)".to_string(), b: format!("{k} (highest letters)"), gap: free, least: LAST_LINE_ABOVE, above: false });
        }
        let free = SCREEN_H - (last.1 + last.3);
        out.push(Gap { a: format!("{k} (lowest letters)"), b: "the bottom of the screen".to_string(), gap: free, least: LAST_LINE_BELOW, above: false });
    }
    out
}

/// G35 2.2: the letter of the keypad that reaches lowest under its base line when it is drawn as
/// `l` is (the same size, step and font), with how far it reaches under the base line, from a
/// measurement of every letter of the keypad; of two that reach as low, the first on the keypad.
pub fn lowest_keypad_letter(l: &Label, layout: &Layout) -> (char, f64) {
    let mut lowest: Option<(char, f64)> = None;
    for c in KEYPAD_ROWS.concat().chars() {
        let one = Label { text: c.to_string(), ..l.clone() };
        let b = one.glyph_box(layout).unwrap_or_else(|| panic!("a box of the letter {c:?} of the keypad"));
        let reach = b.1 + b.3 - one.baseline;
        if lowest.is_none_or(|(_, r)| reach > r) {
            lowest = Some((c, reach));
        }
    }
    lowest.expect("a letter of the keypad with a box")
}

/// G35 check 1: the three cases of a fall, by name.
pub const FALL_CASES: [&str; 3] = ["crossing", "other", "nobody"];

/// G35 check 1: the fix line of a case of a fall with the values as the screen shows them:
/// seconds in tenths, the damage of a hit (in tenths, as the rules give it), the HP of the unit
/// that fell and of the other one (whole HP).
pub fn shown_fall(case: &str, unit: Unit, secs: i64, damage: i32, hp: i64, other_hp: i64) -> FixLine {
    let f = Fall { clock: (secs * 6) as u32, unit, damage, hp_before: (hp * 10) as i32, other_hp: Some((other_hp * 10) as i32), crossing: case == "crossing" };
    match case {
        "crossing" => FixLine::Crossing(f),
        "other" => FixLine::Other(f),
        _ => FixLine::Nobody(f),
    }
}

/// G35 check 1: the whole range of each value a fall line shows, in the units of `shown_fall`:
/// the seconds from 0.0 to 45.0, the three sizes of a hit, the HP of the unit from 1 to full and
/// the HP of the other one from 1 to full.
pub fn fall_ranges(unit: Unit) -> [Vec<i64>; 4] {
    [
        (0..=450).collect(),
        [HitSize::Small, HitSize::Medium, HitSize::Big].iter().map(|h| i64::from(h.damage())).collect(),
        (1..=up(unit.full_hp())).collect(),
        (1..=up(unit.other().full_hp())).collect(),
    ]
}

/// The widths of the lines of `fix_lines` as the result screen draws them, added up.
pub fn fix_width(fix: &FixLine, w: &Words, layout: &Layout) -> f64 {
    result_labels(fix, 0, false, w, layout).iter().filter(|l| FIX_LINE_KEYS.contains(&l.key)).map(|l| l.width(layout)).sum()
}

/// The keys of the drawn lines of `fix_lines`.
pub const FIX_LINE_KEYS: [&str; 3] = ["fall_line", "fall_rest", "next_line"];

/// G35 check 1: a case of a fall with each value at its longest: the value of its range that
/// makes the lines widest (the first such one), the others fixed. A value is in one line only,
/// so each is chosen on its own.
pub fn longest_fall(case: &str, unit: Unit, w: &Words, layout: &Layout) -> FixLine {
    let ranges = fall_ranges(unit);
    let mut v: [i64; 4] = [ranges[0][0], ranges[1][0], ranges[2][0], ranges[3][0]];
    let make = |v: &[i64; 4]| shown_fall(case, unit, v[0], v[1] as i32, v[2], v[3]);
    for k in 0..4 {
        let mut best = (f64::MIN, v[k]);
        for &x in &ranges[k] {
            let mut t = v;
            t[k] = x;
            let width = fix_width(&make(&t), w, layout);
            if width > best.0 {
                best = (width, x);
            }
        }
        v[k] = best.1;
    }
    make(&v)
}

/// G35 check 7: the four cases at their longest, each with the unit whose lines are wider (a
/// unit that fell and the other one are never the same), with a name for the picture.
pub fn longest_cases(w: &Words, layout: &Layout) -> Vec<(&'static str, FixLine)> {
    let mut out = Vec::new();
    for case in FALL_CASES {
        let [a, b] = Unit::BOTH.map(|u| longest_fall(case, u, w, layout));
        out.push((case, if fix_width(&b, w, layout) > fix_width(&a, w, layout) { b } else { a }));
    }
    out.push(("none", FixLine::NoFall));
    out
}

/// G35: a screen with the lines of `fix_lines` of another fix line, drawn as the result screen
/// draws them (at the places for their number), in the place of those it has. All else stays.
pub fn with_fix_lines(p: &Pictures, fix: &FixLine, w: &Words, layout: &Layout) -> Pictures {
    let mut q = p.clone();
    let first = q.items.iter().position(|i| matches!(i.what, What::Word(k) if FIX_LINE_KEYS.contains(&k)));
    q.items.retain(|i| !matches!(i.what, What::Word(k) if FIX_LINE_KEYS.contains(&k)));
    if let Some(first) = first {
        let new: Vec<Picture> = result_labels(fix, 0, false, w, layout)
            .into_iter()
            .filter(|l| FIX_LINE_KEYS.contains(&l.key))
            .map(|l| Picture { what: What::Word(l.key), draw: Draw::Label(l) })
            .collect();
        q.items.splice(first..first, new);
    }
    q
}

/// The size of the words of the sign: `SIGN_SIZE` in a match, `PREVIEW_SIGN_SIZE` in the preview.
pub fn sign_size(preview: bool) -> f64 {
    if preview {
        PREVIEW_SIGN_SIZE
    } else {
        SIGN_SIZE
    }
}

/// The factor of the box, edge and inner spaces of the sign on those of a match.
pub fn sign_factor(preview: bool) -> f64 {
    sign_size(preview) / SIGN_SIZE
}

/// The sign's box (x, y, w, h) for a text width: text width + 48 wide, 104 high, centred on x
/// 480, top at `SIGN_TOP` (G19 2.3); in the preview (G26 2.5) the 48 and the 104 smaller by
/// `sign_factor`, top at `PREVIEW_SIGN_TOP`.
pub fn sign_box(text_w: f64, preview: bool) -> (f64, f64, f64, f64) {
    let f = sign_factor(preview);
    let w = text_w + 48.0 * f;
    let top = if preview { PREVIEW_SIGN_TOP } else { SIGN_TOP };
    (SCREEN_W / 2.0 - w / 2.0, top, w, 104.0 * f)
}

/// The edge of the sign box and the place of the base line of its words under the top of the
/// box: 6 and 80 px in a match, smaller by `sign_factor` in the preview.
pub fn sign_edge_and_baseline(preview: bool) -> (f64, f64) {
    let f = sign_factor(preview);
    (6.0 * f, 80.0 * f)
}

/// Adds the words to the picture board.
struct Ink<'a> {
    p: Pictures,
    layout: &'a Layout,
}

impl Ink<'_> {
    fn label(&mut self, l: Label) {
        self.p.items.push(Picture { what: What::Word(l.key), draw: Draw::Label(l) });
    }

    fn shape(&mut self, key: &'static str, s: Shape) {
        self.p.items.push(Picture { what: What::WordBox(key), draw: Draw::Shape(s) });
    }

    fn left(&mut self, key: &'static str, text: String, size: f64, x: f64, y: f64, colour: Rgba) {
        self.label(Label::left(key, text, size, x, y, colour));
    }

    fn centred(&mut self, key: &'static str, text: String, size: f64, x: f64, y: f64, colour: Rgba) {
        let l = Label::centred(self.layout, key, text, size, x, y, colour);
        self.label(l);
    }
}

/// What the screen shows in a frame: the picture board of G9 with the words of the word set
/// `w` (sections 4 to 6). Pure: the control, the view clock with its marks, the pop-up words,
/// what loaded and the glyph layout.
pub fn screen(c: &Control, look: &Look, talk: &Talk, art: &Art, layout: &Layout, w: &Words) -> Pictures {
    screen_of(c, look, talk, art, layout, w, false)
}

/// The screen as `screen` draws it, but with the two name tags of the standing units at every
/// tick, also when their plates overlap (as before G26 2.3). For the checks only.
pub fn screen_with_all_tags(c: &Control, look: &Look, talk: &Talk, art: &Art, layout: &Layout, w: &Words) -> Pictures {
    screen_of(c, look, talk, art, layout, w, true)
}

fn screen_of(c: &Control, look: &Look, talk: &Talk, art: &Art, layout: &Layout, w: &Words, all_tags: bool) -> Pictures {
    let mut ink = Ink { p: match_screen(c, look, talk, art, layout, w, all_tags), layout };
    // 6. The result screen. The match HUD (G19 2.5) and the words and numbers of the match with
    // the SWAP button (G22 2.2) are not drawn while it shows.
    if c.preview().is_none() && View::of(c).m.phase() == Phase::Over {
        ink.p.items.retain(|i| !is_hud(i.what) && !hidden_on_result(i.what));
        ink.shape("result_layer",Shape::Rect { x: 0.0, y: 0.0, w: SCREEN_W, h: SCREEN_H, colour: at(RESULT_LAYER, 0.92) });
        for l in result_lines(View::of(c).m, c.replay_ready(), w, layout) {
            ink.label(l);
        }
    }
    ink.p
}

/// The words and numbers of a match and the SWAP button (G22 2.2): the name tags, `will_fall`
/// (with its plate and point, G38 F3), `unit_down`, the pop-up words, `pop_wasted`, the sign, the
/// numbers of the hits on their tags (G38 F2), and the box, arrows, rings and words of the
/// button. G24 2.2: also the ring of a blocked big hit, for the ticks of its 36 that fall on the
/// result screen. G34 2.2 with G38 F4: also the two bars with the HP in them. The result screen
/// does not draw them; the background, the units, the hunters and the tags of the hits stay under
/// its layer. No tag can show there: every hit lands before the clock reaches the end of the
/// match, so none is in view then.
pub fn hidden_on_result(what: What) -> bool {
    is_bar(what)
        || matches!(
            what,
            What::G8(Part::Damage(_) | Part::Button | Part::ButtonEdge | Part::Arrow | Part::Ring)
                | What::TagPlate(_)
                | What::Tag(_)
                | What::DamagePlate(_)
                | What::BlockRing(_)
                | What::Word("will_fall" | "unit_down" | "pop_both" | "pop_fell" | "pop_back" | "pop_wasted" | "sign_took" | "btn_swap" | "btn_hint")
                | What::WordBox("sign_took" | "will_fall" | "will_fall_point")
        )
}

/// A part of the bar of a unit (G38 F1): its edge, field, dark part, fill, red part with its
/// white edge, or the HP in its field.
pub fn is_bar(what: What) -> bool {
    matches!(what, What::G8(Part::Bar(_) | Part::Field(_) | Part::Lost(_) | Part::Fill(_) | Part::Mark(_) | Part::MarkEdge(_) | Part::Hp(_)))
}

/// The unit of a part of a bar.
pub fn bar_unit(what: What) -> Option<Unit> {
    match what {
        What::G8(Part::Bar(u) | Part::Field(u) | Part::Lost(u) | Part::Fill(u) | Part::Mark(u) | Part::MarkEdge(u) | Part::Hp(u)) => Some(u),
        _ => None,
    }
}

/// The box of the bar of each unit that a screen draws: all of it, with its edge, its field and
/// the HP in it.
pub fn bar_boxes(p: &Pictures, layout: &Layout) -> Vec<(Unit, Area)> {
    let mut out: Vec<(Unit, Area)> = Vec::new();
    for i in &p.items {
        let (Some(u), Some(b)) = (bar_unit(i.what), super::view::picture_bounds(layout, &i.draw)) else { continue };
        match out.iter_mut().find(|(v, _)| *v == u) {
            Some((_, a)) => *a = union(*a, b),
            None => out.push((u, b)),
        }
    }
    out
}

/// G34 2.2 with G38 F4: the parts of the two bars that a screen of the match would draw at this
/// moment, in drawing order. For the check that the result screen draws none of them.
pub fn result_bar_items(c: &Control, look: &Look, talk: &Talk, art: &Art, layout: &Layout, w: &Words) -> Vec<Picture> {
    result_hidden_items(c, look, talk, art, layout, w).into_iter().filter(|i| is_bar(i.what)).collect()
}

/// The screen of a match at this moment, before the result screen is laid over it, in drawing
/// order. For the checks of the pictures only: they put back a part of it as it was drawn before.
pub fn match_items(c: &Control, look: &Look, talk: &Talk, art: &Art, layout: &Layout, w: &Words) -> Pictures {
    match_screen(c, look, talk, art, layout, w, false)
}

/// G24 2.2: the rings of blocked big hits that a screen of the match would draw at this moment,
/// in drawing order. Empty when no ring runs.
pub fn result_ring_items(c: &Control, look: &Look, talk: &Talk, art: &Art, layout: &Layout, w: &Words) -> Vec<Picture> {
    result_hidden_items(c, look, talk, art, layout, w).into_iter().filter(|i| matches!(i.what, What::BlockRing(_))).collect()
}

/// G24 2.2: the ticks since the latest blocked big hit, if one is still within the 36 ticks of
/// its ring.
pub fn ring_ticks(look: &Look) -> Option<u64> {
    Unit::BOTH.iter().filter_map(|&u| look.blocked_ago(u)).filter(|&t| t < RING_TICKS).min()
}

/// The items of `hidden_on_result` as a screen of the match would draw them at this moment, in
/// drawing order. For the check that the result screen shows none of them.
pub fn result_hidden_items(c: &Control, look: &Look, talk: &Talk, art: &Art, layout: &Layout, w: &Words) -> Vec<Picture> {
    match_screen(c, look, talk, art, layout, w, false).items.into_iter().filter(|i| hidden_on_result(i.what)).collect()
}

/// A part of a name tag: its plate or its word.
pub fn is_tag(what: What) -> bool {
    matches!(what, What::TagPlate(_) | What::Tag(_))
}

/// The plates of the two name tags of a screen, when both are drawn.
pub fn tag_plates(p: &Pictures) -> Option<[Area; 2]> {
    let plate = |u: Unit| match p.find(What::TagPlate(u)) {
        Some(Draw::Shape(Shape::Rect { x, y, w, h, .. })) => Some((*x, *y, *w, *h)),
        _ => None,
    };
    Some([plate(Unit::Big)?, plate(Unit::Small)?])
}

/// G26 2.3: the two plates of the name tags overlap (they share more than an edge).
pub fn tag_plates_overlap(p: &Pictures) -> bool {
    tag_plates(p).is_some_and(|[a, b]| gap(a, b) < 0.0)
}

/// The screen of `screen` before the result screen is laid over it. G26 2.3, in place of G9 4.4
/// at those ticks: at a tick when the plates of the two name tags would overlap, neither tag is
/// drawn (unless `all_tags`, for the checks).
fn match_screen(c: &Control, look: &Look, talk: &Talk, art: &Art, layout: &Layout, w: &Words, all_tags: bool) -> Pictures {
    let v = View::of(c);
    let m = v.m;
    let preview = c.preview().is_some();
    let korean = w.lang == Lang::Korean;
    let mut ink = Ink { p: picture_board(v, look, art, layout), layout };

    // The name tags in the word set, and the distance in words in place of the bare number.
    for item in &mut ink.p.items {
        let what = item.what;
        match what {
            What::TagPlate(unit) => {
                if let Draw::Shape(Shape::Rect { x, w: pw, .. }) = &mut item.draw {
                    let name = w.unit(unit);
                    let centre = *x + *pw / 2.0;
                    let nw = width_at(layout, word_step(unit_key(unit), TAG_SIZE, name), name, TAG_SIZE) + 10.0;
                    *x = centre - nw / 2.0;
                    *pw = nw;
                }
            }
            What::Tag(unit) => {
                if let Draw::Shape(Shape::Text { x, baseline, .. }) = item.draw {
                    let l = Label::centred(layout, unit_key(unit), w.unit(unit).to_string(), TAG_SIZE, x, baseline, TAG_TEXT);
                    item.draw = Draw::Label(l);
                }
            }
            What::G8(Part::Distance) => {
                let text = w.text("hud_distance", &[("m", metres(m.distance()))]);
                *item = Picture { what: What::Word("hud_distance"), draw: Draw::Label(Label::left("hud_distance", text, 30.0, 24.0, 36.0, WHITE)) };
            }
            _ => {}
        }
    }
    // G26 2.3: neither tag where the two plates, as wide as their words, would overlap. The
    // rings and everything else stay as they are.
    if !all_tags && tag_plates_overlap(&ink.p) {
        ink.p.items.retain(|i| !is_tag(i.what));
    }

    // The swap button's words.
    ink.centred("btn_swap", w.text("btn_swap", &[]), if korean { 38.0 } else { 30.0 }, 798.0, 492.0, WHITE);
    ink.centred("btn_hint", w.text("btn_hint", &[]), 16.0, 836.0, 518.0, PALE_BLUE);

    // `will_fall` on its plate with its point down into the bar of the unit in front (G38 F3),
    // at the same steps as before: while the red part of that bar is its whole fill.
    let front = m.front();
    if let (Some(hit), true, false) = (m.hits_in_view().first(), m.stands(front), m.phase() == Phase::Over) {
        if mark_kind(m.hp(front), hit.size.damage()) == MarkKind::Falls {
            let ((x, y, pw, ph), point, words) = will_fall_items(front, w, layout);
            ink.shape("will_fall", Shape::Rect { x, y, w: pw, h: ph, colour: WILL_FALL_PLATE });
            ink.shape("will_fall_point", point);
            ink.label(words);
        }
    }
    // `unit_down` in the bar of a unit that is down: seconds left, the next whole number up.
    for unit in Unit::BOTH {
        if let Some(l) = down_label(&v, layout, w, unit) {
            ink.label(l);
        }
    }

    if preview {
        // 4.1 The preview: frame and band. G26 2.5, in place of the tag of G10a 4.1: the tag
        // `tag_preview` is not drawn; the band and the frame say that no match runs yet.
        ink.shape("preview_frame", Shape::Edge { x: 6.0, y: 6.0, w: SCREEN_W - 12.0, h: SCREEN_H - 12.0, thickness: 4.0, colour: at(YELLOW, 0.75) });
        ink.shape("band_start", Shape::Rect { x: 0.0, y: 172.0, w: SCREEN_W, h: 66.0, colour: at(BLACK, 0.60) });
        ink.centred("band_start", w.text("band_start", &[]), 44.0, SCREEN_W / 2.0, 222.0, YELLOW);
    } else {
        match m.phase() {
            Phase::Ready => {
                // 4.2 The start band over the still board of the real match (G19 2.2).
                let (top, h) = START_BAND;
                let [b1, b2, b3] = START_BASELINES;
                ink.shape("start_band", Shape::Rect { x: 0.0, y: top, w: SCREEN_W, h, colour: at(BLACK, 0.60) });
                ink.centred("start_1", w.text("start_1", &[]), if korean { 38.0 } else { 34.0 }, SCREEN_W / 2.0, b1, WHITE);
                ink.centred("start_2", w.text("start_2", &[]), 28.0, SCREEN_W / 2.0, b2, LIGHT_GREY);
                ink.centred("start_line", w.text("start_line", &[]), 26.0, SCREEN_W / 2.0, b3, YELLOW);
            }
            Phase::Walking | Phase::Over => {
                // G26 2.2, in place of "shown all through Walking" of G10a section 5: only from
                // the first press that did nothing on, not while the count is 0.
                if m.phase() == Phase::Walking && m.counts().wasted > 0 {
                    let count = Value::Whole(i64::from(m.counts().wasted));
                    ink.left("hud_wasted", w.text("hud_wasted", &[("count", count)]), 28.0, 24.0, 522.0, WASTED_ORANGE);
                }
                if let Some(a) = talk.wasted_shown() {
                    let text = w.text("pop_wasted", &[]);
                    let x = WASTED_RIGHT - width_at(layout, word_step("pop_wasted", WASTED_SIZE, &text), &text, WASTED_SIZE);
                    ink.left("pop_wasted", text, WASTED_SIZE, x, WASTED_BASELINE, at(POP_ORANGE, a));
                }
                for (k, (pop, a)) in talk.shown().into_iter().enumerate() {
                    let values = pop.unit.map(|u| [("unit", Value::Text(w.unit(u)))]);
                    let text = w.text(pop.key, values.as_ref().map_or(&[][..], |v| &v[..]));
                    let colour = match (pop.key, pop.unit) {
                        ("pop_back", Some(u)) => unit_colour(u),
                        _ => RED,
                    };
                    ink.centred(pop.key, text, POP_SIZE, SCREEN_W / 2.0, POP_FIRST + POP_GAP * k as f64, at(colour, a));
                }
            }
        }
    }

    // The sign of a blocked big hit, over the pop-up words; smaller in the preview (G26 2.5).
    if let Some((unit, a)) = sign_of(look) {
        let size = sign_size(preview);
        let (edge, baseline) = sign_edge_and_baseline(preview);
        let text = w.text("sign_took", &[("unit", Value::Text(w.unit(unit)))]);
        let tw = width_at(layout, word_step("sign_took", size, &text), &text, size);
        let (x, y, bw, bh) = sign_box(tw, preview);
        ink.shape("sign_took", Shape::Rect { x, y, w: bw, h: bh, colour: at(BLACK, 0.75 * a) });
        ink.shape("sign_took", Shape::Edge { x, y, w: bw, h: bh, thickness: edge, colour: at(SIGN_YELLOW, a) });
        ink.centred("sign_took", text, size, x + bw / 2.0, y + baseline, at(SIGN_YELLOW, a));
    }
    ink.p
}

/// G37 F3, in place of the colour, size and place of the row `will_fall` of G10a section 5: white
/// letters at 38 px (Korean 40 px, from the Korean letters of 40 px) on a red plate that one
/// cannot see through, 40 px high, with 6 px free to the left and to the right of the letters.
pub const WILL_FALL_SIZE: f64 = 38.0;
pub const WILL_FALL_SIZE_KOREAN: f64 = 40.0;
pub const WILL_FALL_PLATE: Rgba = [205, 28, 28, 255];
pub const WILL_FALL_PLATE_H: f64 = 40.0;
pub const WILL_FALL_SIDE: f64 = 6.0;
/// G38 F3: the plate lies from y 213 to 253, 9 px below the sign (it ends at y 204) and above
/// BIG's bar (from y 264), with its point between.
pub const WILL_FALL_TOP: f64 = 213.0;
/// With SMALL in front the plate begins this many px right of the right end of BIG's bar at rest
/// (at least 6, G38 F3).
pub const WILL_FALL_PAST_BIG: f64 = 8.0;
/// G38 F3: the point under the plate, 10 px down in the colour of the plate: its base 12 px wide
/// on the lower edge of the plate, its middle and its tip at this x, over the middle of the place
/// where the unit in front stands at rest (`FRONT_X`), for both units. So the tip lies in the bar
/// of the unit in front at rest (BIG's from 317 to 523, SMALL's from 356 to 498) and is nearer to
/// that unit than to the other one (at x 300), and the base lies inside the lower edge of the
/// plate (from 414 to 426; the plate begins at x 317 with BIG in front and at x 411 with SMALL in
/// front).
pub const WILL_FALL_POINT_X: f64 = FRONT_X;
pub const WILL_FALL_POINT_W: f64 = 12.0;
pub const WILL_FALL_POINT_H: f64 = 10.0;

/// G38 F3: the plate (x, y, w, h), its point and the words of `will_fall` with `front` in front.
/// With BIG in front the plate begins at the left end of BIG's bar at rest; with SMALL in front
/// `WILL_FALL_PAST_BIG` px right of the right end of BIG's bar at rest (BIG behind), so it never
/// lies over BIG's bar. The plate and its point stay there while the units change places and do
/// not move with the bars. The letters stand 6 px from the left and right edges of the plate and
/// in the middle of its height, both by the box of the letters as the glyph sheets give it.
pub fn will_fall_items(front: Unit, w: &Words, layout: &Layout) -> (Area, Shape, Label) {
    let size = if w.lang == Lang::Korean { WILL_FALL_SIZE_KOREAN } else { WILL_FALL_SIZE };
    let text = w.text("will_fall", &[]);
    let big = bar_box(Places::at_rest(front), Unit::Big);
    let x = match front {
        Unit::Big => big.0,
        Unit::Small => big.0 + big.2 + WILL_FALL_PAST_BIG,
    };
    let y = WILL_FALL_TOP;
    let bottom = y + WILL_FALL_PLATE_H;
    let middle = WILL_FALL_POINT_X;
    let point = Shape::Triangle {
        a: (middle - WILL_FALL_POINT_W / 2.0, bottom),
        b: (middle + WILL_FALL_POINT_W / 2.0, bottom),
        c: (middle, bottom + WILL_FALL_POINT_H),
        colour: WILL_FALL_PLATE,
    };
    // The box of the letters with the pen at x 0 on base line 0.
    let (gx, gy, gw, gh) = Label::left("will_fall", text.clone(), size, 0.0, 0.0, WHITE).glyph_box(layout).unwrap_or((0.0, -size, 0.0, size));
    let words = Label::left("will_fall", text, size, x + WILL_FALL_SIDE - gx, y + (WILL_FALL_PLATE_H - gh) / 2.0 - gy, WHITE);
    ((x, y, gw + 2.0 * WILL_FALL_SIDE, WILL_FALL_PLATE_H), point, words)
}

/// The size of `unit_down` (G10a).
pub const DOWN_SIZE: f64 = 22.0;

/// G38 F3, in place of the colour and place of G10a and G34 2.4: `unit_down` of a unit as a
/// screen of a match draws it, while the unit is down: the seconds left, the next whole number
/// up, in white, centred by the box of its letters in the bar of the unit with its field, so it
/// moves with the bar. None while it stands.
pub fn down_label(v: &View, layout: &Layout, w: &Words, unit: Unit) -> Option<Label> {
    let left = v.m.down_time(unit);
    (left > 0).then(|| {
        let text = w.text("unit_down", &[("secs", Value::Whole(i64::from(left.div_ceil(60))))]);
        let (bx, by, bw, bh) = bar_box(v.places, unit);
        let (gx, gy, gw, gh) = Label::left("unit_down", text.clone(), DOWN_SIZE, 0.0, 0.0, WHITE).glyph_box(layout).unwrap_or((0.0, -DOWN_SIZE, 0.0, DOWN_SIZE));
        Label::left("unit_down", text, DOWN_SIZE, bx + (bw - gw) / 2.0 - gx, by + (bh - gh) / 2.0 - gy, WHITE)
    })
}

/// The match HUD (G19 2.5): the distance, the time bar with its track, the time and the count
/// of wasted presses.
pub fn is_hud(what: What) -> bool {
    matches!(
        what,
        What::Word("hud_distance" | "hud_wasted") | What::G8(Part::Distance | Part::TimeTrack | Part::TimeBar | Part::Time)
    )
}

// ---- The measurements of G19 (docs/spec/G19_frontline_swap_polish.md), for the picture
// program and the tests ----

/// A box (x, y, w, h).
pub type Area = (f64, f64, f64, f64);

/// The gap between two boxes (G19 section 1): the space between them across and the space
/// between them down, the larger of the two; below 0 an overlap.
pub fn gap(a: Area, b: Area) -> f64 {
    let across = (b.0 - (a.0 + a.2)).max(a.0 - (b.0 + b.2));
    let down = (b.1 - (a.1 + a.3)).max(a.1 - (b.1 + b.3));
    across.max(down)
}

/// One measured gap with its limit: at least `least`, or above it when `above`.
#[derive(Clone, Debug, PartialEq)]
pub struct Gap {
    pub a: String,
    pub b: String,
    pub gap: f64,
    pub least: f64,
    pub above: bool,
}

impl Gap {
    pub fn ok(&self) -> bool {
        if self.above {
            self.gap > self.least
        } else {
            self.gap >= self.least
        }
    }

    pub fn line(&self) -> String {
        let limit = if self.above { format!("above {}", self.least) } else { format!("at least {}", self.least) };
        format!("{} to {}: {:.1} px ({limit}){}", self.a, self.b, self.gap, if self.ok() { "" } else { " BELOW THE LIMIT" })
    }
}

/// The boxes of the items of a screen that `pick` names, in drawing order.
fn boxes_of(p: &Pictures, layout: &Layout, pick: impl Fn(What, &Draw) -> Option<String>) -> Vec<(String, Area)> {
    p.items
        .iter()
        .filter_map(|i| {
            let name = pick(i.what, &i.draw)?;
            super::view::picture_bounds(layout, &i.draw).map(|b| (name, b))
        })
        .collect()
}

/// The box of the first item of a kind.
fn box_of(p: &Pictures, layout: &Layout, what: What) -> Option<Area> {
    p.items.iter().find(|i| i.what == what).and_then(|i| super::view::picture_bounds(layout, &i.draw))
}

/// The HUD boxes: the distance, the time track and bar, the time, the count of wasted presses.
fn hud_boxes(p: &Pictures, layout: &Layout) -> Vec<(String, Area)> {
    boxes_of(p, layout, |w, _| is_hud(w).then(|| format!("{w:?}")))
}

fn gaps_to(a: &(String, Area), others: &[(String, Area)], least: f64, above: bool) -> Vec<Gap> {
    others.iter().map(|(n, b)| Gap { a: a.0.clone(), b: n.clone(), gap: gap(a.1, *b), least, above }).collect()
}

/// The boxes of the lines of the start band, top to bottom.
fn band_lines(p: &Pictures, layout: &Layout) -> Vec<(String, Area)> {
    boxes_of(p, layout, |w, _| match w {
        What::Word(k @ ("start_1" | "start_2" | "start_line")) => Some(k.to_string()),
        _ => None,
    })
}

/// G22 2.1, on any screen with the start band, with or without the name line: the gap between
/// every two lines of the band (at least `BAND_LINE_GAP`). Empty when the band does not show.
pub fn band_line_gaps(p: &Pictures, layout: &Layout) -> Vec<Gap> {
    let lines = band_lines(p, layout);
    let mut out = Vec::new();
    for (i, a) in lines.iter().enumerate() {
        out.extend(gaps_to(a, &lines[i + 1..], BAND_LINE_GAP, false));
    }
    out
}

/// The drawn box of the name line, if the screen shows it.
pub fn name_line_box(p: &Pictures) -> Option<Area> {
    p.items.iter().find_map(|i| match (i.what, &i.draw) {
        (What::WordBox("name_line"), Draw::Shape(Shape::Edge { x, y, w, h, .. })) => Some((*x, *y, *w, *h)),
        _ => None,
    })
}

/// G24 2.1: the space between the words of the name line and the inner side of the 1 px edge
/// of its box, on each of the four sides (left, top, right, bottom), measured on the drawn box
/// and the glyph box of the words. Above 0 on every side: the words do not touch the edge.
/// `None` when the screen has no name line.
pub fn name_line_space(p: &Pictures, layout: &Layout) -> Option<[f64; 4]> {
    let (x, y, w, h) = name_line_box(p)?;
    let words = box_of(p, layout, What::Word("name_line"))?;
    let (ix, iy, iw, ih) = (x + NAME_LINE_EDGE, y + NAME_LINE_EDGE, w - 2.0 * NAME_LINE_EDGE, h - 2.0 * NAME_LINE_EDGE);
    Some([words.0 - ix, words.1 - iy, (ix + iw) - (words.0 + words.2), (iy + ih) - (words.1 + words.3)])
}

/// G19 2.2, on a start band with the name line: the gap between the name line box and every
/// bar (G38 F4, in place of every column and every number above a column; at least 6 px); the
/// lines of the band keep at least `BAND_LINE_GAP` from each other (G22 2.1) and from the name
/// line box (G24 2.1, in place of "do not touch"); the band words and the name line stay clear
/// of the distance line, the time bar and the time. Empty when the screen has no name line.
pub fn start_band_gaps(p: &Pictures, layout: &Layout) -> Vec<Gap> {
    let Some(name_box) = name_line_box(p) else {
        return Vec::new();
    };
    let name = ("name line box".to_string(), name_box);
    let bars: Vec<(String, Area)> = bar_boxes(p, layout).into_iter().map(|(u, b)| (format!("bar {}", u.name()), b)).collect();
    let mut out = gaps_to(&name, &bars, 6.0, false);
    let mut lines = band_lines(p, layout);
    out.extend(band_line_gaps(p, layout));
    lines.push(name.clone());
    for a in &lines[..lines.len() - 1] {
        out.extend(gaps_to(a, std::slice::from_ref(&name), BAND_LINE_GAP, false));
    }
    let mut words: Vec<(String, Area)> = lines[..lines.len() - 1].to_vec();
    words.extend(boxes_of(p, layout, |w, _| (w == What::Word("name_line")).then(|| "name_line".to_string())));
    let hud = hud_boxes(p, layout);
    for a in &words {
        out.extend(gaps_to(a, &hud, 0.0, true));
    }
    out
}

/// G19 2.3, in a match with the sign and `will_fall`: the space from the bottom of the sign box
/// down to the top of the letters of `will_fall` (at least 8 px), and the sign box clear of the
/// distance line, the time bar and the time. Empty when the screen has not both. The 8 px of
/// G37 2.3 to the top of the plate of `will_fall` are measured by the test of G37 check 1.
pub fn sign_gaps(p: &Pictures, layout: &Layout) -> Vec<Gap> {
    let (Some(sign), Some(fall)) = (box_of(p, layout, What::WordBox("sign_took")), box_of(p, layout, What::Word("will_fall"))) else {
        return Vec::new();
    };
    let mut out = vec![Gap {
        a: "sign box (bottom)".to_string(),
        b: "will_fall (top)".to_string(),
        gap: fall.1 - (sign.1 + sign.3),
        least: 8.0,
        above: false,
    }];
    out.extend(gaps_to(&("sign box".to_string(), sign), &hud_boxes(p, layout), 0.0, true));
    out
}

/// G19 2.4, with `pop_wasted` shown: its gap to every name tag, HUD word or number, bar (G38,
/// in place of the column numbers), `will_fall` (with its plate, G37 F3), `unit_down`, pop-up
/// word and the sign box (at least 6 px). Empty when it does not show.
pub fn wasted_gaps(p: &Pictures, layout: &Layout) -> Vec<Gap> {
    let Some(wasted) = box_of(p, layout, What::Word("pop_wasted")) else {
        return Vec::new();
    };
    let mut others: Vec<(String, Area)> = bar_boxes(p, layout).into_iter().map(|(u, b)| (format!("bar {}", u.name()), b)).collect();
    others.extend(boxes_of(p, layout, |w, _| match w {
        What::TagPlate(u) => Some(format!("name tag {}", u.name())),
        What::Word(k @ ("will_fall" | "unit_down" | "pop_both" | "pop_fell" | "pop_back")) => Some(k.to_string()),
        What::WordBox("will_fall") => Some("plate of will_fall".to_string()),
        What::WordBox("sign_took") => Some("sign box".to_string()),
        w if is_hud(w) => Some(format!("{w:?}")),
        _ => None,
    }));
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for g in gaps_to(&("pop_wasted".to_string(), wasted), &others, 6.0, false) {
        // The sign is drawn as a box and an edge of the same place: one gap each.
        if !seen.contains(&(g.b.clone(), g.gap.to_bits())) {
            seen.push((g.b.clone(), g.gap.to_bits()));
            out.push(g);
        }
    }
    out
}

/// G19 2.8: no unit picture covers a number or a word. A unit covers a number or a word that
/// lies under it, that is, one drawn before the unit and not drawn again after it. The gap
/// between the non-transparent part of each unit, as drawn, and every such number and word of
/// a screen of a match or of the start screens (above 0); numbers and words drawn over the unit
/// are not covered. The result screen and the keypad lie as a layer over the whole board, so
/// their screens are left out (empty).
pub fn unit_cover_gaps(p: &Pictures, art: &Art, opaque: &Opaque, layout: &Layout) -> Vec<Gap> {
    if p.items.iter().any(|i| matches!(i.what, What::WordBox("result_layer" | "name_layer"))) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (k, i) in p.items.iter().enumerate() {
        let (What::Unit(u), Draw::Sprite(s)) = (i.what, &i.draw) else { continue };
        let Some(data) = art.clip(s.clip) else { continue };
        let Some(b) = opaque.on_screen(s, data) else { continue };
        let under: Vec<(String, Area)> = p.items[..k]
            .iter()
            .filter(|w| !p.items[k + 1..].contains(w))
            .filter_map(|w| {
                let name = match &w.draw {
                    Draw::Label(l) => l.key.to_string(),
                    Draw::Shape(Shape::Text { text, .. }) => format!("{:?} {text:?}", w.what),
                    _ => return None,
                };
                super::view::picture_bounds(layout, &w.draw).map(|a| (name, a))
            })
            .collect();
        out.extend(gaps_to(&(format!("unit {} ({:?} frame {})", u.name(), s.clip, s.frame), b), &under, 0.0, true));
    }
    out
}

/// The smallest gap of a list, as a line for the summary.
pub fn smallest(gaps: &[Gap]) -> Option<&Gap> {
    gaps.iter().min_by(|a, b| a.gap.total_cmp(&b.gap))
}

// ---- The measurements of G34 (docs/spec/G34_preview_rings_and_clean_result_screens.md), for
// the picture program and the tests ----

/// G34 2.1: the px by which the boxes of the words and arrows of the SWAP button are grown on
/// every side; no part of a preview ring lies in them.
pub const RING_BOX_GROW: f64 = 4.0;

/// The box around two boxes.
pub fn union(a: Area, b: Area) -> Area {
    let (x0, y0) = (a.0.min(b.0), a.1.min(b.1));
    let (x1, y1) = ((a.0 + a.2).max(b.0 + b.2), (a.1 + a.3).max(b.1 + b.3));
    (x0, y0, x1 - x0, y1 - y0)
}

/// A box grown by `d` px on every side.
pub fn grown(a: Area, d: f64) -> Area {
    (a.0 - d, a.1 - d, a.2 + 2.0 * d, a.3 + 2.0 * d)
}

/// G34 2.1: the boxes of the words and arrows of the SWAP button as a screen draws them, not
/// grown: `btn_swap` and `btn_hint` by the game's own text measurement, and each arrow with its
/// shaft and its head together.
pub fn button_word_boxes(p: &Pictures, layout: &Layout) -> Vec<(String, Area)> {
    let mut out = boxes_of(p, layout, |w, _| match w {
        What::Word(k @ ("btn_swap" | "btn_hint")) => Some(k.to_string()),
        _ => None,
    });
    // The board draws each arrow as its shaft and then its head.
    let parts = boxes_of(p, layout, |w, _| (w == What::G8(Part::Arrow)).then(String::new));
    for (k, pair) in parts.chunks(2).enumerate() {
        if let Some(b) = pair.iter().map(|(_, b)| *b).reduce(union) {
            out.push((format!("arrow {}", k + 1), b));
        }
    }
    out
}

/// The box of the SWAP button as a screen draws it, if it does.
pub fn button_box(p: &Pictures) -> Option<Area> {
    match p.find(What::G8(Part::Button)) {
        Some(Draw::Shape(Shape::Rect { x, y, w, h, .. })) => Some((*x, *y, *w, *h)),
        _ => None,
    }
}

/// A ring of the preview as a screen draws it: its centre, the radii between which the window
/// draws its line (`ring_band`) and its opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingBand {
    pub x: f64,
    pub y: f64,
    pub inner: f64,
    pub outer: f64,
    pub alpha: u8,
}

impl RingBand {
    /// Whether a part of the ring lies outside a box.
    pub fn leaves(&self, b: Area) -> bool {
        self.x - self.outer < b.0 || self.x + self.outer > b.0 + b.2 || self.y - self.outer < b.1 || self.y + self.outer > b.1 + b.3
    }
}

/// G34 2.1: the rings of the preview on a screen, in drawing order.
pub fn preview_ring_bands(p: &Pictures) -> Vec<RingBand> {
    p.items
        .iter()
        .filter_map(|i| match (i.what, &i.draw) {
            (What::G8(Part::Ring), Draw::Shape(Shape::Ring { x, y, r, thickness, colour })) => {
                let (inner, outer) = super::ring_band(*r, *thickness);
                Some(RingBand { x: *x, y: *y, inner, outer, alpha: colour[3] })
            }
            _ => None,
        })
        .collect()
}

/// G34 2.1: how far a ring, with its full thickness, stays from a box; at 0 or below they
/// touch. A box in the hole of the ring counts from the inner side of the line.
pub fn ring_gap(ring: &RingBand, b: Area) -> f64 {
    let (x0, y0, x1, y1) = (b.0, b.1, b.0 + b.2, b.1 + b.3);
    let near = (x0 - ring.x).max(ring.x - x1).max(0.0).hypot((y0 - ring.y).max(ring.y - y1).max(0.0));
    let far = (ring.x - x0).abs().max((x1 - ring.x).abs()).hypot((ring.y - y0).abs().max((y1 - ring.y).abs()));
    (near - ring.outer).max(ring.inner - far)
}

/// G34 2.1: what a preview ring may not touch on a screen, each with its box: each unit as
/// drawn (the non-transparent part of the frame of its picture), each bar with the HP in it
/// (G38 F4, in place of each column and the number above it), each name tag (plate and word),
/// and every other word or number outside the button. The tag of a hit, its number and its
/// hunter are drawn over the rings and are not among them, nor the words of the button.
pub fn ring_free_boxes(p: &Pictures, art: &Art, opaque: &Opaque, layout: &Layout) -> Vec<(String, Area)> {
    let mut out = Vec::new();
    for i in &p.items {
        if let (What::Unit(u), Draw::Sprite(s)) = (i.what, &i.draw) {
            if let Some(b) = art.clip(s.clip).and_then(|d| opaque.on_screen(s, d)) {
                out.push((format!("unit {}", u.name()), b));
            }
        }
    }
    out.extend(bar_boxes(p, layout).into_iter().map(|(u, b)| (format!("bar {}", u.name()), b)));
    out.extend(boxes_of(p, layout, |w, d| match (w, d) {
        (w, _) if is_bar(w) => None,
        (What::TagPlate(u) | What::Tag(u), _) => Some(format!("name tag {}", u.name())),
        (What::Word("btn_swap" | "btn_hint"), _) | (What::G8(Part::Damage(_)), _) => None,
        (_, Draw::Label(l)) => Some(format!("word {}", l.key)),
        (_, Draw::Shape(Shape::Text { text, .. })) => Some(format!("number {text:?}")),
        _ => None,
    }));
    out
}

/// The scenes of the checks of G19 2.3 and 2.4, each a state set up for it (as the spec
/// allows), in Walking at match clock 600 with the view clock at 1000:
/// - `sign_and_will_fall`: BIG in front with 30 HP and SMALL behind, both standing at their
///   places, a big hit 30 steps away (so `will_fall` shows over BIG), and the sign of a blocked
///   big hit that BIG took 12 ticks before;
/// - `pop_wasted_and_longest_words`: SMALL down after a small hit, BIG in front with 30 HP, a
///   big hit coming (`will_fall` and `unit_down`), a wasted press 6 ticks before, the three
///   pop-up words `pop_both`, `pop_fell` and `pop_back` with the unit name that is wider in the
///   word set `w`, and the sign as above.
pub fn check_scenes(w: &Words, layout: &Layout) -> Vec<super::view::ViewScene> {
    use crate::{HandSetUp, Hit, HitSize};
    use super::view::ViewScene;
    let tick = 1000;
    let look = Look::given(tick, [Some(tick - 12), None], [Some(tick - 12), None]);
    let sign = Match::by_hand(HandSetUp {
        seed: crate::DEFAULT_SEED,
        clock: 600,
        front: Unit::Big,
        hp: [300, Unit::Small.full_hp()],
        hits: vec![Hit { clock: 630, size: HitSize::Big }],
    });

    let mut down = Match::by_hand(HandSetUp {
        seed: crate::DEFAULT_SEED,
        clock: 590,
        front: Unit::Small,
        hp: [300, 10],
        hits: vec![Hit { clock: 592, size: HitSize::Small }, Hit { clock: 640, size: HitSize::Big }],
    });
    while down.clock() < 594 {
        down.step();
    }
    down.press();
    while down.clock() < 600 {
        down.step();
    }
    let wide = |u: Unit| {
        let t = w.text("pop_fell", &[("unit", Value::Text(w.unit(u)))]);
        width_at(layout, word_step("pop_fell", POP_SIZE, &t), &t, POP_SIZE)
    };
    let longer = if wide(Unit::Small) >= wide(Unit::Big) { Unit::Small } else { Unit::Big };
    let talk = Talk::given(tick, &[("pop_both", None), ("pop_fell", Some(longer)), ("pop_back", Some(longer))], true);
    vec![
        ViewScene { name: "sign_and_will_fall".to_string(), control: Control::with_match(sign, false), look: look.clone(), talk: Talk::given(tick, &[], false) },
        ViewScene { name: "pop_wasted_and_longest_words".to_string(), control: Control::with_match(down, false), look, talk },
    ]
}

/// The match HUD as a screen of a match would draw it at this moment (G19 2.5): the distance in
/// words, the time track and bar, the time and the count of wasted presses. For the check that
/// the result screen shows none of it; the count is in it at any count, also at 0, where a
/// match does not draw it (G26 2.2), so the check always sees it.
pub fn hud_items(c: &Control, w: &Words) -> Vec<Picture> {
    let v = View::of(c);
    let m = v.m;
    let g8 = super::board(v);
    let distance = w.text("hud_distance", &[("m", metres(m.distance()))]);
    let mut out = vec![Picture { what: What::Word("hud_distance"), draw: Draw::Label(Label::left("hud_distance", distance, 30.0, 24.0, 36.0, WHITE)) }];
    for part in [Part::TimeTrack, Part::TimeBar, Part::Time] {
        for item in g8.items.iter().filter(|i| i.part == part) {
            out.push(Picture { what: What::G8(part), draw: Draw::Shape(item.shape.clone()) });
        }
    }
    let wasted = w.text("hud_wasted", &[("count", Value::Whole(i64::from(m.counts().wasted)))]);
    out.push(Picture { what: What::Word("hud_wasted"), draw: Draw::Label(Label::left("hud_wasted", wasted, 28.0, 24.0, 522.0, WASTED_ORANGE)) });
    out
}

/// The loading screen: `loading` centred, 28 px, grey.
pub fn loading_label(w: &Words, layout: &Layout) -> Label {
    Label::centred(layout, "loading", w.text("loading", &[]), 28.0, SCREEN_W / 2.0, SCREEN_H / 2.0 + 10.0, GREY)
}

/// The result lines of a screen that touch each other (boxes of their glyphs meet or overlap).
pub fn touching_result_lines(layout: &Layout, p: &Pictures) -> Vec<(&'static str, &'static str)> {
    const KEYS: [&str; 7] = ["res_title", "res_distance", "fall_line", "fall_rest", "next_line", "res_again", "res_enter_name"];
    let boxes: Vec<(&'static str, (f64, f64, f64, f64))> = p
        .items
        .iter()
        .filter_map(|i| match (&i.what, &i.draw) {
            (What::Word(k), Draw::Label(l)) if KEYS.contains(k) => l.glyph_box(layout).map(|b| (*k, b)),
            _ => None,
        })
        .collect();
    let mut touching = Vec::new();
    for (i, (ka, a)) in boxes.iter().enumerate() {
        for (kb, b) in &boxes[i + 1..] {
            if a.0 <= b.0 + b.2 && b.0 <= a.0 + a.2 && a.1 <= b.1 + b.3 && b.1 <= a.1 + a.3 {
                touching.push((*ka, *kb));
            }
        }
    }
    touching
}

/// Every label of a screen, for the checks.
pub fn labels(p: &Pictures) -> Vec<&Label> {
    p.items
        .iter()
        .filter_map(|i| match &i.draw {
            Draw::Label(l) => Some(l),
            _ => None,
        })
        .collect()
}

/// One match of `seed` played by `player` in frames of 1/60 s, as `play_with` presses, with the
/// look and the pop-up words; `seen` is called after every frame.
fn play_watched(seed: u64, player: crate::Autoplayer, mut seen: impl FnMut(&Control, &Look, &Talk)) -> (Control, Look, Talk) {
    let mut c = Control::new(seed);
    let (mut look, mut talk) = (Look::new(), Talk::new());
    while c.real().phase() != Phase::Over {
        super::autoplay_frame(&mut c, player);
        look.frame(1.0 / 60.0, &c);
        talk.frame(&look, &c);
        seen(&c, &look, &talk);
    }
    (c, look, talk)
}

/// The scenes of G10a check 9: the scenes of G9 (the preview at clocks 35, 71 and 100, the
/// start band, the sign 12 ticks after a blocked big hit, ...), Walking 6 ticks after each
/// pop-up word and after `pop_wasted` began (the first time in the matches of the autoplayers
/// on `seed`), and the result screen of each of the four cases 1.5 s after the match ended (the
/// first match of seeds `seed`, `seed` + 1, ... and the autoplayers with that case).
pub fn word_scenes(seed: u64) -> Vec<super::view::ViewScene> {
    use super::view::{view_scenes, ViewScene};
    let scene = |name: String, c: &Control, look: &Look, talk: &Talk| ViewScene { name, control: c.clone(), look: look.clone(), talk: talk.clone() };
    let mut all = view_scenes(seed);

    const POPS: [&str; 4] = ["pop_both", "pop_fell", "pop_back", "pop_wasted"];
    let mut pops: [Option<ViewScene>; 4] = [None, None, None, None];
    for player in crate::autoplay::ALL {
        play_watched(seed, player, |c, look, talk| {
            if c.real().phase() != Phase::Walking {
                return;
            }
            for (k, key) in POPS.iter().enumerate() {
                let now = if *key == "pop_wasted" {
                    talk.wasted_ago() == Some(6)
                } else {
                    talk.shown().iter().any(|(p, _)| p.key == *key && talk.tick() - p.start == 6)
                };
                if now && pops[k].is_none() {
                    pops[k] = Some(scene(format!("walking_{key}"), c, look, talk));
                }
            }
        });
    }
    for (k, s) in pops.into_iter().enumerate() {
        all.push(s.unwrap_or_else(|| panic!("seed {seed}: no scene with {}", POPS[k])));
    }

    const CASES: [&str; 4] = ["crossing", "other", "nobody", "none"];
    let mut results: [Option<ViewScene>; 4] = [None, None, None, None];
    'seeds: for s in seed..seed + 500 {
        for player in crate::autoplay::ALL {
            let (mut c, mut look, mut talk) = play_watched(s, player, |_, _, _| {});
            let k = match fix_line(c.real()) {
                FixLine::Crossing(_) => 0,
                FixLine::Other(_) => 1,
                FixLine::Nobody(_) => 2,
                FixLine::NoFall => 3,
            };
            if results[k].is_none() {
                c.frame(1.5, &[]);
                look.frame(1.5, &c);
                talk.frame(&look, &c);
                results[k] = Some(scene(format!("result_{}", CASES[k]), &c, &look, &talk));
            }
            if results.iter().all(Option::is_some) {
                break 'seeds;
            }
        }
    }
    for (k, s) in results.into_iter().enumerate() {
        all.push(s.unwrap_or_else(|| panic!("seeds {seed}..: no result case {}", CASES[k])));
    }
    all
}

/// The seeds in which the moment of G24 2.2 is looked for (G27 2.3).
pub const RING_MOMENT_SEEDS: std::ops::RangeInclusive<u64> = 1..=1000;
/// The name of the scene of that moment.
pub const RING_MOMENT_NAME: &str = "over_ring_moment";

/// G27 2.3: the moment that G24 2.2 asks for, a match that has just ended less than 36 ticks
/// after a blocked big hit, from the smallest seed of `RING_MOMENT_SEEDS` whose match with
/// Planner has it: the seed and the scene at the end of that match. None when no seed has it.
pub fn ring_moment() -> Option<(u64, super::view::ViewScene)> {
    RING_MOMENT_SEEDS.into_iter().find_map(|seed| {
        let (c, look, talk) = play_watched(seed, crate::Autoplayer::Planner, |_, _, _| {});
        ring_ticks(&look).map(|_| (seed, super::view::ViewScene { name: RING_MOMENT_NAME.to_string(), control: c, look, talk }))
    })
}

/// The number of steps after the step before SMALL first falls in front that G34 2.4 draws.
pub const DOWN_SCENE_STEPS: usize = 12;

/// G34 2.4, the new pictures: in the match on `seed` in which nobody presses after the start
/// (Idle), the step before SMALL first falls in front and the `DOWN_SCENE_STEPS` steps after
/// it, 13 steps in a row (`small_falls_in_front_00` to `_12`); and in the match of SlowMash on
/// `seed`, the middle step of the longest time with both units down (`both_down_slowmash`; the
/// earlier of the two middle steps of an even time).
pub fn down_scenes(seed: u64) -> Vec<super::view::ViewScene> {
    use super::view::ViewScene;
    let scene = |name: String, c: &Control, look: &Look, talk: &Talk| ViewScene { name, control: c.clone(), look: look.clone(), talk: talk.clone() };
    let mut out: Vec<ViewScene> = Vec::new();
    let mut before: Option<ViewScene> = None;
    play_watched(seed, crate::Autoplayer::Idle, |c, look, talk| {
        let m = c.real();
        if out.len() > DOWN_SCENE_STEPS || m.phase() != Phase::Walking {
            return;
        }
        if out.is_empty() {
            let prev = before.as_ref().map(|s| s.control.real());
            if prev.is_some_and(|p| p.front() == Unit::Small && p.stands(Unit::Small)) && !m.stands(Unit::Small) {
                let mut first = before.take().expect("the step before");
                first.name = "small_falls_in_front_00".to_string();
                out.push(first);
            } else {
                before = Some(scene(String::new(), c, look, talk));
                return;
            }
        }
        out.push(scene(format!("small_falls_in_front_{:02}", out.len()), c, look, talk));
    });
    assert_eq!(out.len(), DOWN_SCENE_STEPS + 1, "seed {seed}: SMALL falls in front in the match of Idle");

    // The longest time with both units down in the match of SlowMash, then its middle step.
    let both_down = |m: &Match| m.phase() == Phase::Walking && m.down_time(Unit::Big) > 0 && m.down_time(Unit::Small) > 0;
    let (mut run, mut longest): (Option<(u32, u32)>, Option<(u32, u32)>) = (None, None);
    play_watched(seed, crate::Autoplayer::SlowMash, |c, _, _| {
        let m = c.real();
        if both_down(m) {
            let r = run.map_or((m.clock(), m.clock()), |(a, _)| (a, m.clock()));
            run = Some(r);
            if longest.is_none_or(|(a, b)| r.1 - r.0 > b - a) {
                longest = Some(r);
            }
        } else {
            run = None;
        }
    });
    let (a, b) = longest.unwrap_or_else(|| panic!("seed {seed}: both units are down at a step of the match of SlowMash"));
    let middle = a + (b - a) / 2;
    let mut found = None;
    play_watched(seed, crate::Autoplayer::SlowMash, |c, look, talk| {
        if found.is_none() && c.real().phase() == Phase::Walking && c.real().clock() == middle {
            found = Some(scene("both_down_slowmash".to_string(), c, look, talk));
        }
    });
    out.push(found.expect("the middle step"));
    out
}

/// The keys of the result lines and of the start band, as parts of the overlap check.
const RESULT_KEYS: [&str; 7] = ["res_title", "res_distance", "fall_line", "fall_rest", "next_line", "res_again", "res_enter_name"];
const START_KEYS: [&str; 3] = ["start_1", "start_2", "start_line"];

fn label_parts(p: &Pictures, keys: &[&str], layout: &Layout) -> Vec<PagePart> {
    p.items
        .iter()
        .filter_map(|i| match (&i.what, &i.draw) {
            (What::Word(k), Draw::Label(l)) if keys.contains(k) => l.glyph_box(layout).map(|b| PagePart { name: k.to_string(), area: b, inner: Vec::new() }),
            _ => None,
        })
        .collect()
}

/// What the page shows in a frame (G10b): the screen of G10a with, on the first result screen
/// of the visit, `res_enter_name` in place of `res_again`; the BEST 3 box on the result screen;
/// the name line on the start band; and the name keypad over everything while it is open.
/// Also the parts of the overlap check of check 9: the keypad, or the name line with the words
/// of the start band, or the BEST 3 box with the result lines.
pub fn page_screen<S: Store>(page: &Page<S>, look: &Look, talk: &Talk, art: &Art, layout: &Layout, w: &Words) -> (Pictures, Vec<PagePart>) {
    let c = page.control();
    let m = c.real();
    let mut p = screen(c, look, talk, art, layout, w);
    let mut parts = Vec::new();
    if c.preview().is_none() && m.phase() == Phase::Over {
        if page.name().is_none() {
            for item in &mut p.items {
                if let (What::Word("res_again"), Draw::Label(l)) = (item.what, &item.draw) {
                    let text = w.text("res_enter_name", &[("seed", Value::Whole(c.seed() as i64))]);
                    let l = Label::centred(layout, "res_enter_name", text, AGAIN_SIZE, SCREEN_W / 2.0, l.baseline, l.colour);
                    *item = Picture { what: What::Word("res_enter_name"), draw: Draw::Label(l) };
                }
            }
        }
        let ticks = (c.over_seconds() * 60.0) as u64;
        let layer = best3(page.board(), page.mine(), c.seed(), ticks, w, layout);
        parts.extend(label_parts(&p, &RESULT_KEYS, layout));
        p.items.extend(layer.items);
        parts.extend(layer.parts);
    }
    if let (true, Some(name)) = (page.name_line_shown(), page.name()) {
        let layer = name_line(name, w, layout);
        parts.extend(label_parts(&p, &START_KEYS, layout));
        p.items.extend(layer.items);
        parts.extend(layer.parts);
    }
    if let Some(k) = page.keypad() {
        // G35 2.2: while the keypad lies over the result screen, the lines that say what went
        // wrong and what to do and the last line are not drawn, so none shows behind it.
        p.items.retain(|i| !matches!(i.what, What::Word(key) if UNDER_KEYPAD_HIDDEN.contains(&key)));
        let distance = (page.keypad_from() == Some(KeypadFrom::Result)).then(|| page.mine().map_or(m.distance(), |r| r.mm));
        let layer = keypad_layer(k, distance, w, layout);
        p.items.extend(layer.items);
        // The keypad covers the whole screen: its own parts are checked.
        parts = layer.parts;
    }
    if page.games_button_shown() {
        // The GAMES button of G11, over everything else.
        let layer = games_button(page.games_button_pressed(), w, layout);
        p.items.extend(layer.items);
        parts.extend(layer.parts);
    }
    (p, parts)
}

/// Check 7 of G11: every text of a screen whose box lies under the GAMES button. Each line of
/// words is measured by the box of its glyphs, each number by `bounds`; the button's own word
/// is left out. Touching edges do not count.
pub fn under_games_button(p: &Pictures, layout: &Layout) -> Vec<String> {
    let mut out = Vec::new();
    for item in &p.items {
        let (name, b) = match &item.draw {
            Draw::Label(l) if l.key == "btn_games" => continue,
            Draw::Label(l) => (format!("{} {:?}", l.key, l.text), l.glyph_box(layout)),
            Draw::Shape(s @ Shape::Text { text, .. }) => (format!("number {text:?}"), super::bounds(layout, s)),
            _ => continue,
        };
        if let Some(b) = b {
            if super::scores::overlap(b, BUTTON) {
                out.push(format!("{name} {b:?} lies under the GAMES button {BUTTON:?} (x, y, w, h)"));
            }
        }
    }
    out
}

/// A scene of the picture check of G10b: the page, the look and the pop-up words as they are
/// then.
#[derive(Clone, Debug)]
pub struct PageScene {
    pub name: String,
    pub page: Page<MapStore>,
    pub look: Look,
    pub talk: Talk,
}

/// The browser time of the scenes: a fixed start, one frame after another.
const SCENE_MS: u64 = 1_800_000_000_000;

struct Run {
    page: Page<MapStore>,
    look: Look,
    talk: Talk,
    frames: u64,
}

impl Run {
    fn new(seed: u64, store: MapStore) -> Run {
        Run { page: Page::new(seed, store), look: Look::new(), talk: Talk::new(), frames: 0 }
    }

    /// A page of the booth set (G11), on a store in memory.
    fn with_booth(seed: u64, store: MapStore) -> Run {
        Run { page: Page::with_booth(seed, store), look: Look::new(), talk: Talk::new(), frames: 0 }
    }

    /// One frame of 1/60 s at 960 x 540.
    fn frame(&mut self, input: &PageInput) {
        let ms = SCENE_MS + self.frames * 1000 / 60;
        if let Some((seconds, _)) = self.page.frame(1.0 / 60.0, SCREEN_W, SCREEN_H, input, ms) {
            self.look.frame(seconds, self.page.control());
            self.talk.frame(&self.look, self.page.control());
        }
        self.frames += 1;
    }

    fn idle(&mut self, frames: u32) {
        for _ in 0..frames {
            self.frame(&PageInput::default());
        }
    }

    fn press(&mut self) {
        self.frame(&PageInput { presses: vec![Press::Pointer], ..PageInput::default() });
    }

    fn key(&mut self, key: Physical) {
        self.frame(&PageInput { keys: vec![KeyIn::plain(key)], ..PageInput::default() });
    }

    /// One match played by the Planner, from the start band or the preview to Over.
    fn play(&mut self) {
        while self.page.control().real().phase() != Phase::Over {
            let m = self.page.control().real();
            let press = match m.phase() {
                Phase::Ready => true,
                Phase::Walking => crate::Autoplayer::Planner.presses(m),
                Phase::Over => false,
            };
            if press {
                self.press();
            } else {
                self.idle(1);
            }
        }
    }

    fn scene(&self, name: &str) -> PageScene {
        PageScene { name: name.to_string(), page: self.page.clone(), look: self.look.clone(), talk: self.talk.clone() }
    }
}

/// The scenes of G10b check 9, after a match of `seed` played by the Planner: the first result
/// screen with no other row, the keypad empty, after a refused OK and with 8 letters `W`, the
/// result screen with the name, the start band with the name line, and the result screen with
/// 1 other row (this match in rank 1) and with 3 other rows (this match in rank 1 and in rank
/// 4). Each result screen 1.5 s after the match ended; the keypad 1 s after it opened.
pub fn page_scenes(seed: u64) -> Vec<PageScene> {
    let mut out = Vec::new();
    let mut run = Run::new(seed, MapStore::new());
    run.play();
    let mm = run.page.control().real().distance();
    run.idle(90);
    out.push(run.scene("result_0_other_rows"));
    run.press();
    run.idle(60);
    out.push(run.scene("keypad_empty"));
    run.key(Physical::Accept);
    run.idle(5);
    out.push(run.scene("keypad_refused_ok"));
    for _ in 0..9 {
        run.key(Physical::Char('W'));
    }
    run.idle(5);
    out.push(run.scene("keypad_8_letters_w"));
    run.key(Physical::Accept);
    run.idle(90);
    out.push(run.scene("result_with_name"));
    run.press();
    run.idle(5);
    out.push(run.scene("start_band_name_line"));

    // Other rows of the same seed, and one of another seed that is left out.
    let others = |below: bool, n: usize| {
        let mut store = MapStore::new();
        let names = ["ACE", "BOLT7", "CRANE"];
        let rows: Vec<Row> = (0..n)
            .map(|i| {
                let d = 1000 * (i as u64 + 1);
                Row { name: names[i].to_string(), mm: if below { mm.saturating_sub(d) } else { mm + d }, seed, ms: SCENE_MS - 1000 + i as u64 }
            })
            .chain(std::iter::once(Row { name: "OTHER".to_string(), mm: mm + 9000, seed: seed + 1, ms: SCENE_MS - 10 }))
            .collect();
        store.put(KEY, &format(&rows));
        store
    };
    for (name, below, n) in [("result_1_other_row_rank_1", true, 1), ("result_3_other_rows_rank_1", true, 3), ("result_3_other_rows_rank_4", false, 3)] {
        let mut run = Run::new(seed, others(below, n));
        run.play();
        run.idle(90);
        out.push(run.scene(name));
    }
    out
}

/// The scenes of G35 check 3 and (j), after a match of `seed` played by the Planner with eleven
/// rows of the same seed that went further in the store, so that this match is in rank 12: the
/// first result screen 1.5 s after the match ended (`res_enter_name`, `board_mine` without a
/// name), the keypad over it with the name of eight W, and the result screen 1, 80 and 90
/// frames after OK (the last with `board_mine` under that name and with `res_again`).
pub fn g35_scenes(seed: u64) -> Vec<PageScene> {
    g35_scenes_named(seed, "WWWWWWWW", None)
}

/// The scenes of `g35_scenes` with `name` typed on the keypad in place of the eight W, and with
/// `others`, when given, as the name of each of the eleven other rows in place of ROW1 to ROW11
/// (G35 check 3 puts the name that reaches lowest in `board_mine` and in the rows over it).
pub fn g35_scenes_named(seed: u64, name: &str, others: Option<&str>) -> Vec<PageScene> {
    let mut first = Run::new(seed, MapStore::new());
    first.play();
    let mm = first.page.control().real().distance();
    let mut store = MapStore::new();
    let row_name = |i: u64| others.map_or_else(|| format!("ROW{}", i + 1), str::to_string);
    let rows: Vec<Row> = (0..11u64).map(|i| Row { name: row_name(i), mm: mm + 1000 * (i + 1), seed, ms: SCENE_MS - 2000 + i }).collect();
    store.put(KEY, &format(&rows));
    let mut run = Run::new(seed, store);
    run.play();
    run.idle(90);
    let mut out = vec![run.scene("g35_rank_12_enter_name")];
    run.press();
    run.idle(60);
    for c in name.chars() {
        run.key(Physical::Char(c));
    }
    run.idle(5);
    out.push(run.scene("g35_rank_12_keypad"));
    run.key(Physical::Accept);
    run.idle(1);
    out.push(run.scene("g35_rank_12_after_ok_1"));
    run.idle(79);
    out.push(run.scene("g35_rank_12_after_ok_80"));
    run.idle(10);
    out.push(run.scene("g35_rank_12_after_ok_90"));
    out
}

/// The scenes of G11 check 7, on pages of the booth set with a store in memory (no name of a
/// browser): the preview 1 s after the page opened, the first result screen 1.5 s after a
/// match of `seed` played by the Planner, the result screen with the name `ANNA`, the start band
/// with the name line, and the result screen with 3 other rows (this match in rank 4). The
/// GAMES button shows in each.
pub fn games_scenes(seed: u64) -> Vec<PageScene> {
    let mut out = Vec::new();
    let mut run = Run::with_booth(seed, MapStore::new());
    run.idle(60);
    out.push(run.scene("games_preview"));
    run.play();
    let mm = run.page.control().real().distance();
    run.idle(90);
    out.push(run.scene("games_result_first"));
    run.press();
    run.idle(31);
    for c in ['A', 'N', 'N', 'A'] {
        run.key(Physical::Char(c));
    }
    run.key(Physical::Accept);
    run.idle(90);
    out.push(run.scene("games_result_with_name"));
    run.press();
    run.idle(5);
    out.push(run.scene("games_start_band"));
    let mut store = MapStore::new();
    let rows: Vec<Row> = ["ACE", "BOLT7", "CRANE"]
        .iter()
        .enumerate()
        .map(|(i, n)| Row { name: n.to_string(), mm: mm + 1000 * (i as u64 + 1), seed, ms: SCENE_MS - 1000 + i as u64 })
        .collect();
    store.put(KEY, &format(&rows));
    let mut run = Run::with_booth(seed, store);
    run.play();
    run.idle(90);
    out.push(run.scene("games_result_3_other_rows_rank_4"));
    out
}
