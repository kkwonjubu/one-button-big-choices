//! The screens of G5 around one match: the preview start screen (4.1), the start box (4.2),
//! the words of a match (section 5) and the result screen (section 6). `Game` moves on by
//! fixed ticks; `frame` describes what one frame shows. Both are pure: the renderer only
//! draws a `Frame`, so every text box can be checked without a window.

use crate::font::{fit_size, text_box, Align, FontMetrics};
use crate::lines::{best_line, fix_line, tenths, BestLine, FixLine};
use crate::plan::Plan;
use crate::rules::{Event, Match, Phase};
use crate::sheet::P2;
use crate::sound::{sounds, Cue};
use crate::view::{coin_centres, layout, view_state, Stage, TimeColour, ViewState, SCREEN_H, SCREEN_W};
use crate::words::{Value, Words};
use crate::LOST_TICKS;

/// The preview seed: the first seed from 1 to 1000 whose first sortie has approach ticks
/// between 122 and 140 (G5 section 4.1). Found by `find_preview_seed`; a test keeps it fixed.
pub const PREVIEW_SEED: u64 = 1;
/// The range of approach ticks a preview seed needs.
pub const PREVIEW_APPROACH: (u32, u32) = (122, 140);
/// The preview starts in Camp this many ticks before the hunter's arrival.
pub const PREVIEW_LEAD: u32 = 110;
/// It presses this many ticks before the arrival (30 + 8).
pub const PREVIEW_PRESS_BEFORE: u32 = 38;
/// After the press the preview rules and picture pause this long (0.6 s).
pub const PREVIEW_PAUSE: u32 = 36;
/// It starts again when its rules have run this far into the next sortie (0.5 s).
pub const PREVIEW_RESTART_INTO: u32 = 30;
/// The press dot appears this many ticks before the preview press.
pub const PRESS_DOT_LEAD: u32 = 24;
/// A press on the result screen counts only from this many ticks after the match ended.
pub const RESULT_PRESS_DELAY: u32 = 60;
/// At most this many pop-up words show at once.
pub const POP_LIMIT: usize = 4;
/// Result-screen lines wider than this shrink to fit.
pub const RESULT_MAX_WIDTH: f64 = 840.0;
/// A text "centred at y" has its base line this many sizes below y (the middle of capitals).
pub const CAP_CENTRE: f64 = 0.36;

/// Find the preview seed by its rule; `None` if no seed in 1..=1000 fits.
pub fn find_preview_seed() -> Option<u64> {
    (1..=1000).find(|&s| {
        let a = Plan::new(s, 1).approach;
        (PREVIEW_APPROACH.0..=PREVIEW_APPROACH.1).contains(&a)
    })
}

/// The preview match: a second rules instance with its own seed. It never touches the real
/// match and makes no sound.
#[derive(Clone, Debug)]
pub struct Preview {
    start: Match,
    m: Match,
    /// Preview rules ticks since the loop began; it does not run during the pause.
    clock: u32,
    /// Ticks of pause left.
    pause: u32,
    /// Ticks since the preview press (the pause counts), while the press dot shows.
    since_press: Option<u32>,
    /// Loops finished.
    loops: u32,
}

impl Default for Preview {
    fn default() -> Self {
        Self::new()
    }
}

impl Preview {
    /// The preview at the start of its loop: in Camp of its first sortie, PREVIEW_LEAD ticks
    /// before the hunter's arrival.
    pub fn new() -> Preview {
        let mut m = Match::new(PREVIEW_SEED);
        m.step(true);
        let arrival = Plan::new(PREVIEW_SEED, 1).arrival;
        while !(m.phase() == Phase::Camp && m.camp_timer() + PREVIEW_LEAD == arrival) {
            m.step(false);
        }
        Preview {
            start: m.clone(),
            m,
            clock: 0,
            pause: 0,
            since_press: None,
            loops: 0,
        }
    }

    /// The preview rules clock at which it presses.
    pub const fn press_at() -> u32 {
        PREVIEW_LEAD - PREVIEW_PRESS_BEFORE
    }

    /// One tick of the start screen.
    pub fn tick(&mut self) {
        if self.pause > 0 {
            self.pause -= 1;
            self.since_press = self.since_press.map(|s| s + 1);
            return;
        }
        let press = self.clock == Self::press_at();
        self.m.step(press);
        self.clock += 1;
        if press {
            self.pause = PREVIEW_PAUSE;
            self.since_press = Some(0);
        } else if let Some(s) = self.since_press {
            self.since_press = Some(s + 1);
        }
        if self.m.sortie() == 2
            && self.m.phase() == Phase::Outbound
            && self.m.phase_timer() >= PREVIEW_RESTART_INTO
        {
            self.m = self.start.clone();
            self.clock = 0;
            self.since_press = None;
            self.loops += 1;
        }
    }

    pub fn rules(&self) -> &Match {
        &self.m
    }

    pub fn clock(&self) -> u32 {
        self.clock
    }

    pub fn paused(&self) -> bool {
        self.pause > 0
    }

    pub fn loops(&self) -> u32 {
        self.loops
    }

    /// The press dot (G5 section 4.1), if it shows.
    pub fn press_dot(&self) -> Option<PressDot> {
        let (bx, by, bw, _) = layout::BANK;
        let mid = P2::new(bx + bw / 2.0, by);
        let end = P2::new(mid.x, mid.y - 6.0);
        if let Some(s) = self.since_press {
            if s >= PREVIEW_PAUSE {
                return None;
            }
            let u = f64::from(s) / f64::from(PREVIEW_PAUSE);
            return Some(PressDot {
                at: end,
                radius: 10.0,
                alpha: 1.0,
                ring: Some((20.0 + 60.0 * u, 1.0 - u)),
            });
        }
        let first = Self::press_at() - PRESS_DOT_LEAD;
        if self.clock < first || self.clock >= Self::press_at() {
            return None;
        }
        let u = f64::from(self.clock - first) / f64::from(PRESS_DOT_LEAD);
        let start = P2::new(mid.x + 70.0, mid.y - 60.0);
        Some(PressDot {
            at: P2::new(start.x + (end.x - start.x) * u, start.y + (end.y - start.y) * u),
            radius: 14.0,
            alpha: u,
            ring: None,
        })
    }
}

/// The finger mark of the preview.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PressDot {
    pub at: P2,
    pub radius: f64,
    pub alpha: f64,
    /// The cyan ring after the press: radius and alpha.
    pub ring: Option<(f64, f64)>,
}

/// The pop-up words of a match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopKind {
    Kept,
    Lost,
    Wasted,
}

impl PopKind {
    pub fn key(self) -> &'static str {
        match self {
            PopKind::Kept => "pop_kept",
            PopKind::Lost => "pop_lost",
            PopKind::Wasted => "pop_wasted",
        }
    }

    /// How long the word shows, in ticks.
    pub fn lasts(self) -> u32 {
        match self {
            PopKind::Kept => 72,
            PopKind::Lost => 96,
            PopKind::Wasted => 36,
        }
    }

    pub fn colour(self) -> Rgba {
        match self {
            PopKind::Kept => GREEN,
            PopKind::Lost => RED,
            // Light grey (G6 section 10.1).
            PopKind::Wasted => LIGHT_GREY,
        }
    }
}

/// One pop-up word on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pop {
    pub kind: PopKind,
    pub gold: u32,
    /// Ticks since it came.
    pub age: u32,
}

/// The red flash of a reached scout lasts this many ticks (0.5 s), from 35%.
pub const RED_FLASH_TICKS: u32 = 30;

/// The game around the real match.
#[derive(Clone, Debug)]
pub struct Game {
    seed: u64,
    real: Match,
    preview: Option<Preview>,
    finished: u32,
    best: Vec<(u64, u32)>,
    best_before: Option<u32>,
    pops: Vec<Pop>,
    since_reached: Option<u32>,
    over_ticks: u32,
}

impl Game {
    /// A freshly opened game: the preview start screen with the real match in Ready.
    pub fn new(seed: u64) -> Game {
        Game {
            seed,
            real: Match::new(seed),
            preview: Some(Preview::new()),
            finished: 0,
            best: Vec::new(),
            best_before: None,
            pops: Vec::new(),
            since_reached: None,
            over_ticks: 0,
        }
    }

    pub fn real(&self) -> &Match {
        &self.real
    }

    pub fn preview(&self) -> Option<&Preview> {
        self.preview.as_ref()
    }

    pub fn pops(&self) -> &[Pop] {
        &self.pops
    }

    pub fn finished(&self) -> u32 {
        self.finished
    }

    /// Ticks since the match ended (0 while it runs).
    pub fn over_ticks(&self) -> u32 {
        self.over_ticks
    }

    /// The seed of this game's matches.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The best earlier score for this seed, as shown on the result screen.
    pub fn best_before(&self) -> Option<u32> {
        self.best_before
    }

    fn best_of(&self, seed: u64) -> Option<u32> {
        self.best.iter().find(|(s, _)| *s == seed).map(|(_, b)| *b)
    }

    /// One fixed tick. `pressed` is the one button. Returns the sounds of the real match.
    pub fn tick(&mut self, pressed: bool, stage: &Stage) -> Vec<Cue> {
        for p in &mut self.pops {
            p.age += 1;
        }
        self.pops.retain(|p| p.age < p.kind.lasts());
        self.since_reached = self.since_reached.map(|t| t + 1).filter(|t| *t < RED_FLASH_TICKS);

        match self.real.phase() {
            Phase::Ready => {
                if let Some(p) = &mut self.preview {
                    p.tick();
                }
                if pressed {
                    // The G2 start press; until it comes the real match is not stepped.
                    self.preview = None;
                    self.real.step(true);
                }
                Vec::new()
            }
            Phase::Over => {
                self.over_ticks += 1;
                if pressed && self.over_ticks >= RESULT_PRESS_DELAY {
                    self.real = Match::new(self.seed);
                    self.over_ticks = 0;
                }
                Vec::new()
            }
            _ => {
                let before = self.real.clone();
                self.real.step(pressed);
                let cues = sounds(&before, &self.real, stage);
                for (_, e) in &self.real.events()[before.events().len()..] {
                    let pop = match *e {
                        Event::Kept { gold, .. } => Some((PopKind::Kept, gold)),
                        Event::Reached { gold, .. } => {
                            self.since_reached = Some(0);
                            Some((PopKind::Lost, gold))
                        }
                        Event::WastedPress => Some((PopKind::Wasted, 0)),
                        Event::Expired { .. } | Event::MatchOver => None,
                    };
                    if let Some((kind, gold)) = pop {
                        self.pops.push(Pop { kind, gold, age: 0 });
                        if self.pops.len() > POP_LIMIT {
                            self.pops.remove(0);
                        }
                    }
                }
                if self.real.is_over() {
                    self.pops.clear();
                    self.since_reached = None;
                    self.finished += 1;
                    self.best_before = self.best_of(self.seed);
                    let score = self.real.score();
                    match self.best.iter_mut().find(|(s, _)| *s == self.seed) {
                        Some((_, b)) => *b = (*b).max(score),
                        None => self.best.push((self.seed, score)),
                    }
                    self.over_ticks = 0;
                }
                cues
            }
        }
    }
}

/// A colour as red, green, blue, alpha in 0..1.
pub type Rgba = [f32; 4];

pub const WHITE: Rgba = [1.0, 1.0, 1.0, 1.0];
pub const GREY: Rgba = [0.66, 0.69, 0.72, 1.0];
pub const LIGHT_GREY: Rgba = [0.84, 0.86, 0.88, 1.0];
pub const YELLOW: Rgba = [1.0, 0.9, 0.25, 1.0];
pub const GOLD: Rgba = [1.0, 0.8, 0.28, 1.0];
pub const GREEN: Rgba = [0.42, 0.95, 0.48, 1.0];
pub const RED: Rgba = [1.0, 0.3, 0.25, 1.0];
pub const LIGHT_RED: Rgba = [1.0, 0.62, 0.58, 1.0];
pub const SKY_BLUE: Rgba = [0.55, 0.82, 1.0, 1.0];
pub const TIME_NORMAL: Rgba = [0.92, 0.96, 1.0, 1.0];
pub const TIME_ORANGE: Rgba = [1.0, 0.6, 0.15, 1.0];

/// One text to draw.
#[derive(Clone, Debug, PartialEq)]
pub struct TextItem {
    /// The word key it comes from, or a short name for numbers.
    pub key: &'static str,
    pub text: String,
    pub size: f64,
    pub colour: Rgba,
    pub x: f64,
    pub baseline: f64,
    pub align: Align,
}

impl TextItem {
    /// The box of the text, by the font's advances and line box.
    pub fn bounds(&self, fm: &FontMetrics) -> (f64, f64, f64, f64) {
        text_box(fm, &self.text, self.size, self.x, self.baseline, self.align)
    }
}

/// A filled box: x, y, w, h and colour.
pub type FilledBox = ((f64, f64, f64, f64), Rgba);

/// The edge of a box: x, y, w, h, colour and line width.
pub type Edge = ((f64, f64, f64, f64), Rgba, f64);

/// The coins of the carried gold: screen centre, scale and alpha.
pub type Coin = (P2, f64, f64);

/// The layers of a frame, in the order they are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// The G4 world.
    World,
    /// The G4 panels: their shapes, the coins and the panel words.
    Panels,
    /// The dark layer over the whole window.
    Dark,
    /// Filled boxes.
    Boxes,
    /// Box edges.
    Edges,
    /// The red flash of `pop_lost`.
    RedFlash,
    /// The dark bands behind the words of a match (G6 section 10.1).
    Bands,
    /// The words of the boxes and of the match.
    Texts,
    /// The press dot of the preview.
    PressDot,
}

/// The drawing order (G6 section 10.1: the world, the panels, the red flash, then all bands,
/// then the words). The renderer draws a frame layer by layer in this order.
pub const LAYERS: [Layer; 9] = [
    Layer::World,
    Layer::Panels,
    Layer::Dark,
    Layer::Boxes,
    Layer::Edges,
    Layer::RedFlash,
    Layer::Bands,
    Layer::Texts,
    Layer::PressDot,
];

/// Everything one frame shows, drawn in the order of `LAYERS`.
#[derive(Clone, Debug)]
pub struct Frame {
    pub view: ViewState,
    pub show_time: bool,
    /// The shapes of the G4 panels are drawn (the kept-gold hexagon, the BANK button and the
    /// map); not on the result screen (G34 2.3).
    pub panels: bool,
    pub panel_texts: Vec<TextItem>,
    pub coins: Vec<Coin>,
    pub dark: f64,
    pub boxes: Vec<FilledBox>,
    pub edges: Vec<Edge>,
    pub bands: Vec<FilledBox>,
    pub texts: Vec<TextItem>,
    pub press_dot: Option<PressDot>,
    pub red_flash: f64,
}

impl Frame {
    /// Every text of the frame, panel words first.
    pub fn all_texts(&self) -> impl Iterator<Item = &TextItem> {
        self.panel_texts.iter().chain(self.texts.iter())
    }
}

/// The black of the bands behind the words of a match (G6 section 10.1).
pub const BAND_ALPHA: f64 = 0.75;
/// A band is as wide as the drawn text plus this.
pub const BAND_EXTRA_WIDTH: f64 = 28.0;
/// A pop-up word's band reaches this far above and below its base line.
pub const POP_BAND_ABOVE: f64 = 27.0;
pub const POP_BAND_BELOW: f64 = 7.0;
/// `lost_wait` is centred at this y, its band from y 485 to y 515.
pub const LOST_WAIT_Y: f64 = 500.0;
pub const LOST_WAIT_BAND: (f64, f64) = (485.0, 515.0);

/// The band behind one word of a match, centred at x 640: as wide as the drawn text plus 28,
/// from `top` to `bottom`, 75% black times `alpha`.
pub fn band_behind(t: &TextItem, fm: &FontMetrics, top: f64, bottom: f64, alpha: f64) -> FilledBox {
    let w = fm.width(&t.text, t.size) + BAND_EXTRA_WIDTH;
    ((640.0 - w / 2.0, top, w, bottom - top), [0.0, 0.0, 0.0, (BAND_ALPHA * alpha) as f32])
}

/// The bands of the words of a match: one behind each pop-up word (27 above to 7 below its
/// base line, fading with the word) and one behind `lost_wait`.
pub fn match_bands(texts: &[TextItem], fm: &FontMetrics) -> Vec<FilledBox> {
    texts
        .iter()
        .filter_map(|t| match t.key {
            "pop_kept" | "pop_lost" | "pop_wasted" => Some(band_behind(
                t,
                fm,
                t.baseline - POP_BAND_ABOVE,
                t.baseline + POP_BAND_BELOW,
                f64::from(t.colour[3]),
            )),
            "lost_wait" => Some(band_behind(t, fm, LOST_WAIT_BAND.0, LOST_WAIT_BAND.1, 1.0)),
            _ => None,
        })
        .collect()
}

/// Where the "+N" of the carried gold stands (its centre x and base line) when the part `f`
/// (0..1) of Homeward is over (G6 section 10.3): from the standing place `stand` only to the
/// right to x 640 at the same height while f is below 0.5, then only up to the bottom edge of
/// the kept-gold hexagon, each part at an even pace.
pub fn carried_place(stand: P2, f: f64) -> P2 {
    let f = f.clamp(0.0, 1.0);
    let x_end = layout::HEX_CENTRE.0;
    let y_end = layout::HEX_CENTRE.1 + layout::HEX_SIZE.1 / 2.0;
    if f < 0.5 {
        let u = f / 0.5;
        P2::new(stand.x + (x_end - stand.x) * u, stand.y)
    } else {
        let u = (f - 0.5) / 0.5;
        P2::new(x_end, stand.y + (y_end - stand.y) * u)
    }
}

fn centred_on(cy: f64, size: f64) -> f64 {
    cy + CAP_CENTRE * size
}

fn item(key: &'static str, text: String, size: f64, colour: Rgba, x: f64, baseline: f64, align: Align) -> TextItem {
    TextItem {
        key,
        text,
        size,
        colour,
        x,
        baseline,
        align,
    }
}

fn with_alpha(c: Rgba, a: f64) -> Rgba {
    [c[0], c[1], c[2], c[3] * a as f32]
}

/// The words and numbers of the G4 panels, and the coins of the carried gold.
pub fn panel_texts(v: &ViewState, show_time: bool, stage: &Stage, words: &Words, fm: &FontMetrics) -> (Vec<TextItem>, Vec<Coin>) {
    let mut out = Vec::new();
    let (lx, ly, lw, lh) = layout::HEX_LABEL;
    out.push(item("hud_kept", words.text("hud_kept", &[]), lh, LIGHT_GREY, lx + lw / 2.0, centred_on(ly + lh / 2.0, lh), Align::Centre));
    let score_size = layout::SCORE_SIZE * v.score_scale;
    out.push(item("score", v.score.to_string(), score_size, GOLD, layout::HEX_CENTRE.0, centred_on(layout::SCORE_CENTRE_Y, score_size), Align::Centre));
    if show_time {
        if let Some((t, size, colour)) = &v.time_text {
            let col = match colour {
                TimeColour::Normal => TIME_NORMAL,
                TimeColour::White => WHITE,
                TimeColour::Orange => TIME_ORANGE,
            };
            let cy = layout::TIME_BAR.1 + layout::TIME_BAR.3 / 2.0;
            out.push(item("time", t.clone(), *size, col, layout::TIME_BAR.0 - layout::TIME_GAP, centred_on(cy, *size), Align::Right));
        }
    }
    let mut coins = Vec::new();
    if let Some(cg) = v.carried {
        // Worked out for a zoom of 1.0, so the near-miss hold does not zoom it (G6 10.3).
        let stand = stage.carried_anchor(v.cam, 1.0);
        let f = cg.fly;
        let at = carried_place(stand, f);
        let scale = 1.0 - 0.5 * f;
        let alpha = 1.0 - f;
        let text = format!("+{}", cg.gold);
        let size = layout::CARRIED_SIZE * scale;
        let left = at.x - fm.width(&text, size) / 2.0;
        out.push(item("carried", text, size, with_alpha(GOLD, alpha), left, at.y, Align::Left));
        for c in coin_centres(left, at.y, cg.coins, scale) {
            coins.push((c, scale, alpha));
        }
    }
    let (bx, by, bw, bh) = layout::BANK_LABEL;
    out.push(item("btn_bank", words.text("btn_bank", &[]), bh, WHITE, bx + bw / 2.0, centred_on(by + bh / 2.0, bh), Align::Centre));
    let (hx, hy, hw, hh) = layout::BANK_HINT;
    out.push(item("btn_hint", words.text("btn_hint", &[]), hh, LIGHT_GREY, hx + hw / 2.0, centred_on(hy + hh / 2.0, hh), Align::Centre));
    let (mx, my, mw, mh) = layout::MAP_LABEL;
    out.push(item("map_label", words.text("map_label", &[]), mh, LIGHT_GREY, mx + mw / 2.0, centred_on(my + mh / 2.0, mh), Align::Centre));
    (out, coins)
}

/// The fix line of an ended match (G5 section 2 mapping), as a key and its text.
pub fn fix_text(m: &Match, words: &Words) -> (&'static str, String) {
    let sortie = i64::from(m.worst_loss().map_or(0, |w| w.sortie));
    match fix_line(m) {
        FixLine::ExpiredAtEnd { gold } => ("fix_expired", words.text("fix_expired", &[("gold", Value::Whole(gold.into()))])),
        // G29 2.1: the time from the press to the hunter's arrival.
        FixLine::ReachedAfterLateRecall { gold, to_arrival, .. } => (
            "fix_late",
            words.text("fix_late", &[("sortie", Value::Whole(sortie)), ("gold", Value::Whole(gold.into())), ("secs", Value::Tenths(tenths(to_arrival.into())))]),
        ),
        FixLine::ReachedNoRecall { gold, ticks_after_warning } => (
            "fix_never",
            words.text("fix_never", &[("sortie", Value::Whole(sortie)), ("gold", Value::Whole(gold.into())), ("secs", Value::Tenths(tenths(ticks_after_warning.into())))]),
        ),
        FixLine::WastedPresses { count } => ("fix_wasted", words.text("fix_wasted", &[("count", Value::Whole(count.into()))])),
        FixLine::StayToPile => ("fix_zero", words.text("fix_zero", &[])),
        FixLine::BestSortie { sortie, gold } => ("fix_best", words.text("fix_best", &[("sortie", Value::Whole(sortie.into())), ("gold", Value::Whole(gold.into()))])),
    }
}

/// The best line (G5 section 2), as a key and its text.
pub fn best_text(score: u32, best_before: Option<u32>, words: &Words) -> (&'static str, String) {
    match best_line(score, best_before) {
        BestLine::First => ("best_first", words.text("best_first", &[])),
        BestLine::NewBest { by } => ("best_new", words.text("best_new", &[("diff", Value::Whole(by.into())), ("best", Value::Whole(best_before.unwrap_or(0).into()))])),
        BestLine::SameAsBest => ("best_same", words.text("best_same", &[("best", Value::Whole(best_before.unwrap_or(0).into()))])),
        BestLine::Below { by } => ("best_below", words.text("best_below", &[("diff", Value::Whole(by.into())), ("best", Value::Whole(best_before.unwrap_or(0).into()))])),
    }
}

/// The result box (G5 section 6).
pub const RESULT_BOX: (f64, f64, f64, f64) = (200.0, 112.0, 880.0, 300.0);

/// The base line of `res_title` (G6 section 10.2; it was 150).
pub const RES_TITLE_BASELINE: f64 = 140.0;

/// One result-screen line: its key, text, size before shrinking, colour and base line.
pub type ResultLine = (&'static str, String, f64, Rgba, f64);

/// The six lines of the result screen, before shrink to fit.
pub fn result_lines(m: &Match, best_before: Option<u32>, words: &Words) -> Vec<ResultLine> {
    let c = m.counts();
    let (fix_key, fix) = fix_text(m, words);
    let (best_key, best) = best_text(m.score(), best_before, words);
    let counts = words.text(
        "res_counts",
        &[
            ("sorties", Value::Whole(c.sorties.into())),
            ("kept", Value::Whole(c.kept.into())),
            ("lost", Value::Whole(c.reached.into())),
            ("wasted", Value::Whole(c.wasted.into())),
        ],
    );
    // G29 2.2: neither line takes the seed any more.
    let again = words.text("res_again", &[]);
    vec![
        ("res_title", words.text("res_title", &[]), 26.0, LIGHT_GREY, RES_TITLE_BASELINE),
        ("score", m.score().to_string(), 144.0, GOLD, 262.0),
        (fix_key, fix, 22.0, WHITE, 304.0),
        (best_key, best, 22.0, SKY_BLUE, 334.0),
        ("res_counts", counts, 18.0, GREY, 362.0),
        ("res_again", again, 20.0, LIGHT_GREY, 394.0),
    ]
}

/// Result lines as text items, each shrunk to fit RESULT_MAX_WIDTH, centred at x 640.
pub fn result_items(lines: Vec<ResultLine>, fm: &FontMetrics) -> Vec<TextItem> {
    lines
        .into_iter()
        .map(|(key, text, size, colour, baseline)| {
            let size = fit_size(fm, &text, size, RESULT_MAX_WIDTH);
            item(key, text, size, colour, 640.0, baseline, Align::Centre)
        })
        .collect()
}

/// What one frame of the game shows.
pub fn frame(game: &Game, stage: &Stage, words: &Words, fm: &FontMetrics) -> Frame {
    let real = game.real();
    match (real.phase(), game.preview()) {
        (Phase::Ready, Some(p)) => preview_frame(p, stage, words, fm),
        (Phase::Ready, None) => start_box_frame(real, stage, words, fm),
        (Phase::Over, _) => result_frame(real, game.best_before(), stage, words, fm),
        _ => match_frame(game, stage, words, fm),
    }
}

/// The preview start screen (4.1).
pub fn preview_frame(p: &Preview, stage: &Stage, words: &Words, fm: &FontMetrics) -> Frame {
    let view = view_state(p.rules(), stage);
    let (panel_texts, coins) = panel_texts(&view, false, stage, words, fm);
    let tag = words.text("tag_preview", &[]);
    let tag_w = fm.width(&tag, 40.0);
    Frame {
        view,
        show_time: false,
        panels: true,
        panel_texts,
        coins,
        dark: 0.25,
        boxes: vec![
            ((24.0, 24.0, tag_w + 40.0, 64.0), [0.0, 0.0, 0.0, 0.65]),
            ((440.0, 560.0, 400.0, 84.0), [0.0, 0.0, 0.0, 0.6]),
        ],
        edges: Vec::new(),
        bands: Vec::new(),
        texts: vec![
            item("tag_preview", tag, 40.0, YELLOW, 44.0, 70.0, Align::Left),
            item("band_start", words.text("band_start", &[]), 44.0, GOLD, 640.0, centred_on(616.0, 44.0), Align::Centre),
        ],
        press_dot: p.press_dot(),
        red_flash: 0.0,
    }
}

/// The start box (4.2), from the second match on.
pub fn start_box_frame(real: &Match, stage: &Stage, words: &Words, fm: &FontMetrics) -> Frame {
    let view = view_state(real, stage);
    let (panel_texts, coins) = panel_texts(&view, true, stage, words, fm);
    Frame {
        view,
        show_time: true,
        panels: true,
        panel_texts,
        coins,
        dark: 0.0,
        boxes: vec![((444.0, 520.0, 572.0, 176.0), [0.0, 0.0, 0.0, 0.78])],
        edges: Vec::new(),
        bands: Vec::new(),
        texts: vec![
            item("start_1", words.text("start_1", &[]), 24.0, WHITE, 730.0, 548.0, Align::Centre),
            item("start_2", words.text("start_2", &[]), 24.0, WHITE, 730.0, 576.0, Align::Centre),
            item("start_line", words.text("start_line", &[]), 18.0, GREY, 730.0, 676.0, Align::Centre),
        ],
        press_dot: None,
        red_flash: 0.0,
    }
}

/// One shape of the G4 panels, in the order the renderer draws them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelShape {
    /// The kept-gold hexagon.
    Hexagon,
    /// The time-left bar.
    TimeBar,
    /// The BANK button, its fill and edge.
    BankButton,
    /// The filling bar under the BANK button.
    BankBar,
    /// The box of the map.
    MapBox,
    /// The circle of the map, its fill and edge.
    MapCircle,
    /// The dots of the path on the map.
    MapPath,
    /// The camp on the map.
    MapCamp,
    /// The base on the map.
    MapBase,
    /// The dot of the scout on the map.
    MapScout,
    /// The red dot of the hunter on the map and its pulse.
    MapHunter,
}

/// The shapes of the G4 panels that a frame draws, in the order the renderer draws them: none
/// on the result screen (G34 2.3).
pub fn panel_shapes(f: &Frame) -> Vec<PanelShape> {
    if !f.panels {
        return Vec::new();
    }
    let v = &f.view;
    let mut out = vec![PanelShape::Hexagon];
    if f.show_time && v.time_text.is_some() {
        out.push(PanelShape::TimeBar);
    }
    out.push(PanelShape::BankButton);
    if v.bank_bar > 0.0 {
        out.push(PanelShape::BankBar);
    }
    out.extend([PanelShape::MapBox, PanelShape::MapCircle, PanelShape::MapPath, PanelShape::MapCamp, PanelShape::MapBase, PanelShape::MapScout]);
    if v.map_hunter.is_some() {
        out.push(PanelShape::MapHunter);
    }
    out
}

/// The keys of the words and numbers of the G4 panels (G34 2.3).
pub const PANEL_KEYS: [&str; 6] = ["hud_kept", "score", "time", "btn_bank", "btn_hint", "map_label"];

/// The result screen (section 6). G34 2.3: the panels are not drawn, neither their shapes nor
/// their words and numbers; the kept gold stands once, in the result box.
pub fn result_frame(real: &Match, best_before: Option<u32>, stage: &Stage, words: &Words, fm: &FontMetrics) -> Frame {
    let view = view_state(real, stage);
    let (mut panel_texts, coins) = panel_texts(&view, false, stage, words, fm);
    panel_texts.retain(|t| !PANEL_KEYS.contains(&t.key));
    Frame {
        view,
        show_time: false,
        panels: false,
        panel_texts,
        coins,
        dark: 0.0,
        boxes: vec![(RESULT_BOX, [0.0, 0.0, 0.0, 0.88])],
        edges: Vec::new(),
        bands: Vec::new(),
        texts: result_items(result_lines(real, best_before, words), fm),
        press_dot: None,
        red_flash: 0.0,
    }
}

/// `pop_wasted` stays at full opacity until this many seconds are left, then fades out (G6
/// section 10.1).
pub const WASTED_FADE_SECONDS: f64 = 0.3;

/// The opacity of a pop-up word with `left_s` seconds left: the others fade over their last
/// second (G5 section 5), `pop_wasted` over its last 0.3 s.
pub fn pop_alpha(kind: PopKind, left_s: f64) -> f64 {
    match kind {
        PopKind::Wasted => (left_s / WASTED_FADE_SECONDS).min(1.0),
        _ => left_s.min(1.0),
    }
}

/// The pop-up words now on screen (section 5): stacked from y 590 down by 34 px, rising 30 px
/// per second and fading out (`pop_alpha`).
pub fn pop_items(pops: &[Pop], words: &Words) -> Vec<TextItem> {
    pops.iter()
        .enumerate()
        .map(|(i, p)| {
            let age_s = f64::from(p.age) / 60.0;
            let left_s = f64::from(p.kind.lasts() - p.age.min(p.kind.lasts())) / 60.0;
            let text = match p.kind {
                PopKind::Wasted => words.text("pop_wasted", &[]),
                k => words.text(k.key(), &[("gold", Value::Whole(p.gold.into()))]),
            };
            let baseline = 590.0 + 34.0 * i as f64 - 30.0 * age_s;
            item(p.kind.key(), text, 30.0, with_alpha(p.kind.colour(), pop_alpha(p.kind, left_s)), 640.0, baseline, Align::Centre)
        })
        .collect()
}

/// A frame of the running match (section 5).
pub fn match_frame(game: &Game, stage: &Stage, words: &Words, fm: &FontMetrics) -> Frame {
    let real = game.real();
    let view = view_state(real, stage);
    let (panel_texts, coins) = panel_texts(&view, true, stage, words, fm);
    let mut texts = pop_items(game.pops(), words);
    if real.phase() == Phase::Lost {
        let left = LOST_TICKS.saturating_sub(real.phase_timer());
        let t = words.text("lost_wait", &[("secs", Value::Tenths(tenths(left.into())))]);
        texts.push(item("lost_wait", t, 24.0, LIGHT_RED, 640.0, centred_on(LOST_WAIT_Y, 24.0), Align::Centre));
    }
    let red_flash = game
        .since_reached
        .map_or(0.0, |t| 0.35 * (1.0 - f64::from(t) / f64::from(RED_FLASH_TICKS)));
    let bands = match_bands(&texts, fm);
    Frame {
        view,
        show_time: true,
        panels: true,
        panel_texts,
        coins,
        dark: 0.0,
        boxes: Vec::new(),
        edges: Vec::new(),
        bands,
        texts,
        press_dot: None,
        red_flash,
    }
}

/// The sizes the game draws a key at (before shrink to fit; `rotate` is 8% of the window
/// width, 40 at most in Korean; `btn_games` is the GAMES button of G11). The window title is not
/// drawn.
pub fn key_sizes(key: &str) -> &'static [f64] {
    match key {
        "loading" => &[28.0],
        "tag_preview" => &[40.0],
        "band_start" => &[44.0],
        "start_1" | "start_2" => &[24.0],
        "start_line" => &[18.0],
        "hud_kept" => &[22.0],
        "btn_bank" => &[54.0],
        "btn_hint" => &[16.0],
        "map_label" => &[14.0],
        "pop_kept" | "pop_lost" | "pop_wasted" => &[30.0],
        "lost_wait" => &[24.0],
        "res_title" => &[26.0],
        "fix_expired" | "fix_late" | "fix_never" | "fix_wasted" | "fix_zero" | "fix_best" => &[22.0],
        "best_first" | "best_new" | "best_same" | "best_below" => &[22.0],
        "res_counts" => &[18.0],
        "res_again" | "res_enter_name" => &[20.0],
        "name_title" => &[44.0],
        "name_sub" => &[20.0],
        "name_empty" => &[24.0, 26.0],
        "name_next" | "name_line" => &[24.0],
        "key_del" | "key_ok" => &[30.0],
        "board_title" | "board_mine" => &[22.0],
        "rotate" => &[40.0],
        "btn_games" => &[30.0],
        _ => &[],
    }
}

/// The values of the fit check (G5 check 4): sortie 99, gold 9999, secs 9.9, count 99,
/// diff 9999, best 9999, seed 99999; the other counts 99.
pub fn fit_values() -> Vec<(&'static str, Value<'static>)> {
    vec![
        ("sortie", Value::Whole(99)),
        ("gold", Value::Whole(9999)),
        ("secs", Value::Tenths(99)),
        ("count", Value::Whole(99)),
        ("diff", Value::Whole(9999)),
        ("best", Value::Whole(9999)),
        ("seed", Value::Whole(99999)),
        ("sorties", Value::Whole(99)),
        ("kept", Value::Whole(99)),
        ("lost", Value::Whole(99)),
        ("wasted", Value::Whole(99)),
    ]
}

/// A player for the picture scenes: whether it presses on this tick of the real match.
pub type Player = fn(&Match) -> bool;

/// Presses to start, then only on the first Camp tick: every sortie keeps 0 gold (the
/// zero-score line).
pub fn press_at_camp_start(m: &Match) -> bool {
    m.phase() == Phase::Ready || (m.phase() == Phase::Camp && m.camp_timer() == 0)
}

fn react(m: &Match) -> bool {
    crate::Autoplayer::React.presses(m)
}

/// Plays like Ideal, then stops pressing for the last 5 s, so gold can expire at the end.
pub fn ideal_then_hold(m: &Match) -> bool {
    m.clock() < crate::MATCH_TICKS - 300 && crate::Autoplayer::Ideal.presses(m)
}

fn ideal(m: &Match) -> bool {
    crate::Autoplayer::Ideal.presses(m)
}

fn never(m: &Match) -> bool {
    crate::Autoplayer::Never.presses(m)
}

fn mash(m: &Match) -> bool {
    crate::Autoplayer::Mash.presses(m)
}

fn late_then_ideal(m: &Match) -> bool {
    crate::Autoplayer::LateThenIdeal.presses(m)
}

/// Run a game from the start screen: the first tick is the start press, then the player
/// plays, until `until` holds (or 20000 ticks).
pub fn drive(seed: u64, player: Player, stage: &Stage, until: impl Fn(&Game) -> bool) -> Game {
    let mut g = Game::new(seed);
    for _ in 0..20_000 {
        if until(&g) {
            break;
        }
        let press = match g.real().phase() {
            Phase::Ready => true,
            Phase::Over => false,
            _ => player(g.real()),
        };
        g.tick(press, stage);
    }
    g
}

/// The first (seed, player) from the default seed and seeds 1..=60 whose fix line is `kind`
/// (the kind of `FixLine::code`).
pub fn find_fix(kind: &str, players: &[Player]) -> Option<(u64, Player)> {
    std::iter::once(crate::DEFAULT_SEED).chain(1..=60).find_map(|seed| {
        players.iter().find_map(|&p| {
            let m = crate::play_with(seed, p);
            (fix_line(&m).code().0 == kind).then_some((seed, p))
        })
    })
}

/// The named game states of the picture check (G5 checks 7 and 11).
pub fn picture_scenes(stage: &Stage) -> Vec<(String, Game)> {
    let seed = crate::DEFAULT_SEED;
    let mut out: Vec<(String, Game)> = Vec::new();

    // The preview start screen at three points of its loop.
    let mut g = Game::new(seed);
    out.push(("preview_loop_start".into(), g.clone()));
    for _ in 0..(Preview::press_at() - 12) {
        g.tick(false, stage);
    }
    out.push(("preview_press_dot".into(), g.clone()));
    while !g.preview().is_some_and(|p| p.paused()) {
        g.tick(false, stage);
    }
    for _ in 0..18 {
        g.tick(false, stage);
    }
    out.push(("preview_pause".into(), g.clone()));

    // The start box after one finished match.
    let mut g = drive(seed, ideal, stage, |g| g.real().is_over());
    for _ in 0..RESULT_PRESS_DELAY {
        g.tick(false, stage);
    }
    g.tick(true, stage);
    out.push(("start_box".into(), g));

    // A match tick with each pop-up word.
    let has = |k: PopKind| move |g: &Game| g.pops().iter().any(|p| p.kind == k && p.age == 10);
    out.push(("pop_kept".into(), drive(seed, ideal, stage, has(PopKind::Kept))));
    out.push(("pop_lost".into(), drive(seed, never, stage, has(PopKind::Lost))));
    out.push(("pop_wasted".into(), drive(seed, mash, stage, has(PopKind::Wasted))));

    // The corrections of section 10.
    let at = |ph: Phase, t: u32| move |g: &Game| g.real().phase() == ph && g.real().phase_timer() == t;
    out.push(("recall_one_third".into(), drive(seed, ideal, stage, at(Phase::Recall, 10))));
    out.push(("recall_two_thirds".into(), drive(seed, ideal, stage, at(Phase::Recall, 20))));
    out.push(("homeward_tick_12".into(), drive(seed, ideal, stage, at(Phase::Homeward, 11))));
    // G6 check 10: the 24th tick of Homeward (the carried gold at the turn of its way).
    out.push(("homeward_tick_24".into(), drive(seed, ideal, stage, at(Phase::Homeward, 23))));
    out.push(("lost_first_tick".into(), drive(seed, never, stage, at(Phase::Lost, 0))));
    let most = {
        let mut m = Match::new(seed);
        m.step(true);
        let mut best = (0, 0);
        while !m.is_over() {
            m.step(never(&m));
            if m.phase() == Phase::Camp && m.carried_gold() > best.1 {
                best = (m.clock(), m.carried_gold());
            }
        }
        best.0
    };
    out.push((
        "never_most_carried".into(),
        drive(seed, never, stage, move |g| g.real().clock() == most && g.real().phase() == Phase::Camp),
    ));

    // The result screen for each of the six fix lines.
    let players: [Player; 7] = [ideal, ideal_then_hold, never, mash, late_then_ideal, press_at_camp_start, react];
    for kind in ["expired", "late", "norecall", "wasted", "empty", "best"] {
        if let Some((s, p)) = find_fix(kind, &players) {
            out.push((format!("result_{kind}"), drive(s, p, stage, |g| g.real().is_over())));
        }
    }
    out
}

/// The loading screen: one word, centred, 28 px, grey.
pub fn loading_item(words: &Words) -> TextItem {
    item("loading", words.text("loading", &[]), 28.0, GREY, SCREEN_W / 2.0, centred_on(SCREEN_H / 2.0, 28.0), Align::Centre)
}
