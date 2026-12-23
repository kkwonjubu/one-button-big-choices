//! The plain board of docs/spec/G8_frontline_swap_match_input.md, section 5: a pure function
//! from the rules state (and the drawn places) to shapes and digits on the 960 x 540 virtual
//! screen. The drawing never changes the rules.

use glyph_sheet::{Layout, Quad};

use crate::control::{Control, Places, FRONT_X, PREVIEW_END, PREVIEW_PRESS, PREVIEW_START};
use crate::{HitSize, Match, Phase, Unit, MATCH_STEPS, VIEW_STEPS};

// G9: the imported pictures on this board (src/board/view.rs). Declared here so that the rules
// source src/lib.rs does not change.
pub mod keypad;
pub mod scores;
pub mod screen;
pub mod sound;
pub mod upright;
pub mod view;
pub mod words;

/// The virtual screen.
pub const SCREEN_W: f64 = 960.0;
pub const SCREEN_H: f64 = 540.0;
/// The ground line.
pub const GROUND_Y: f64 = 440.0;
/// px per tenth of HP, for the columns and the hits.
pub const SCALE: f64 = 0.15;

/// The imported font of G1, built into the program.
pub const FONT_BYTES: &[u8] = include_bytes!("../../../materials/font/c9_ko_subset.otf");
/// The size ladder of G5 section 3: a size between steps is drawn from the nearest step and
/// scaled (the lower one when it lies exactly between two).
pub const LADDER: [u16; 14] = [10, 12, 15, 19, 24, 30, 38, 48, 60, 75, 94, 118, 148, 185];
/// The text sizes of this board: the health numbers 18 and, in a match, 30 (G37 F1); the
/// numbers of the hits 22 and, in a match, 30 (G37 F2); the time 22, the distance 30 and the
/// time at the end 34.
pub const TEXT_SIZES: [f64; 4] = [18.0, 22.0, 30.0, 34.0];
/// G8 5.2: the health number above a column in the preview, on the start band and of a unit
/// that is down.
pub const HP_SIZE: f64 = 18.0;
/// G37 F1, in place of the 18 of G8 5.2 there: the health number of a unit that stands in a
/// match (phase Walking), the same for both units, also while they change places.
pub const HP_MATCH_SIZE: f64 = 30.0;
/// G8 5.3: the number of a hit in the preview and on the start band.
pub const DAMAGE_SIZE: f64 = 22.0;
/// G37 F2, in place of the 22 of G8 5.3 there: the number of every hit in view in a match.
pub const DAMAGE_MATCH_SIZE: f64 = 30.0;
/// G37 F2 with G19 2.6: in a match the pen of the number of a hit stands 1 px right of the left
/// edge of its block (G8 5.3), but never farther right than this many px left of the right edge
/// of the screen. It is the room that the widest number of a hit, 38, takes at 30 px from its
/// pen to the right edge of its plate (33.1 px of letters and the 3 px of G9 section 5, as the
/// glyph sheets of the game measure them), to the next whole px; the test of G37 check 3 holds
/// it against the glyph sheets.
pub const DAMAGE_ROOM: f64 = 37.0;
/// Every character the board draws.
pub const TEXT_CHARS: &str = "0123456789.:";

/// An RGBA colour, 0 to 255.
pub type Rgba = [u8; 4];

pub const BACKGROUND: Rgba = [22, 24, 32, 255];
pub const GROUND: Rgba = [38, 42, 54, 255];
pub const DASH: Rgba = [60, 66, 82, 255];
pub const BIG_BLUE: Rgba = [70, 140, 230, 255];
pub const SMALL_ORANGE: Rgba = [240, 160, 60, 255];
pub const DOWN_GREY: Rgba = [128, 128, 136, 255];
pub const COLUMN_BACK: Rgba = [50, 50, 60, 255];
pub const WHITE: Rgba = [255, 255, 255, 255];
pub const LIGHT_GREY: Rgba = [200, 200, 208, 255];
pub const RED: Rgba = [235, 60, 60, 255];
pub const DARK_RED: Rgba = [120, 0, 0, 255];
pub const HIT_SMALL: Rgba = [230, 210, 80, 255];
pub const HIT_MEDIUM: Rgba = [240, 140, 50, 255];
pub const HIT_BIG: Rgba = RED;
pub const LIGHT_BLUE: Rgba = [110, 200, 255, 255];
pub const ORANGE: Rgba = HIT_MEDIUM;
pub const FINGER_RING: Rgba = [20, 22, 30, 255];

/// A colour at a share of full opacity.
pub fn at(c: Rgba, share: f64) -> Rgba {
    [c[0], c[1], c[2], (share * 255.0).round() as u8]
}

/// The sides of the polygon that the window draws a ring as.
pub const RING_SIDES: u8 = 64;

/// The radius at which the window starts the line of a ring of radius `r` (the middle of its
/// line) and `thickness` px: the line runs from there `thickness` px outwards, from corner to
/// corner of a polygon of `RING_SIDES` sides.
pub fn ring_polygon_radius(r: f64, thickness: f64) -> f64 {
    r - thickness / 2.0
}

/// The radii between which the window draws a ring: nearest to the centre at the middle of a
/// side of the polygon, farthest at a corner (G34 2.1, the ring with its full thickness).
pub fn ring_band(r: f64, thickness: f64) -> (f64, f64) {
    let inner = ring_polygon_radius(r, thickness);
    (inner * (std::f64::consts::PI / f64::from(RING_SIDES)).cos(), inner + thickness)
}

/// One shape of the board.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Rect { x: f64, y: f64, w: f64, h: f64, colour: Rgba },
    /// The edge of a rectangle, `thickness` px inside it.
    Edge { x: f64, y: f64, w: f64, h: f64, thickness: f64, colour: Rgba },
    Circle { x: f64, y: f64, r: f64, colour: Rgba },
    /// A ring of radius `r` (the middle of its line) and `thickness` px.
    Ring { x: f64, y: f64, r: f64, thickness: f64, colour: Rgba },
    Triangle { a: (f64, f64), b: (f64, f64), c: (f64, f64), colour: Rgba },
    /// Digits at `size` px with their pen starting at `x` (or centred on `x`) on `baseline`.
    Text { text: String, size: f64, x: f64, baseline: f64, centred: bool, colour: Rgba },
}

/// What a shape is, for the tests and the checks of the pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Background,
    Ground,
    Dash,
    PreviewShade,
    Button,
    ButtonEdge,
    Arrow,
    Ring,
    Body(Unit),
    Head,
    Down(Unit),
    Column(Unit),
    Fill(Unit),
    Mark(Unit),
    ColumnEdge(Unit),
    Hp(Unit),
    /// A hit in view, nearest first.
    Hit(usize),
    Damage(usize),
    Distance,
    TimeTrack,
    TimeBar,
    Time,
    Finger,
    FingerRing,
}

impl Part {
    /// Panels, columns and numbers: they must lie inside the screen.
    pub fn must_be_inside(self) -> bool {
        matches!(
            self,
            Part::Button
                | Part::ButtonEdge
                | Part::Arrow
                | Part::Column(_)
                | Part::Fill(_)
                | Part::Mark(_)
                | Part::ColumnEdge(_)
                | Part::Hp(_)
                | Part::Damage(_)
                | Part::Distance
                | Part::TimeTrack
                | Part::TimeBar
                | Part::Time
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub part: Part,
    pub shape: Shape,
}

/// The shapes of one frame, in drawing order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    pub items: Vec<Item>,
}

impl Board {
    fn push(&mut self, part: Part, shape: Shape) {
        self.items.push(Item { part, shape });
    }

    /// The first shape of a part.
    pub fn find(&self, part: Part) -> Option<&Shape> {
        self.items.iter().find(|i| i.part == part).map(|i| &i.shape)
    }

    /// Every shape of a part.
    pub fn all(&self, part: Part) -> Vec<&Shape> {
        self.items.iter().filter(|i| i.part == part).map(|i| &i.shape).collect()
    }

    /// The texts of the board.
    pub fn texts(&self) -> Vec<(Part, &Shape)> {
        self.items
            .iter()
            .filter(|i| matches!(i.shape, Shape::Text { .. }))
            .map(|i| (i.part, &i.shape))
            .collect()
    }
}

/// The block size of a standing unit (width, height).
pub fn block_size(unit: Unit) -> (f64, f64) {
    match unit {
        Unit::Big => (66.0, 104.0),
        Unit::Small => (40.0, 64.0),
    }
}

/// The block size of a unit that is down: as wide as its height, half as high as its width.
pub fn down_size(unit: Unit) -> (f64, f64) {
    let (w, h) = block_size(unit);
    (h, w / 2.0)
}

pub fn unit_colour(unit: Unit) -> Rgba {
    match unit {
        Unit::Big => BIG_BLUE,
        Unit::Small => SMALL_ORANGE,
    }
}

pub fn hit_colour(size: HitSize) -> Rgba {
    match size {
        HitSize::Small => HIT_SMALL,
        HitSize::Medium => HIT_MEDIUM,
        HitSize::Big => HIT_BIG,
    }
}

/// px of an amount of HP in tenths.
pub fn px(tenths: i32) -> f64 {
    f64::from(tenths) * SCALE
}

/// The shield line: 14 px right of the front unit's block when it stands at its place.
pub fn shield_x(front: Unit) -> f64 {
    FRONT_X + block_size(front).0 / 2.0 + 14.0
}

/// The left edge of a hit `steps_before` steps before it lands: evenly from x 940 (96 steps)
/// to the shield line (0 steps).
pub fn hit_left(front: Unit, steps_before: u32) -> f64 {
    let s = shield_x(front);
    s + (940.0 - s) * f64::from(steps_before) / f64::from(VIEW_STEPS)
}

/// HP in tenths as shown: the next whole number up.
pub fn hp_text(tenths: i32) -> String {
    let t = tenths.max(0);
    ((t + 9) / 10).to_string()
}

/// The distance in metres with one decimal, to the nearest tenth.
pub fn distance_text(mm: u64) -> String {
    let tenths = (mm + 50) / 100;
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// The time left as m:ss, part seconds counted as a whole one.
pub fn time_text(steps_left: u32) -> String {
    let s = steps_left.div_ceil(60);
    format!("{}:{:02}", s / 60, s % 60)
}

/// Steps in the last 10 s of a match.
pub const LAST_STEPS: u32 = 600;

/// How the share of the nearest hit is marked on a unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    /// The hit would leave the unit standing.
    Stands,
    /// The hit would make the unit fall.
    Falls,
}

/// Whether a hit of `damage` would make a unit with `hp` fall (G7: it falls at 0 HP or less).
pub fn mark_kind(hp: i32, damage: i32) -> MarkKind {
    if hp - damage <= 0 {
        MarkKind::Falls
    } else {
        MarkKind::Stands
    }
}

/// Steps of one colour of the red and dark red turn (0.4 s).
pub const BLINK_STEPS: u32 = 24;
/// Steps of one colour of the time text in the last 10 s (0.25 s).
pub const TIME_BLINK_STEPS: u32 = 15;

/// The colour of a mark: on the front unit white at 59%, or red and dark red in turn; on the
/// unit behind white at 28%, or red at 40%.
pub fn mark_colour(front: bool, kind: MarkKind, clock: u32) -> Rgba {
    match (front, kind) {
        (true, MarkKind::Stands) => at(WHITE, 0.59),
        (true, MarkKind::Falls) => {
            if (clock / BLINK_STEPS) % 2 == 0 {
                RED
            } else {
                DARK_RED
            }
        }
        (false, MarkKind::Stands) => at(WHITE, 0.28),
        (false, MarkKind::Falls) => at(RED, 0.40),
    }
}

/// What the board is drawn from: a rules state, its drawn places, and for the preview the
/// steps it has run over all loops.
#[derive(Clone, Copy, Debug)]
pub struct View<'a> {
    pub m: &'a Match,
    pub places: Places,
    pub preview_steps: Option<u64>,
}

impl<'a> View<'a> {
    /// What the screen shows: the preview while it runs, else the real match.
    pub fn of(c: &'a Control) -> View<'a> {
        match c.preview() {
            Some(p) => View {
                m: p.rules(),
                places: p.places(),
                preview_steps: Some(p.steps()),
            },
            None => View {
                m: c.real(),
                places: c.places(),
                preview_steps: None,
            },
        }
    }
}

/// The finger mark of the preview: its width at a preview clock, or none from clock 102 on.
pub fn finger_width(clock: u32) -> Option<f64> {
    if clock > 101 {
        None
    } else if clock + 6 < PREVIEW_PRESS {
        Some(28.0)
    } else if clock < PREVIEW_PRESS + 10 {
        Some(20.0)
    } else {
        Some(26.0)
    }
}

/// The steps of one loop of the preview: 111.
pub const PREVIEW_LOOP_STEPS: u64 = (PREVIEW_END - PREVIEW_START) as u64;

/// The radius of a ring of the preview as it begins, and how much it grows over its second
/// (docs/spec/G34_preview_rings_and_clean_result_screens.md 2.1, in place of 70 and 20 of G8
/// 5.5): the inner side of its line stays clear of the words and the arrows of the button.
pub const PREVIEW_RING_FROM: f64 = 100.0;
pub const PREVIEW_RING_GROWS: f64 = 20.0;

/// The two rings of the preview around the button's centre: radius and opacity of each, from
/// the steps of the preview over all loops. The pulse is counted from the start of each loop
/// (docs/spec/G19_frontline_swap_polish.md 2.1), so every loop shows the same rings at the same
/// step and a clip of whole loops runs on without a jump of the rings.
pub fn preview_rings(steps: u64) -> [(f64, f64); 2] {
    let k = steps % PREVIEW_LOOP_STEPS;
    [0, 30].map(|offset| {
        let p = ((k + offset) % 60) as f64 / 60.0;
        (PREVIEW_RING_FROM + PREVIEW_RING_GROWS * p, 1.0 - p)
    })
}

/// The HP column of a unit as the board draws it (x, y, w, h): 30 px wide, ending 10 px left of
/// the unit's block (standing or down), as high as the unit's full HP.
pub fn column_box(m: &Match, places: Places, unit: Unit) -> (f64, f64, f64, f64) {
    let (w, _) = if m.stands(unit) { block_size(unit) } else { down_size(unit) };
    let left = places.x(unit) - w / 2.0;
    let full = px(unit.full_hp());
    (left - 10.0 - 30.0, GROUND_Y - full, 30.0, full)
}

/// The board of one frame.
pub fn board(v: View) -> Board {
    let m = v.m;
    let preview = v.preview_steps.is_some();
    // G37: a match is the phase Walking of the real match; the preview and the start band
    // (Ready) keep the sizes of G8.
    let in_match = !preview && m.phase() == Phase::Walking;
    let mut b = Board::default();

    // 5.0 Background, ground and the dashes that move 40 px per metre walked.
    b.push(Part::Background, Shape::Rect { x: 0.0, y: 0.0, w: SCREEN_W, h: SCREEN_H, colour: BACKGROUND });
    b.push(Part::Ground, Shape::Rect { x: 0.0, y: GROUND_Y, w: SCREEN_W, h: SCREEN_H - GROUND_Y, colour: GROUND });
    let shift = (m.distance() * 40 % 80_000) as f64 / 1000.0;
    for k in 0..=12 {
        let x0 = f64::from(k) * 80.0 - shift;
        let (x, x1) = (x0.max(0.0), (x0 + 34.0).min(SCREEN_W));
        if x1 > x {
            b.push(Part::Dash, Shape::Rect { x, y: 458.0, w: x1 - x, h: 4.0, colour: DASH });
        }
    }
    if preview {
        b.push(Part::PreviewShade, Shape::Rect { x: 0.0, y: 0.0, w: SCREEN_W, h: SCREEN_H, colour: at([0, 0, 0, 255], 0.40) });
    }

    // 5.4 The swap button: it only shows where to tap.
    b.push(Part::Button, Shape::Rect { x: 736.0, y: 442.0, w: 200.0, h: 86.0, colour: at(LIGHT_BLUE, 0.16) });
    b.push(Part::ButtonEdge, Shape::Edge { x: 736.0, y: 442.0, w: 200.0, h: 86.0, thickness: 3.0, colour: LIGHT_BLUE });
    for (y, right) in [(466.0, true), (490.0, false)] {
        let (shaft_x, tip, back) = if right { (852.0, 920.0, 904.0) } else { (868.0, 852.0, 868.0) };
        b.push(Part::Arrow, Shape::Rect { x: shaft_x, y: y - 3.0, w: 52.0, h: 6.0, colour: WHITE });
        b.push(Part::Arrow, Shape::Triangle { a: (tip, y), b: (back, y - 10.0), c: (back, y + 10.0), colour: WHITE });
    }

    // 5.5 The rings of the preview, under the hit.
    if let Some(steps) = v.preview_steps {
        for (r, share) in preview_rings(steps) {
            b.push(Part::Ring, Shape::Ring { x: 836.0, y: 485.0, r, thickness: 5.0, colour: at(LIGHT_BLUE, share) });
        }
    }

    // 5.1 and 5.2 Units and their columns, the unit behind first.
    let nearest = m.hits_in_view().first().copied();
    for unit in [m.behind(), m.front()] {
        let x = v.places.x(unit);
        let stands = m.stands(unit);
        let (w, h) = if stands { block_size(unit) } else { down_size(unit) };
        let left = x - w / 2.0;
        if stands {
            b.push(Part::Body(unit), Shape::Rect { x: left, y: GROUND_Y - h, w, h, colour: unit_colour(unit) });
            if unit == Unit::Small {
                b.push(Part::Head, Shape::Circle { x, y: GROUND_Y - h - 12.0, r: 13.0, colour: unit_colour(unit) });
            }
        } else {
            b.push(Part::Down(unit), Shape::Rect { x: left, y: GROUND_Y - h, w, h, colour: DOWN_GREY });
        }
        let (cx, _, _, full) = column_box(m, v.places, unit);
        b.push(Part::Column(unit), Shape::Rect { x: cx, y: GROUND_Y - full, w: 30.0, h: full, colour: COLUMN_BACK });
        let hp = m.hp(unit);
        let fill = px(hp);
        b.push(Part::Fill(unit), Shape::Rect { x: cx, y: GROUND_Y - fill, w: 30.0, h: fill, colour: unit_colour(unit) });
        if let (Some(hit), true, false) = (nearest, stands, m.phase() == Phase::Over) {
            let damage = hit.size.damage();
            let kind = mark_kind(hp, damage);
            let mh = px(damage).min(fill);
            b.push(
                Part::Mark(unit),
                Shape::Rect { x: cx, y: GROUND_Y - fill, w: 30.0, h: mh, colour: mark_colour(unit == m.front(), kind, m.clock()) },
            );
        }
        b.push(Part::ColumnEdge(unit), Shape::Edge { x: cx, y: GROUND_Y - full, w: 30.0, h: full, thickness: 2.0, colour: WHITE });
        let size = if in_match && stands { HP_MATCH_SIZE } else { HP_SIZE };
        b.push(
            Part::Hp(unit),
            Shape::Text { text: hp_text(hp), size, x: cx + 15.0, baseline: GROUND_Y - full - 6.0, centred: true, colour: LIGHT_GREY },
        );
    }

    // 5.3 Hits in view, over the rings and the button.
    for (i, hit) in m.hits_in_view().iter().enumerate() {
        let left = hit_left(m.front(), hit.clock - m.clock());
        let h = px(hit.size.damage());
        b.push(Part::Hit(i), Shape::Rect { x: left, y: GROUND_Y - h, w: 26.0, h, colour: hit_colour(hit.size) });
        let (size, x) = if in_match { (DAMAGE_MATCH_SIZE, (left + 1.0).min(SCREEN_W - DAMAGE_ROOM)) } else { (DAMAGE_SIZE, left + 1.0) };
        b.push(
            Part::Damage(i),
            Shape::Text {
                text: (hit.size.damage() / 10).to_string(),
                size,
                x,
                baseline: GROUND_Y - h - 6.0,
                centred: false,
                colour: WHITE,
            },
        );
    }

    // 5.4 Distance and time (not during the preview).
    if !preview {
        b.push(
            Part::Distance,
            Shape::Text { text: distance_text(m.distance()), size: 30.0, x: 24.0, baseline: 36.0, centred: false, colour: WHITE },
        );
        b.push(Part::TimeTrack, Shape::Rect { x: 24.0, y: 46.0, w: 300.0, h: 6.0, colour: at(WHITE, 0.15) });
        let left = m.steps_left();
        b.push(
            Part::TimeBar,
            Shape::Rect { x: 24.0, y: 46.0, w: 300.0 * f64::from(left) / f64::from(MATCH_STEPS), h: 6.0, colour: LIGHT_BLUE },
        );
        let last = m.phase() == Phase::Walking && left <= LAST_STEPS;
        let (size, baseline, colour) = if last {
            let c = if (m.clock() / TIME_BLINK_STEPS) % 2 == 0 { WHITE } else { ORANGE };
            (34.0, 60.0, c)
        } else {
            (22.0, 55.0, WHITE)
        };
        b.push(Part::Time, Shape::Text { text: time_text(left), size, x: 336.0, baseline, centred: false, colour });
    }

    // 5.5 The finger mark, over everything.
    if preview {
        if let Some(d) = finger_width(m.clock()) {
            b.push(Part::Finger, Shape::Circle { x: 836.0, y: 444.0, r: d / 2.0, colour: WHITE });
            b.push(Part::FingerRing, Shape::Ring { x: 836.0, y: 444.0, r: d / 2.0, thickness: 1.5, colour: FINGER_RING });
        }
    }
    b
}

/// The step a text of `size` px is drawn from: the nearest step of the ladder, the lower one
/// when it lies exactly between two.
pub fn step_for(size: f64) -> u16 {
    let mut best = LADDER[0];
    for s in LADDER {
        if (f64::from(s) - size).abs() < (f64::from(best) - size).abs() {
            best = s;
        }
    }
    best
}

/// The plan of the glyph sheets: every step this board needs, each with every character it
/// draws.
pub fn plan() -> Vec<(u16, Vec<char>)> {
    let mut steps: Vec<u16> = TEXT_SIZES.iter().map(|&s| step_for(s)).collect();
    steps.sort_unstable();
    steps.dedup();
    steps.into_iter().map(|s| (s, TEXT_CHARS.chars().collect())).collect()
}

/// The width of a text at `size` px: the sum of the glyph advances of its step, scaled.
pub fn text_width(layout: &Layout, text: &str, size: f64) -> f64 {
    let step = step_for(size);
    let scale = size / f64::from(step);
    text.chars()
        .filter_map(|c| layout.glyph(step, c))
        .map(|g| f64::from(g.advance) * scale)
        .sum()
}

/// The glyph quads of a text shape (centring done), and the characters the plan lacks.
pub fn text_quads(layout: &Layout, shape: &Shape) -> Option<(u16, Vec<Quad>, Vec<char>)> {
    let Shape::Text { text, size, x, baseline, centred, .. } = shape else {
        return None;
    };
    let step = step_for(*size);
    let scale = size / f64::from(step);
    let x0 = if *centred { x - text_width(layout, text, *size) / 2.0 } else { *x };
    let (quads, missing) = layout.quads(step, text, x0 as f32, *baseline as f32, scale as f32);
    Some((step, quads, missing))
}

/// The box (x, y, w, h) a shape covers on the screen; for a text, the box of its glyphs.
pub fn bounds(layout: &Layout, shape: &Shape) -> Option<(f64, f64, f64, f64)> {
    match *shape {
        Shape::Rect { x, y, w, h, .. } | Shape::Edge { x, y, w, h, .. } => Some((x, y, w, h)),
        Shape::Circle { x, y, r, .. } => Some((x - r, y - r, 2.0 * r, 2.0 * r)),
        Shape::Ring { x, y, r, thickness, .. } => {
            let o = r + thickness / 2.0;
            Some((x - o, y - o, 2.0 * o, 2.0 * o))
        }
        Shape::Triangle { a, b, c, .. } => {
            let (x0, x1) = (a.0.min(b.0).min(c.0), a.0.max(b.0).max(c.0));
            let (y0, y1) = (a.1.min(b.1).min(c.1), a.1.max(b.1).max(c.1));
            Some((x0, y0, x1 - x0, y1 - y0))
        }
        Shape::Text { .. } => {
            let (_, quads, _) = text_quads(layout, shape)?;
            let mut it = quads.iter().map(|q| q.dest);
            let first = it.next()?;
            let (mut x0, mut y0, mut x1, mut y1) = (first.0, first.1, first.0 + first.2, first.1 + first.3);
            for (x, y, w, h) in it {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + w);
                y1 = y1.max(y + h);
            }
            Some((f64::from(x0), f64::from(y0), f64::from(x1 - x0), f64::from(y1 - y0)))
        }
    }
}

/// Whether a box lies inside the 960 x 540 screen.
pub fn inside(b: (f64, f64, f64, f64)) -> bool {
    b.0 >= 0.0 && b.1 >= 0.0 && b.0 + b.2 <= SCREEN_W && b.1 + b.3 <= SCREEN_H
}

/// Whether a hit block (x, w) is still coming in at the right edge: not yet fully inside
/// x 0..960. Until then its block and its damage number may be cut at x 960 (G19 2.6).
pub fn coming_in(x: f64, w: f64) -> bool {
    x + w > SCREEN_W
}

/// Whether the hit `i` of a board is still coming in at the right edge.
pub fn hit_coming_in(board: &Board, i: usize) -> bool {
    matches!(board.find(Part::Hit(i)), Some(Shape::Rect { x, w, .. }) if coming_in(*x, *w))
}

/// The parts that must lie inside the screen and do not, with their boxes. The damage number
/// of a hit counts from the step its block is fully inside x 0..960 (G19 2.6).
pub fn outside(layout: &Layout, board: &Board) -> Vec<(Part, (f64, f64, f64, f64))> {
    board
        .items
        .iter()
        .filter(|i| i.part.must_be_inside())
        .filter(|i| !matches!(i.part, Part::Damage(k) if hit_coming_in(board, k)))
        .filter_map(|i| bounds(layout, &i.shape).map(|b| (i.part, b)))
        .filter(|(_, b)| !inside(*b))
        .collect()
}

/// The glyph layout of the board's plan, built without a window. Panics with the error of the
/// glyph sheet crate when the font does not load.
pub fn glyph_sheets() -> glyph_sheet::Sheets {
    glyph_sheet::build(FONT_BYTES, &plan()).unwrap_or_else(|e| panic!("glyph sheets: {e}"))
}

/// One frame of 1/60 s (one step) of the real match with the press of an autoplayer before
/// the step, as `play_with` presses: the start press in Ready, then the player's presses.
pub fn autoplay_frame(c: &mut Control, player: crate::Autoplayer) -> crate::control::FrameReport {
    use crate::control::Press;
    let press = match c.real().phase() {
        Phase::Ready => true,
        Phase::Walking => player.presses(c.real()),
        Phase::Over => false,
    };
    let presses: &[Press] = if press { &[Press::Pointer] } else { &[] };
    c.frame(1.0 / 60.0, presses)
}

/// The scenes of the picture check (G8 check 10), each the control as it is then: Ready after
/// one match, the preview at clocks 35, 71 and 100, Walking at clocks 60 and 1500 of `seed`
/// with the Planner, the step after the first fall (a unit down; from the match of EarlyFall
/// when the Planner does not fall, G27 2.3) and Over.
pub fn picture_scenes(seed: u64) -> Vec<(&'static str, Control)> {
    use crate::control::Press;
    use crate::Autoplayer::Planner;
    let mut scenes = Vec::new();

    // The preview, as the game opens.
    let mut c = Control::new(seed);
    for (clock, name) in [(35, "preview_clock_35"), (71, "preview_clock_71"), (100, "preview_clock_100")] {
        while c.preview().map(|p| p.rules().clock()) != Some(clock) {
            c.frame(1.0 / 60.0, &[]);
        }
        scenes.push((name, c.clone()));
    }

    // The real match with the Planner: Walking at 60 and 1500, the step after the first fall,
    // and Over.
    let mut c = Control::new(seed);
    let mut down = None;
    let mut walking = Vec::new();
    while c.real().phase() != Phase::Over {
        autoplay_frame(&mut c, Planner);
        let m = c.real();
        if m.phase() == Phase::Walking && (m.clock() == 60 || m.clock() == 1500) {
            walking.push((if m.clock() == 60 { "walking_clock_60" } else { "walking_clock_1500" }, c.clone()));
        }
        if down.is_none() && !m.both_stand() {
            down = Some(("unit_down", c.clone()));
        }
    }
    let over = ("over", c.clone());
    // G27 2.3: when no unit falls in the match of the Planner, the step after the first fall
    // comes from the match of EarlyFall on the same seed.
    if down.is_none() {
        let mut e = Control::new(seed);
        while down.is_none() && e.real().phase() != Phase::Over {
            autoplay_frame(&mut e, crate::Autoplayer::EarlyFall);
            if !e.real().both_stand() {
                down = Some(("unit_down", e.clone()));
            }
        }
    }

    // Ready after one match: 1.5 s in Over, then a press.
    c.frame(1.5, &[]);
    c.frame(1.0 / 60.0, &[Press::Pointer]);
    assert_eq!(c.real().phase(), Phase::Ready, "the press after 1.5 s goes to Ready");
    let mut all = vec![("ready_after_one_match", c)];
    all.extend(scenes);
    all.extend(walking);
    all.extend(down);
    all.push(over);
    all
}
