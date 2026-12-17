//! The screens of docs/spec/G10a_frontline_swap_words_sound.md, sections 4 to 6: the words of
//! the preview, the start band, the words of a match with its pop-up words and the sign of a
//! blocked big hit, and the result screen, laid over the picture board of G9. A pure part: the
//! window draws what `screen` returns.

use glyph_sheet::Layout;

use super::keypad::{keypad_layer, name_line, KeyIn, Physical};
use super::scores::{best3, format, MapStore, Part as PagePart, Row, Store, KEY};
use super::view::{picture_board, Art, Draw, Look, Picture, Pictures, What, TAG_SIZE, TAG_TEXT};
use super::words::{metres, up, width_at, word_step, Label, Lang, Value, Words};
use super::{at, block_size, down_size, mark_kind, px, unit_colour, MarkKind, Part, Rgba, Shape, View, GROUND_Y, LIGHT_GREY, RED, SCREEN_H, SCREEN_W, WHITE};
use crate::control::booth::{games_button, BUTTON};
use crate::control::{Control, KeypadFrom, Page, PageInput, Press};
use crate::{fix_line, Event, FixLine, Match, Phase, Unit};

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

/// The base lines of the result screen: title, distance, fall line, next line, counts, again.
pub fn result_baselines(lang: Lang) -> [f64; 6] {
    match lang {
        Lang::English => [52.0, 165.0, 336.0, 364.0, 394.0, 462.0],
        Lang::Korean => [52.0, 165.0, 350.0, 378.0, 406.0, 462.0],
    }
}

/// The lines of the result screen, top to bottom; `res_again` only once a press counts.
pub fn result_lines(m: &Match, seed: u64, again: bool, w: &Words, layout: &Layout) -> Vec<Label> {
    let [title, distance, fall_y, next_y, counts_y, again_y] = result_baselines(w.lang);
    let (fall, next) = fix_texts(&fix_line(m), w);
    let k = m.counts();
    let c = |key, text, size, y, colour| Label::centred(layout, key, text, size, SCREEN_W / 2.0, y, colour);
    let mut lines = vec![
        c("res_title", w.text("res_title", &[]), 30.0, title, LIGHT_GREY),
        c("res_distance", w.text("res_distance", &[("m", metres(m.distance()))]), 135.0, distance, WHITE),
        c("fall_line", fall, 24.0, fall_y, YELLOW),
        c("next_line", next, 24.0, next_y, WHITE),
        c(
            "res_counts",
            w.text(
                "res_counts",
                &[
                    ("swaps", Value::Whole(i64::from(k.swaps))),
                    ("wasted", Value::Whole(i64::from(k.wasted))),
                    ("blocked", Value::Whole(i64::from(k.blocked))),
                ],
            ),
            20.0,
            counts_y,
            GREY,
        ),
    ];
    if again {
        lines.push(c("res_again", w.text("res_again", &[("seed", Value::Whole(seed as i64))]), 28.0, again_y, YELLOW));
    }
    lines
}

/// The preview tag: its box (x, y, w, h).
pub fn preview_tag_box(w: &Words, layout: &Layout) -> (f64, f64, f64, f64) {
    let text = w.text("tag_preview", &[]);
    let tw = width_at(layout, word_step("tag_preview", 30.0, &text), &text, 30.0);
    (18.0, 18.0, tw + 32.0, 48.0)
}

/// The sign's box (x, y, w, h) for a text width: centred, top at y 118; in the preview top at
/// y 34 and moved right so that 16 px stay free between it and the tag.
pub fn sign_box(text_w: f64, preview_tag: Option<(f64, f64, f64, f64)>) -> (f64, f64, f64, f64) {
    let w = text_w + 48.0;
    let centred = SCREEN_W / 2.0 - w / 2.0;
    match preview_tag {
        Some((tx, _, tw, _)) => (centred.max(tx + tw + 16.0), 34.0, w, 104.0),
        None => (centred, 118.0, w, 104.0),
    }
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

    // The swap button's words.
    ink.centred("btn_swap", w.text("btn_swap", &[]), if korean { 38.0 } else { 30.0 }, 798.0, 492.0, WHITE);
    ink.centred("btn_hint", w.text("btn_hint", &[]), 16.0, 836.0, 518.0, PALE_BLUE);

    // WILL FALL over the front column, while G8 marks that the next hit fells the front unit.
    let front = m.front();
    if let (Some(hit), true, false) = (m.hits_in_view().first(), m.stands(front), m.phase() == Phase::Over) {
        if mark_kind(m.hp(front), hit.size.damage()) == MarkKind::Falls {
            let column_left = v.places.x(front) - block_size(front).0 / 2.0 - 40.0;
            let top = GROUND_Y - px(front.full_hp());
            ink.left("will_fall", w.text("will_fall", &[]), 20.0, column_left - 10.0, top - 26.0, RED);
        }
    }
    // DOWN over the column of a unit that is down: seconds left, the next whole number up.
    for unit in Unit::BOTH {
        let left = m.down_time(unit);
        if left > 0 {
            let x = v.places.x(unit) - down_size(unit).0 / 2.0 - 26.0;
            let top = GROUND_Y - px(unit.full_hp());
            let secs = Value::Whole(i64::from(left.div_ceil(60)));
            ink.left("unit_down", w.text("unit_down", &[("secs", secs)]), 22.0, x, top - 28.0, RED);
        }
    }

    let tag = preview.then(|| preview_tag_box(w, layout));
    if let Some((tx, ty, tw, th)) = tag {
        // 4.1 The preview: frame, tag and band.
        ink.shape("preview_frame", Shape::Edge { x: 6.0, y: 6.0, w: SCREEN_W - 12.0, h: SCREEN_H - 12.0, thickness: 4.0, colour: at(YELLOW, 0.75) });
        ink.shape("tag_preview", Shape::Rect { x: tx, y: ty, w: tw, h: th, colour: at(BLACK, 0.65) });
        ink.left("tag_preview", w.text("tag_preview", &[]), 30.0, 34.0, 54.0, YELLOW);
        ink.shape("band_start", Shape::Rect { x: 0.0, y: 172.0, w: SCREEN_W, h: 66.0, colour: at(BLACK, 0.60) });
        ink.centred("band_start", w.text("band_start", &[]), 44.0, SCREEN_W / 2.0, 222.0, YELLOW);
    } else {
        match m.phase() {
            Phase::Ready => {
                // 4.2 The start band over the still board of the real match.
                ink.shape("start_band", Shape::Rect { x: 0.0, y: 70.0, w: SCREEN_W, h: 220.0, colour: at(BLACK, 0.60) });
                ink.centred("start_1", w.text("start_1", &[]), if korean { 38.0 } else { 34.0 }, SCREEN_W / 2.0, 120.0, WHITE);
                ink.centred("start_2", w.text("start_2", &[]), 28.0, SCREEN_W / 2.0, 160.0, LIGHT_GREY);
                ink.centred("start_line", w.text("start_line", &[]), 26.0, SCREEN_W / 2.0, 200.0, YELLOW);
            }
            Phase::Walking | Phase::Over => {
                if m.phase() == Phase::Walking {
                    let count = Value::Whole(i64::from(m.counts().wasted));
                    ink.left("hud_wasted", w.text("hud_wasted", &[("count", count)]), 28.0, 24.0, 522.0, WASTED_ORANGE);
                }
                if let Some(a) = talk.wasted_shown() {
                    ink.left("pop_wasted", w.text("pop_wasted", &[]), 34.0, 24.0, 484.0, at(POP_ORANGE, a));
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

    // The sign of a blocked big hit, over the pop-up words.
    if let Some((unit, a)) = sign_of(look) {
        let text = w.text("sign_took", &[("unit", Value::Text(w.unit(unit)))]);
        let tw = width_at(layout, word_step("sign_took", 84.0, &text), &text, 84.0);
        let (x, y, bw, bh) = sign_box(tw, tag);
        ink.shape("sign_took", Shape::Rect { x, y, w: bw, h: bh, colour: at(BLACK, 0.75 * a) });
        ink.shape("sign_took", Shape::Edge { x, y, w: bw, h: bh, thickness: 6.0, colour: at(SIGN_YELLOW, a) });
        ink.centred("sign_took", text, 84.0, x + bw / 2.0, y + 80.0, at(SIGN_YELLOW, a));
    }

    // 6. The result screen.
    if !preview && m.phase() == Phase::Over {
        ink.shape("result_layer", Shape::Rect { x: 0.0, y: 0.0, w: SCREEN_W, h: SCREEN_H, colour: at(RESULT_LAYER, 0.92) });
        for l in result_lines(m, c.seed(), c.replay_ready(), w, layout) {
            ink.label(l);
        }
    }
    ink.p
}

/// The loading screen: `loading` centred, 28 px, grey.
pub fn loading_label(w: &Words, layout: &Layout) -> Label {
    Label::centred(layout, "loading", w.text("loading", &[]), 28.0, SCREEN_W / 2.0, SCREEN_H / 2.0 + 10.0, GREY)
}

/// The result lines of a screen that touch each other (boxes of their glyphs meet or overlap).
pub fn touching_result_lines(layout: &Layout, p: &Pictures) -> Vec<(&'static str, &'static str)> {
    const KEYS: [&str; 7] = ["res_title", "res_distance", "fall_line", "next_line", "res_counts", "res_again", "res_enter_name"];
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

/// The keys of the result lines and of the start band, as parts of the overlap check.
const RESULT_KEYS: [&str; 7] = ["res_title", "res_distance", "fall_line", "next_line", "res_counts", "res_again", "res_enter_name"];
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
                    let l = Label::centred(layout, "res_enter_name", text, 28.0, SCREEN_W / 2.0, l.baseline, l.colour);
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
