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

/// The imported font of G1, built into the program.
pub const FONT_BYTES: &[u8] = include_bytes!("../../../materials/font/c9_ko_subset.otf");
/// The size ladder of G5 section 3: a size between steps is drawn from the nearest step and
/// scaled (the lower one when it lies exactly between two).
pub const LADDER: [u16; 14] = [10, 12, 15, 19, 24, 30, 38, 48, 60, 75, 94, 118, 148, 185];
/// The text sizes of this board: the health numbers and the numbers of the hits 30 (G38 F1 and
/// F2); the time 22, the distance 30 and the time at the end 34.
pub const TEXT_SIZES: [f64; 3] = [22.0, 30.0, 34.0];
/// G38 F1, in place of the sizes of G8 5.2 and G37 F1: the HP in the field of a bar, the same
/// for both units, in a match, in the preview and on the start band.
pub const HP_SIZE: f64 = 30.0;
/// G38 F2, in place of the sizes of G8 5.3 and G37 F2: the number of a hit on its tag, in a
/// match, in the preview and on the start band.
pub const DAMAGE_SIZE: f64 = 30.0;
/// Every digit and sign the board draws at each of its sizes.
pub const TEXT_CHARS: &str = "0123456789.:";
/// G38 F2: the minus of the numbers on the tags, made only at the size of those numbers.
pub const MINUS: char = '-';

/// An RGBA colour, 0 to 255.
pub type Rgba = [u8; 4];

pub const BACKGROUND: Rgba = [22, 24, 32, 255];
pub const GROUND: Rgba = [38, 42, 54, 255];
pub const DASH: Rgba = [60, 66, 82, 255];
pub const BIG_BLUE: Rgba = [70, 140, 230, 255];
pub const SMALL_ORANGE: Rgba = [240, 160, 60, 255];
pub const DOWN_GREY: Rgba = [128, 128, 136, 255];
pub const WHITE: Rgba = [255, 255, 255, 255];
pub const LIGHT_GREY: Rgba = [200, 200, 208, 255];
pub const RED: Rgba = [235, 60, 60, 255];
pub const BLACK: Rgba = [0, 0, 0, 255];
/// G38 F1: the dark edge around a bar and the dark part of a bar that is lost.
pub const BAR_EDGE_COLOUR: Rgba = [12, 12, 16, 255];
pub const LOST: Rgba = [50, 50, 60, 255];
pub const HIT_SMALL: Rgba = [230, 210, 80, 255];
pub const HIT_MEDIUM: Rgba = [240, 140, 50, 255];
/// G38 F2: the body of the tag of a big hit, dark enough for a white number.
pub const HIT_BIG: Rgba = [205, 28, 28, 255];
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
    /// G38 F1: the bar of a unit over its head. `Bar` is the whole bar in the colour of its
    /// edge; over it the black field at its left end, the dark part that is lost, the fill, the
    /// red part that the nearest hit would take with its white edge, and the HP in the field.
    Bar(Unit),
    Field(Unit),
    Lost(Unit),
    Fill(Unit),
    Mark(Unit),
    MarkEdge(Unit),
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
    /// Panels, bars and numbers: they must lie inside the screen.
    pub fn must_be_inside(self) -> bool {
        matches!(
            self,
            Part::Button
                | Part::ButtonEdge
                | Part::Arrow
                | Part::Bar(_)
                | Part::Field(_)
                | Part::Lost(_)
                | Part::Fill(_)
                | Part::Mark(_)
                | Part::MarkEdge(_)
                | Part::Hp(_)
                | Part::Hit(_)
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

/// G38 F2: the colour of the body of the tag of a hit.
pub fn hit_colour(size: HitSize) -> Rgba {
    match size {
        HitSize::Small => HIT_SMALL,
        HitSize::Medium => HIT_MEDIUM,
        HitSize::Big => HIT_BIG,
    }
}

/// G38 F2: the colour of the number on the tag of a hit: black on the light bodies of the small
/// and medium hits, white on the dark body of the big hit.
pub fn hit_ink(size: HitSize) -> Rgba {
    match size {
        HitSize::Small | HitSize::Medium => BLACK,
        HitSize::Big => WHITE,
    }
}

/// G38 F2: the point of a tag, from its tip to the body.
pub const TAG_POINT: f64 = 12.0;
/// The body of a tag, to the right of its point.
pub const TAG_BODY: f64 = 58.0;
/// The whole width of a tag, from the tip of its point to the right end of its body.
pub const TAG_W: f64 = TAG_POINT + TAG_BODY;
pub const TAG_H: f64 = 34.0;
/// The thin dark edge around a tag, inside its outline.
pub const TAG_EDGE: f64 = 2.0;
pub const TAG_EDGE_COLOUR: Rgba = [20, 20, 24, 255];
/// The base line of the number of a tag below its top: the letters at 30 px reach from 23 px
/// above it to 1 px below it, so they stand 5 px below the top and 5 px above the bottom.
pub const TAG_BASELINE: f64 = 28.0;

/// G38 F2: the top of the tag of a hit, the same at every step. Each lies below y 341 and above
/// the SWAP button (from y 442). A small tag ends at y 380, above its hunter (its run and reach
/// pictures begin at y 382.03 and lower, the outline not counted); a medium tag begins at y 384,
/// below the upper third of its hunter (that third ends at y 377.9 or lower); a big tag begins at
/// y 346, below the upper third of its hunter (to y 316.8 or lower).
pub fn tag_top(size: HitSize) -> f64 {
    match size {
        HitSize::Small | HitSize::Big => 346.0,
        HitSize::Medium => 384.0,
    }
}

/// G38 F2 with G19 2.6: the x of the tip of the tag of a hit whose left edge is at `hit_left`.
/// While the right end of the tag would pass x 960 it waits with that end at 960, so it is whole
/// on the screen from the first step.
pub fn tag_tip(hit_left: f64) -> f64 {
    hit_left.min(SCREEN_W - TAG_W)
}

/// The shapes of the tag of a hit with its tip at x `tip`: the dark outline (a point and a body)
/// and, inside it by `TAG_EDGE`, the body colour. The inner point is the outer one moved inward
/// by the edge on both slanted sides: its tip lies 2.45 px right of the outer tip, and its upper
/// and lower corners 13.04 px right of it on the lines of the inner body.
fn tag_shapes(tip: f64, top: f64, body: Rgba) -> [Shape; 4] {
    let mid = top + TAG_H / 2.0;
    // The slanted sides run from the tip (0, h/2) to (TAG_POINT, 0) and (TAG_POINT, h); a side
    // moved inward by `TAG_EDGE` meets the middle line `TAG_EDGE / sin` right of the tip and the
    // inner top line `TAG_EDGE` below the outer one further right by the same slope.
    let side = (TAG_POINT * TAG_POINT + (TAG_H / 2.0) * (TAG_H / 2.0)).sqrt();
    let inner_tip = TAG_EDGE * side / (TAG_H / 2.0);
    let inner_corner = inner_tip + TAG_POINT * (TAG_H / 2.0 - TAG_EDGE) / (TAG_H / 2.0);
    [
        Shape::Triangle { a: (tip, mid), b: (tip + TAG_POINT, top), c: (tip + TAG_POINT, top + TAG_H), colour: TAG_EDGE_COLOUR },
        Shape::Rect { x: tip + TAG_POINT, y: top, w: TAG_BODY, h: TAG_H, colour: TAG_EDGE_COLOUR },
        Shape::Triangle {
            a: (tip + inner_tip, mid),
            b: (tip + inner_corner, top + TAG_EDGE),
            c: (tip + inner_corner, top + TAG_H - TAG_EDGE),
            colour: body,
        },
        Shape::Rect { x: tip + TAG_POINT, y: top + TAG_EDGE, w: TAG_BODY - TAG_EDGE, h: TAG_H - 2.0 * TAG_EDGE, colour: body },
    ]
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

/// What the nearest hit would do to the unit in front.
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

/// Steps of one colour of the time text in the last 10 s (0.25 s).
pub const TIME_BLINK_STEPS: u32 = 15;

/// G38 F1: px per tenth of HP on the bars, 1.2 px per HP, the same for both units.
pub const BAR_SCALE: f64 = 0.12;
/// The height of a bar with its edge.
pub const BAR_H: f64 = 26.0;
/// The dark edge around a bar, inside its box.
pub const BAR_EDGE: f64 = 1.0;
/// The white edge at the left end of the red part.
pub const MARK_EDGE: f64 = 2.0;
/// The base line of the HP below the top of the bar: the letters of the digits at 30 px reach
/// from 23 px above their base line to 1 px below it (as the glyph sheets of the game measure
/// them), so they fill the 24 px inside the edge.
pub const HP_BASELINE: f64 = 24.0;

/// px of an amount of HP in tenths on a bar.
pub fn bar_px(tenths: i32) -> f64 {
    f64::from(tenths) * BAR_SCALE
}

/// The width of the black field at the left end of the bar of a unit: as wide as the widest
/// number of the unit needs at 30 px (from 0 to 120 for BIG, to 80 for SMALL; a two-digit number
/// such as 30 is not drawn as wide as 80 but stands further left in its box) with at least 4 px
/// free at each end, and the same at every HP. The test of G38 check 2 holds it against the glyph
/// sheets at every HP.
pub fn field_width(unit: Unit) -> f64 {
    match unit {
        Unit::Big => 60.0,
        Unit::Small => 44.0,
    }
}

/// The top of the bar of a unit, the same at every step, also while it is down. BIG's bar is
/// higher, so the two never overlap; each ends at least 4 px above the highest point of the
/// pictures of its unit (BIG from y 296.49, SMALL from y 336.35 at s_u, ground y 440), and
/// BIG's starts below the point of `will_fall` (y 253 to 263).
pub fn bar_top(unit: Unit) -> f64 {
    match unit {
        Unit::Big => 264.0,
        Unit::Small => 294.0,
    }
}

/// The left end of the bar of a unit from the x of the unit. BIG's bar is centred on it. SMALL's
/// stands 7 px right of centred, so that at rest it stays clear of the picture of BIG in its rows
/// on either side: BIG's pictures reach from 38.21 px left to 54.09 px right of BIG's x there,
/// and the two places are 120 px apart.
pub fn bar_from_x(unit: Unit) -> f64 {
    match unit {
        Unit::Big => -103.0,
        Unit::Small => -64.0,
    }
}

/// The box (x, y, w, h) of the bar of a unit at its drawn place: its edge, its field and the
/// whole length of its full HP.
pub fn bar_box(places: Places, unit: Unit) -> (f64, f64, f64, f64) {
    let w = 2.0 * BAR_EDGE + field_width(unit) + bar_px(unit.full_hp());
    (places.x(unit) + bar_from_x(unit), bar_top(unit), w, BAR_H)
}

/// Where the fill of the bar of a unit starts: the right end of its field.
pub fn fill_start(places: Places, unit: Unit) -> f64 {
    bar_box(places, unit).0 + BAR_EDGE + field_width(unit)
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

/// G38 F1: the bar of a unit. It moves with the unit at the height of `bar_top`; the HP in the
/// field is drawn while the unit stands, and so is the fill. On the unit in front, except in
/// Over, the part that the nearest hit in view would take is red at the right end of the fill,
/// as long as the damage and at most the whole fill (so the whole fill exactly when the hit would
/// make the unit fall), with a white edge at its left end. The unit behind has no such part.
fn push_bar(b: &mut Board, m: &Match, places: Places, unit: Unit) {
    let (x, y, w, h) = bar_box(places, unit);
    let (inner_y, inner_h) = (y + BAR_EDGE, h - 2.0 * BAR_EDGE);
    let start = fill_start(places, unit);
    b.push(Part::Bar(unit), Shape::Rect { x, y, w, h, colour: BAR_EDGE_COLOUR });
    b.push(Part::Field(unit), Shape::Rect { x: x + BAR_EDGE, y: inner_y, w: field_width(unit), h: inner_h, colour: BLACK });
    b.push(Part::Lost(unit), Shape::Rect { x: start, y: inner_y, w: bar_px(unit.full_hp()), h: inner_h, colour: LOST });
    if !m.stands(unit) {
        return;
    }
    let hp = m.hp(unit);
    let fill = bar_px(hp);
    b.push(Part::Fill(unit), Shape::Rect { x: start, y: inner_y, w: fill, h: inner_h, colour: unit_colour(unit) });
    let nearest = m.hits_in_view().first().copied();
    if let (Some(hit), true, false) = (nearest, unit == m.front(), m.phase() == Phase::Over) {
        let red = bar_px(hit.size.damage()).min(fill);
        let left = start + fill - red;
        b.push(Part::Mark(unit), Shape::Rect { x: left, y: inner_y, w: red, h: inner_h, colour: RED });
        b.push(Part::MarkEdge(unit), Shape::Rect { x: left, y: inner_y, w: MARK_EDGE.min(red), h: inner_h, colour: WHITE });
    }
    b.push(
        Part::Hp(unit),
        Shape::Text { text: hp_text(hp), size: HP_SIZE, x: x + BAR_EDGE + field_width(unit) / 2.0, baseline: y + HP_BASELINE, centred: true, colour: WHITE },
    );
}

/// The board of one frame.
pub fn board(v: View) -> Board {
    let m = v.m;
    let preview = v.preview_steps.is_some();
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

    // 5.1 Units, the unit behind first.
    for unit in [m.behind(), m.front()] {
        let x = v.places.x(unit);
        let (w, h) = if m.stands(unit) { block_size(unit) } else { down_size(unit) };
        let left = x - w / 2.0;
        if m.stands(unit) {
            b.push(Part::Body(unit), Shape::Rect { x: left, y: GROUND_Y - h, w, h, colour: unit_colour(unit) });
            if unit == Unit::Small {
                b.push(Part::Head, Shape::Circle { x, y: GROUND_Y - h - 12.0, r: 13.0, colour: unit_colour(unit) });
            }
        } else {
            b.push(Part::Down(unit), Shape::Rect { x: left, y: GROUND_Y - h, w, h, colour: DOWN_GREY });
        }
    }

    // G38 F1, in place of 5.2: a bar over the head of each unit, after both units.
    for unit in [m.behind(), m.front()] {
        push_bar(&mut b, m, v.places, unit);
    }

    // G38 F2, in place of the blocks of 5.3: a tag for every hit in view, over the rings and the
    // button, with its number on it.
    for (i, hit) in m.hits_in_view().iter().enumerate() {
        let tip = tag_tip(hit_left(m.front(), hit.clock - m.clock()));
        let top = tag_top(hit.size);
        for shape in tag_shapes(tip, top, hit_colour(hit.size)) {
            b.push(Part::Hit(i), shape);
        }
        b.push(
            Part::Damage(i),
            Shape::Text {
                text: format!("{MINUS}{}", hit.size.damage() / 10),
                size: DAMAGE_SIZE,
                x: tip + TAG_POINT + TAG_BODY / 2.0,
                baseline: top + TAG_BASELINE,
                centred: true,
                colour: hit_ink(hit.size),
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
/// draws (the minus of G38 F2 only at the step of the numbers of the hits).
pub fn plan() -> Vec<(u16, Vec<char>)> {
    let mut steps: Vec<u16> = TEXT_SIZES.iter().map(|&s| step_for(s)).collect();
    steps.sort_unstable();
    steps.dedup();
    steps
        .into_iter()
        .map(|s| {
            let mut chars: Vec<char> = TEXT_CHARS.chars().collect();
            if s == step_for(DAMAGE_SIZE) {
                chars.push(MINUS);
            }
            (s, chars)
        })
        .collect()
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

/// The parts that must lie inside the screen and do not, with their boxes. With G38 F2 the tag
/// of a hit and its number count from the first step (in place of G19 2.6).
pub fn outside(layout: &Layout, board: &Board) -> Vec<(Part, (f64, f64, f64, f64))> {
    board
        .items
        .iter()
        .filter(|i| i.part.must_be_inside())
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
