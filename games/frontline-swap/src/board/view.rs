//! The picture board of docs/spec/G9_frontline_swap_view.md: the imported pictures on the plain
//! board of G8. A pure part: what to draw comes from the rules state, the two drawn places, the
//! view clock and its marks; the drawing never changes the rules. Files are read and decoded
//! here without a window; the window part only sends them to the graphics card.

use std::path::{Path, PathBuf};

use glyph_sheet::Layout;
use macroquad::prelude::ImageFormat;
use macroquad::texture::Image;

use crate::board::screen::Talk;
use crate::board::words::Label;
use crate::board::{self, at, autoplay_frame, block_size, bounds, unit_colour, Part, Rgba, Shape, View, GROUND_Y, SCREEN_W, WHITE};
use crate::control::{units_of, Control, Press, UNITS_PER_STEP};
use crate::{Autoplayer, Event, HitSize, Match, Phase, Unit, DOWN_STEPS, VIEW_STEPS, WALK_MM};

/// The folder of the imported pictures (G1), as the game reads it while loading.
pub fn art_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../materials/frontline-swap/art")
}

/// What a unit does in a clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Stand,
    Walk,
    Hit,
    Brace,
    Fall,
}

/// The 12 clips of section 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clip {
    BigStand,
    BigWalk,
    BigHit,
    BigBrace,
    BigFall,
    SmallStand,
    SmallWalk,
    SmallHit,
    SmallBrace,
    SmallFall,
    HunterRun,
    HunterReach,
}

impl Clip {
    pub const ALL: [Clip; 12] = [
        Clip::BigStand,
        Clip::BigWalk,
        Clip::BigHit,
        Clip::BigBrace,
        Clip::BigFall,
        Clip::SmallStand,
        Clip::SmallWalk,
        Clip::SmallHit,
        Clip::SmallBrace,
        Clip::SmallFall,
        Clip::HunterRun,
        Clip::HunterReach,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The name of the sheet (`.png`) and of its data file (`.txt`).
    pub fn stem(self) -> &'static str {
        match self {
            Clip::BigStand => "big_stand",
            Clip::BigWalk => "big_walk",
            Clip::BigHit => "big_hit",
            Clip::BigBrace => "big_brace",
            Clip::BigFall => "big_fall",
            Clip::SmallStand => "small_stand",
            Clip::SmallWalk => "small_walk",
            Clip::SmallHit => "small_hit",
            Clip::SmallBrace => "small_brace",
            Clip::SmallFall => "small_fall",
            Clip::HunterRun => "hunter_run",
            Clip::HunterReach => "hunter_reach",
        }
    }

    /// The clip of a unit in a pose.
    pub fn of(unit: Unit, pose: Pose) -> Clip {
        match (unit, pose) {
            (Unit::Big, Pose::Stand) => Clip::BigStand,
            (Unit::Big, Pose::Walk) => Clip::BigWalk,
            (Unit::Big, Pose::Hit) => Clip::BigHit,
            (Unit::Big, Pose::Brace) => Clip::BigBrace,
            (Unit::Big, Pose::Fall) => Clip::BigFall,
            (Unit::Small, Pose::Stand) => Clip::SmallStand,
            (Unit::Small, Pose::Walk) => Clip::SmallWalk,
            (Unit::Small, Pose::Hit) => Clip::SmallHit,
            (Unit::Small, Pose::Brace) => Clip::SmallBrace,
            (Unit::Small, Pose::Fall) => Clip::SmallFall,
        }
    }
}

/// The lines of a data file that this step uses (section 2); all other lines are notes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipData {
    /// Frame count.
    pub n: u32,
    /// Frames per row.
    pub cols: u32,
    /// Cell width and height, in px of the sheet and of the virtual screen.
    pub cell: (f64, f64),
    /// The ground point inside the cell.
    pub anchor: (f64, f64),
    /// How far the planted foot goes back per frame (px; 0 for clips that stand).
    pub step: f64,
}

fn numbers(key: &str, words: &[&str], count: usize) -> Result<Vec<f64>, String> {
    if words.len() != count {
        return Err(format!("{key}: {} numbers, not {count}", words.len()));
    }
    words
        .iter()
        .map(|w| w.parse::<f64>().map_err(|_| format!("{key}: {w:?} is not a number")))
        .collect()
}

fn whole(key: &str, words: &[&str]) -> Result<u32, String> {
    let [w] = words else {
        return Err(format!("{key}: {} numbers, not 1", words.len()));
    };
    w.parse::<u32>().map_err(|_| format!("{key}: {w:?} is not a whole number"))
}

impl ClipData {
    /// Reads `N`, `COLS`, `CELL w h`, `ANCHOR x y` and `STEP`; every other line is a note.
    pub fn parse(text: &str) -> Result<ClipData, String> {
        let (mut n, mut cols, mut cell, mut anchor, mut step) = (None, None, None, None, None);
        for line in text.lines() {
            let mut words = line.split_whitespace();
            let Some(key) = words.next() else {
                continue;
            };
            let rest: Vec<&str> = words.collect();
            match key {
                "N" => n = Some(whole(key, &rest)?),
                "COLS" => cols = Some(whole(key, &rest)?),
                "CELL" => {
                    let v = numbers(key, &rest, 2)?;
                    cell = Some((v[0], v[1]));
                }
                "ANCHOR" => {
                    let v = numbers(key, &rest, 2)?;
                    anchor = Some((v[0], v[1]));
                }
                "STEP" => step = Some(numbers(key, &rest, 1)?[0]),
                _ => {}
            }
        }
        let data = ClipData {
            n: n.ok_or("no N line")?,
            cols: cols.ok_or("no COLS line")?,
            cell: cell.ok_or("no CELL line")?,
            anchor: anchor.ok_or("no ANCHOR line")?,
            step: step.ok_or("no STEP line")?,
        };
        if data.n == 0 || data.cols == 0 || data.cell.0 <= 0.0 || data.cell.1 <= 0.0 {
            return Err(format!("empty clip: {data:?}"));
        }
        Ok(data)
    }

    /// The cell of frame k (taken mod N) on the sheet: x, y, width, height.
    pub fn source(&self, frame: u64) -> (f64, f64, f64, f64) {
        let k = frame % u64::from(self.n);
        let (col, row) = (k % u64::from(self.cols), k / u64::from(self.cols));
        (col as f64 * self.cell.0, row as f64 * self.cell.1, self.cell.0, self.cell.1)
    }

    /// Rows of the sheet that hold frames.
    pub fn rows(&self) -> u32 {
        self.n.div_ceil(self.cols)
    }

    /// Whether the sheet fits the data: CELL width x COLS is the sheet width, and the N frames fit.
    pub fn fits(&self, width: u32, height: u32) -> Result<(), String> {
        let w = self.cell.0 * f64::from(self.cols);
        if (w - f64::from(width)).abs() > 1e-9 {
            return Err(format!("CELL width x COLS is {w}, the sheet is {width} px wide"));
        }
        let h = self.cell.1 * f64::from(self.rows());
        if h > f64::from(height) + 1e-9 {
            return Err(format!("{} rows of {} px need {h} px, the sheet is {height} px high", self.rows(), self.cell.1));
        }
        Ok(())
    }
}

/// The four background layers of section 3, in drawing order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Wall,
    Glow,
    Ground,
    Crease,
}

impl Layer {
    pub const ALL: [Layer; 4] = [Layer::Wall, Layer::Glow, Layer::Ground, Layer::Crease];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn file(self) -> &'static str {
        match self {
            Layer::Wall => "bg8_wall.png",
            Layer::Glow => "bg8_glow.png",
            Layer::Ground => "bg8_ground_m.png",
            Layer::Crease => "bg8_crease.png",
        }
    }

    /// The top and the height of each layer. G26 2.1, in place of the row of `bg8_wall.png` in
    /// G9 section 3: the wall picture of G26 is drawn from y 0, 440 px high, so the background
    /// reaches the top of the screen (it was y 200, 240 px high, with the plain colour above).
    pub fn top(self) -> f64 {
        match self {
            Layer::Wall => 0.0,
            Layer::Glow => 404.0,
            Layer::Ground => 440.0,
            Layer::Crease => 433.0,
        }
    }

    pub fn height(self) -> f64 {
        match self {
            Layer::Wall => 440.0,
            Layer::Glow => 32.0,
            Layer::Ground => 100.0,
            Layer::Crease => 14.0,
        }
    }

    /// How it moves with the distance: the ground x 1, the wall x 0.45, the others not.
    pub fn moves(self) -> f64 {
        match self {
            Layer::Wall => 0.45,
            Layer::Glow | Layer::Crease => 0.0,
            Layer::Ground => 1.0,
        }
    }
}

/// The mean grey (the mean of red, green and blue, 0 to 255) of rows `y0..y1` of an RGBA
/// picture `width` px wide.
pub fn mean_grey(bytes: &[u8], width: usize, y0: usize, y1: usize) -> f64 {
    let rows = &bytes[(y0 * width * 4).min(bytes.len())..(y1 * width * 4).min(bytes.len())];
    let px = rows.len() / 4;
    if px == 0 {
        return 0.0;
    }
    let sum: u64 = rows.chunks_exact(4).map(|p| u64::from(p[0]) + u64::from(p[1]) + u64::from(p[2])).sum();
    sum as f64 / 3.0 / px as f64
}

/// What loaded: the data of all 12 clips (or none), the pixel size of each layer that loaded,
/// and whether one-colour drawing is there.
#[derive(Clone, Debug, PartialEq)]
pub struct Art {
    pub clips: Option<Vec<ClipData>>,
    pub layers: [Option<(u32, u32)>; 4],
    pub one_colour: bool,
}

impl Art {
    /// Nothing loaded: the board of G8.
    pub fn none() -> Art {
        Art { clips: None, layers: [None; 4], one_colour: false }
    }

    pub fn clip(&self, c: Clip) -> Option<&ClipData> {
        self.clips.as_ref().map(|v| &v[c.index()])
    }

    /// The lit background: at least one layer loaded.
    pub fn lit(&self) -> bool {
        self.layers.iter().any(Option::is_some)
    }

    /// The width of one tile of a layer scaled to its height, the picture's shape kept.
    pub fn tile_width(&self, layer: Layer) -> Option<f64> {
        self.layers[layer.index()].map(|(w, h)| f64::from(w) * layer.height() / f64::from(h))
    }
}

/// The files as read from a folder: the data and the decoded pictures, without a window.
pub struct Loaded {
    pub art: Art,
    /// The 12 sheets in the order of `Clip::ALL` (empty when any clip failed).
    pub clip_images: Vec<Image>,
    pub layer_images: [Option<Image>; 4],
    /// One line per file that could not be loaded.
    pub problems: Vec<String>,
}

/// The names of every file of sections 2 and 3 (as under the art folder of `materials/`).
pub fn art_files() -> Vec<String> {
    let mut out = Vec::new();
    for clip in Clip::ALL {
        out.push(format!("{}.png", clip.stem()));
        out.push(format!("{}.txt", clip.stem()));
    }
    out.extend(Layer::ALL.iter().map(|l| l.file().to_string()));
    out
}

/// The font of the game, under `materials/`.
pub const FONT_FILE: &str = "font/c9_ko_subset.otf";
/// The folder of the pictures under `materials/`.
pub const ART_FOLDER: &str = "frontline-swap/art";
/// The license texts that go next to the files they cover: (path under `assets/` of the web
/// page, path under `materials/`).
pub const LICENSE_FILES: [(&str, &str); 3] = [
    ("font/LICENSE_OFL_noto_sans_cjk.txt", "licenses/LICENSE_OFL_noto_sans_cjk.txt"),
    ("sound/LICENSE_kenney_rpg.txt", "licenses/LICENSE_kenney_rpg.txt"),
    ("sound/LICENSE_kenney_impact.txt", "licenses/LICENSE_kenney_impact.txt"),
];

/// Every file of `web/frontline-swap/assets/` (G10b section 1): (path under `assets/`, path
/// under `materials/`). The font, the pictures, the sounds and the license texts.
pub fn web_assets() -> Vec<(String, String)> {
    let mut out = vec![(FONT_FILE.to_string(), FONT_FILE.to_string())];
    for name in art_files() {
        let p = format!("{ART_FOLDER}/{name}");
        out.push((p.clone(), p));
    }
    for name in crate::board::sound::FILES {
        let p = format!("sound/{name}");
        out.push((p.clone(), p));
    }
    out.extend(LICENSE_FILES.iter().map(|(a, m)| (a.to_string(), m.to_string())));
    out
}

/// Gives the bytes of a file of the art folder by its name; the error is the reason.
type Get<'a> = dyn FnMut(&str) -> Result<Vec<u8>, String> + 'a;

fn read_png(get: &mut Get, name: &str) -> Result<Image, String> {
    let bytes = get(name).map_err(|e| format!("{name}: {e}"))?;
    Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).map_err(|e| format!("{name}: {e:?}"))
}

fn load_clip(get: &mut Get, clip: Clip) -> Result<(ClipData, Image), String> {
    let sheet = read_png(get, &format!("{}.png", clip.stem()))?;
    let txt = format!("{}.txt", clip.stem());
    let bytes = get(&txt).map_err(|e| format!("{txt}: {e}"))?;
    let text = String::from_utf8(bytes).map_err(|e| format!("{txt}: {e}"))?;
    let data = ClipData::parse(&text).map_err(|e| format!("{txt}: {e}"))?;
    data.fits(u32::from(sheet.width), u32::from(sheet.height)).map_err(|e| format!("{}: {e}", clip.stem()))?;
    Ok((data, sheet))
}

/// Reads and decodes every file of section 2 and 3 from `dir`. A file that cannot be loaded
/// is noted; the game goes on as section 1 says.
pub fn load_art(dir: &Path) -> Loaded {
    load_art_with(&mut |name: &str| std::fs::read(dir.join(name)).map_err(|e| e.to_string()))
}

/// The same with the bytes of each file given by `get` (the web page fetches them first).
pub fn load_art_with(get: &mut Get) -> Loaded {
    let mut problems = Vec::new();
    let mut clips = Vec::new();
    let mut clip_images = Vec::new();
    for clip in Clip::ALL {
        match load_clip(get, clip) {
            Ok((data, image)) => {
                clips.push(data);
                clip_images.push(image);
            }
            Err(e) => problems.push(e),
        }
    }
    let all_clips = clips.len() == Clip::ALL.len();
    if !all_clips {
        clip_images.clear();
    }
    let mut layers = [None; 4];
    // Every layer as it is in its file: no layer gets a factor on its colours (G26 2.1, in place
    // of the factor of G19 2.7 on the wall).
    let layer_images: [Option<Image>; 4] = std::array::from_fn(|i| match read_png(get, Layer::ALL[i].file()) {
        Ok(image) if image.width > 0 && image.height > 0 => {
            layers[i] = Some((u32::from(image.width), u32::from(image.height)));
            Some(image)
        }
        Ok(_) => {
            problems.push(format!("{}: empty picture", Layer::ALL[i].file()));
            None
        }
        Err(e) => {
            problems.push(e);
            None
        }
    });
    Loaded {
        art: Art { clips: all_clips.then_some(clips), layers, one_colour: true },
        clip_images,
        layer_images,
        problems,
    }
}

/// Ticks of the hit clip after a strike.
pub const HIT_TICKS: u64 = 10;
/// Ticks of the brace clip after a blocked big hit.
pub const BRACE_TICKS: u64 = 24;
/// Ticks of the red tint after a strike.
pub const TINT_TICKS: u64 = 15;
/// Ticks of the ring of a blocked big hit.
pub const RING_TICKS: u64 = 36;

fn slot(unit: Unit) -> usize {
    match unit {
        Unit::Big => 0,
        Unit::Small => 1,
    }
}

/// The view clock (real time in 1/60 s, running in every phase) and its marks: the tick at
/// which each unit was last struck and last took a blocked big hit, in the match on the screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    units: u64,
    tick: u64,
    struck: [Option<u64>; 2],
    blocked: [Option<u64>; 2],
    /// The match on the screen: the preview loop, or none, and the replays of the real match.
    source: Option<(Option<u32>, u64)>,
    /// Entries of that match's log already seen.
    seen: usize,
}

impl Look {
    pub fn new() -> Look {
        Look::default()
    }

    /// A look as given, for tests: the view clock and the ticks of the marks ([BIG, SMALL]).
    pub fn given(tick: u64, struck: [Option<u64>; 2], blocked: [Option<u64>; 2]) -> Look {
        Look { units: tick * UNITS_PER_STEP, tick, struck, blocked, source: None, seen: 0 }
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Ticks since the unit was last struck.
    pub fn struck_ago(&self, unit: Unit) -> Option<u64> {
        self.struck[slot(unit)].map(|t| self.tick.saturating_sub(t))
    }

    /// Ticks since the unit last took a blocked big hit.
    pub fn blocked_ago(&self, unit: Unit) -> Option<u64> {
        self.blocked[slot(unit)].map(|t| self.tick.saturating_sub(t))
    }

    /// After a frame of the control: the clock goes on by the frame's real time, then the
    /// events of the steps of that frame are marked at the new tick. A new match on the screen
    /// (the preview starting a loop again, the end of the preview, a replay) starts the marks
    /// again.
    pub fn frame(&mut self, seconds: f64, c: &Control) {
        self.watch(seconds, View::of(c).m, (c.preview().map(|p| p.loops()), c.replays()));
    }

    /// The same for a match on the screen without the control: `key` names the match (the
    /// preview loop or none, and the replays); a new key starts the marks again.
    pub fn watch(&mut self, seconds: f64, m: &Match, key: (Option<u32>, u64)) {
        self.units += units_of(seconds);
        self.tick = self.units / UNITS_PER_STEP;
        if self.source != Some(key) {
            self.source = Some(key);
            self.seen = 0;
            self.struck = [None; 2];
            self.blocked = [None; 2];
        }
        let log = m.log();
        for &(_, e) in log.get(self.seen..).unwrap_or(&[]) {
            match e {
                Event::Landed { unit, .. } => self.struck[slot(unit)] = Some(self.tick),
                Event::Blocked { unit, .. } => self.blocked[slot(unit)] = Some(self.tick),
                _ => {}
            }
        }
        self.seen = log.len();
    }
}

/// The fall clip's frame with L steps left down (4.1, with the 240 steps of G27 2.3): 240 - L
/// while below 24, then 24 (lying) until L = 30, then 54 - L (standing up).
pub fn fall_frame(left: u32) -> u64 {
    let gone = u64::from(DOWN_STEPS.saturating_sub(left));
    if gone < 24 {
        gone
    } else if left >= 30 {
        24
    } else {
        54 - u64::from(left)
    }
}

/// The one scale s_u of all unit clips (G19 2.8, in place of "Units use s = 1" of G9 section 2),
/// the same for both units, as a ratio so that the walk frame is a whole number exactly.
pub const UNIT_SCALE_NUM: u64 = 13;
pub const UNIT_SCALE_DEN: u64 = 10;
pub const UNIT_SCALE: f64 = UNIT_SCALE_NUM as f64 / UNIT_SCALE_DEN as f64;

/// The walk frame at a distance (G19 2.8, in place of the walk row of G9 4.1): the whole part
/// of (ground px walked) / (`STEP` x s_u). Both walk clips have `STEP` 2.4, the ground px of one
/// walking step of 60 mm, so it is the walking steps x den / num, in whole numbers.
pub fn walk_frame(mm: u64) -> u64 {
    mm * UNIT_SCALE_DEN / (WALK_MM * UNIT_SCALE_NUM)
}

/// Which clip a unit shows and its frame before the clip's frame count is applied: the first
/// row of the table of 4.1 that fits (the walk row by `walk_frame`).
pub fn unit_pose(m: &Match, unit: Unit, look: &Look) -> (Pose, u64) {
    let left = m.down_time(unit);
    if left > 0 {
        return (Pose::Fall, fall_frame(left));
    }
    if let Some(a) = look.struck_ago(unit).filter(|&a| a < HIT_TICKS) {
        return (Pose::Hit, a);
    }
    if let Some(a) = look.blocked_ago(unit).filter(|&a| a < BRACE_TICKS) {
        return (Pose::Brace, a);
    }
    if m.both_stand() && m.phase() == Phase::Walking && m.crossing() == 0 {
        return (Pose::Walk, walk_frame(m.distance()));
    }
    (Pose::Stand, look.tick())
}

/// The frame drawn: taken mod N; the brace clip stops at its last frame.
pub fn frame_of(pose: Pose, raw: u64, data: &ClipData) -> u64 {
    let n = u64::from(data.n);
    if pose == Pose::Brace {
        raw.min(n - 1)
    } else {
        raw % n
    }
}

/// px walked per metre.
pub const PX_PER_M: f64 = 40.0;

/// How far the ground has moved left at a distance: 40 px per metre.
pub fn ground_shift(mm: u64) -> f64 {
    mm as f64 * PX_PER_M / 1000.0
}

/// The left edges of the tiles of a layer that cover x 0..960 at a distance.
pub fn layer_tiles(layer: Layer, tile_w: f64, mm: u64) -> Vec<f64> {
    let shift = ground_shift(mm) * layer.moves();
    let mut x = -shift.rem_euclid(tile_w);
    let mut xs = Vec::new();
    while x < SCREEN_W {
        xs.push(x);
        x += tile_w;
    }
    xs
}

/// The tiles of every layer that loaded at a distance, in drawing order (section 3): each at
/// its top and height, side by side over x 0..960.
pub fn layer_pictures(art: &Art, mm: u64) -> Vec<Picture> {
    let mut out = Vec::new();
    for layer in Layer::ALL {
        if let Some(tw) = art.tile_width(layer) {
            for x in layer_tiles(layer, tw, mm) {
                out.push(Picture { what: What::Layer(layer), draw: Draw::Tile { layer, x, y: layer.top(), w: tw, h: layer.height() } });
            }
        }
    }
    out
}

/// The background alone at a distance, for the checks of G26 2.1: the plain colour of the G8
/// board, then the tiles of every layer that loaded, as `picture_board` draws them (no units,
/// words or HUD).
pub fn background_pictures(art: &Art, mm: u64) -> Pictures {
    let c = crate::control::Control::new(crate::DEFAULT_SEED);
    let g8 = board::board(View::of(&c));
    let mut items: Vec<Picture> = g8
        .items
        .iter()
        .filter(|i| i.part == Part::Background)
        .map(|i| Picture { what: What::G8(Part::Background), draw: Draw::Shape(i.shape.clone()) })
        .collect();
    items.extend(layer_pictures(art, mm));
    Pictures { items, plain: false }
}

/// G26 2.1: five distances spread evenly over one tile of the wall layer (the distance over
/// which the wall moves by one tile width), from 0 on, to the nearest mm. Empty when the wall
/// did not load.
pub fn background_check_distances(art: &Art) -> Vec<u64> {
    let Some(tw) = art.tile_width(Layer::Wall) else {
        return Vec::new();
    };
    let tile_mm = tw / (PX_PER_M / 1000.0 * Layer::Wall.moves());
    (0..5).map(|k| (tile_mm * f64::from(k) / 5.0).round() as u64).collect()
}

/// The rows of the checks of G26 2.1: from y 0 to y 395.
pub const BACKGROUND_CHECK_ROWS: usize = 396;

/// G26 2.1: the measurements of a picture of the background alone (RGBA, top row first).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BackgroundMeasure {
    /// The largest difference of the mean grey of a row and of the row below it, for the rows
    /// from y 0 to y 395 (at most 2), and the upper row of that pair.
    pub largest_step: f64,
    pub step_row: usize,
    /// The mean grey over y 205 to 395 (at least 50).
    pub mean: f64,
    /// The rows from y 0 to y 395 with the plain colour from edge to edge (none).
    pub plain_rows: usize,
}

impl BackgroundMeasure {
    pub fn of(bytes: &[u8], width: usize) -> BackgroundMeasure {
        let row = |y: usize| mean_grey(bytes, width, y, y + 1);
        let (mut largest_step, mut step_row) = (0.0, 0);
        for y in 0..BACKGROUND_CHECK_ROWS {
            let d = (row(y) - row(y + 1)).abs();
            if d > largest_step {
                (largest_step, step_row) = (d, y);
            }
        }
        let plain = board::BACKGROUND;
        let plain_rows = (0..BACKGROUND_CHECK_ROWS)
            .filter(|&y| bytes[y * width * 4..(y + 1) * width * 4].chunks_exact(4).all(|p| p[..3] == plain[..3]))
            .count();
        BackgroundMeasure { largest_step, step_row, mean: mean_grey(bytes, width, 205, BACKGROUND_CHECK_ROWS), plain_rows }
    }

    pub fn ok(&self) -> bool {
        self.largest_step <= 2.0 && self.mean >= 50.0 && self.plain_rows == 0
    }

    pub fn line(&self) -> String {
        format!(
            "largest difference of the mean grey of two rows {:.2} (rows {} and {}; at most 2), mean grey over y 205..395 {:.1} (at least 50), rows of the plain colour {} (none){}",
            self.largest_step,
            self.step_row,
            self.step_row + 1,
            self.mean,
            self.plain_rows,
            if self.ok() { "" } else { " BEYOND A LIMIT" }
        )
    }
}

/// The height of a hunter: it tells the damage.
pub fn hunter_height(size: HitSize) -> f64 {
    match size {
        HitSize::Big => 185.0,
        HitSize::Medium => 96.0,
        HitSize::Small => 58.0,
    }
}

/// The scale of both hunter clips: the height over the cell height of `hunter_run`.
pub fn hunter_scale(size: HitSize, run: &ClipData) -> f64 {
    hunter_height(size) / run.cell.1
}

/// The ground point x of a hunter behind a hit block with this left edge.
pub fn hunter_x(hit_left: f64, s: f64, run: &ClipData) -> f64 {
    hit_left + 26.0 + 0.30 * run.cell.0 * s
}

/// The last steps before landing in which a hunter reaches.
pub const REACH_STEPS: u32 = 6;
/// The px over the ground for which the run clip is played per step.
pub const RUN_PX_PER_STEP: f64 = 2.5;

/// The clip and frame of a hunter `steps_before` steps before its hit lands.
pub fn hunter_pose(steps_before: u32, s: f64, run: &ClipData) -> (Clip, u64) {
    if steps_before > REACH_STEPS {
        let e = VIEW_STEPS.saturating_sub(steps_before);
        (Clip::HunterRun, (f64::from(e) * RUN_PX_PER_STEP / (run.step * s)).floor() as u64)
    } else {
        (Clip::HunterReach, 0)
    }
}

/// The faint warm light on units and hunters: (1.0, 0.93, 0.86).
pub const WARM: Rgba = [255, 237, 219, 255];
/// A unit for 15 ticks after it was struck.
pub const STRUCK: Rgba = [255, 140, 140, 255];
/// The one colour of a hunter's outline (drawn at 90%).
pub const OUTLINE: Rgba = [255, 196, 130, 255];
pub const OUTLINE_SHARE: f64 = 0.90;
/// The eight moves of the outline.
pub const OUTLINE_MOVES: [(f64, f64); 8] =
    [(-3.0, 0.0), (3.0, 0.0), (0.0, -3.0), (0.0, 3.0), (-2.0, -2.0), (2.0, -2.0), (-2.0, 2.0), (2.0, 2.0)];
/// The ground shade: very dark brown, three ellipses.
pub const SHADE: Rgba = [6, 3, 3, 255];
pub const SHADE_Y: f64 = 444.0;
/// (share of the half width, half height, opacity) of the three ellipses.
pub const SHADE_RINGS: [(f64, f64, f64); 3] = [(1.0, 7.0, 0.39), (0.72, 5.0, 0.45), (0.45, 3.0, 0.51)];
/// The halo: orange, about 13% in the middle, 0 at the edge.
pub const HALO: Rgba = [255, 128, 48, 255];
pub const HALO_SHARE: f64 = 0.13;
/// Hit blocks are 70% opaque.
pub const HIT_SHARE: f64 = 0.70;
/// The plate behind the damage digits: black 60%.
pub const PLATE: Rgba = [0, 0, 0, 255];
pub const PLATE_SHARE: f64 = 0.60;
/// The ring of a blocked big hit.
pub const BLOCK_RING: Rgba = [255, 217, 0, 255];
/// The name tags: 22 px, black, base line 483, plate y 464..488.
pub const TAG_SIZE: f64 = 22.0;
pub const TAG_TEXT: Rgba = [0, 0, 0, 255];

/// Who a halo or a ground shade belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Unit(Unit),
    /// The hunter of a hit in view, nearest first.
    Hunter(usize),
}

/// What a picture item is, for the tests and the checks of the pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// A shape of the G8 board, as it is (hit blocks at 70%).
    G8(Part),
    Layer(Layer),
    Halo(Owner),
    Shade(Owner),
    Unit(Unit),
    TagPlate(Unit),
    Tag(Unit),
    Outline(usize),
    Hunter(usize),
    DamagePlate(usize),
    BlockRing(Unit),
    /// A line of words (G10a), by its key.
    Word(&'static str),
    /// A box or band under words (G10a), by the key of its words.
    WordBox(&'static str),
}

impl What {
    /// Panels, columns, numbers and name tags: they must lie inside the screen.
    pub fn must_be_inside(self) -> bool {
        match self {
            What::G8(p) => p.must_be_inside(),
            What::TagPlate(_) | What::Tag(_) | What::DamagePlate(_) | What::Word(_) | What::WordBox(_) => true,
            _ => false,
        }
    }
}

/// One frame of a clip: the cell on the sheet, the box on the screen, the colour it is
/// multiplied by, and whether it is drawn as one colour (the outline).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sprite {
    pub clip: Clip,
    pub frame: u64,
    pub source: (f64, f64, f64, f64),
    pub dest: (f64, f64, f64, f64),
    pub colour: Rgba,
    pub one_colour: bool,
}

impl Sprite {
    /// Frame k of a clip with its ground point at (x, y) and scale s: the cell's top left at
    /// (x, y) - ANCHOR x s, its size CELL x s. Nothing is flipped.
    pub fn at(data: &ClipData, clip: Clip, frame: u64, ground: (f64, f64), s: f64, colour: Rgba, one_colour: bool) -> Sprite {
        Sprite {
            clip,
            frame,
            source: data.source(frame),
            dest: (ground.0 - data.anchor.0 * s, ground.1 - data.anchor.1 * s, data.cell.0 * s, data.cell.1 * s),
            colour,
            one_colour,
        }
    }
}

/// The non-transparent part (alpha above 0) of every frame of every clip, as (x0, y0, x1, y1)
/// in px of its cell, or none for an empty frame; by `Clip::index`, then by frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Opaque {
    pub frames: Vec<Vec<Option<(f64, f64, f64, f64)>>>,
}

/// The non-transparent part of frame k of a clip on its sheet, in px of the cell.
pub fn opaque_box(sheet: &Image, data: &ClipData, frame: u64) -> Option<(f64, f64, f64, f64)> {
    let (sx, sy, cw, ch) = data.source(frame);
    let (sx, sy, cw, ch) = (sx as usize, sy as usize, cw as usize, ch as usize);
    let width = usize::from(sheet.width);
    let mut found: Option<(usize, usize, usize, usize)> = None;
    for y in 0..ch {
        for x in 0..cw {
            let i = ((sy + y) * width + sx + x) * 4 + 3;
            if sheet.bytes.get(i).is_some_and(|&a| a > 0) {
                found = Some(match found {
                    None => (x, y, x + 1, y + 1),
                    Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1)),
                });
            }
        }
    }
    found.map(|(x0, y0, x1, y1)| (x0 as f64, y0 as f64, x1 as f64, y1 as f64))
}

impl Opaque {
    /// From the sheets as read (none when a clip did not load).
    pub fn of(loaded: &Loaded) -> Option<Opaque> {
        let clips = loaded.art.clips.as_ref()?;
        let frames = clips
            .iter()
            .zip(&loaded.clip_images)
            .map(|(data, sheet)| (0..u64::from(data.n)).map(|k| opaque_box(sheet, data, k)).collect())
            .collect();
        Some(Opaque { frames })
    }

    /// The non-transparent part of a sprite on the screen (x, y, w, h).
    pub fn on_screen(&self, s: &Sprite, data: &ClipData) -> Option<(f64, f64, f64, f64)> {
        let (x0, y0, x1, y1) = (*self.frames.get(s.clip.index())?.get(s.frame as usize)?)?;
        let scale = s.dest.2 / data.cell.0;
        Some((s.dest.0 + x0 * scale, s.dest.1 + y0 * scale, (x1 - x0) * scale, (y1 - y0) * scale))
    }
}

/// The height share of a unit (G19 2.8): the lowest height of the non-transparent part of its
/// `*_walk` and `*_stand` frames drawn at s_u, with that frame, over the full column height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeightShare {
    pub unit: Unit,
    pub clip: Clip,
    pub frame: u64,
    pub lowest: f64,
    pub column: f64,
    pub share: f64,
}

/// The height share of both units, BIG first.
pub fn height_shares(opaque: &Opaque) -> Vec<HeightShare> {
    Unit::BOTH
        .iter()
        .map(|&unit| {
            let mut low: Option<(Clip, u64, f64)> = None;
            for pose in [Pose::Walk, Pose::Stand] {
                let c = Clip::of(unit, pose);
                for (k, b) in opaque.frames[c.index()].iter().enumerate() {
                    let h = b.map_or(0.0, |(_, y0, _, y1)| (y1 - y0) * UNIT_SCALE);
                    if low.is_none_or(|(_, _, l)| h < l) {
                        low = Some((c, k as u64, h));
                    }
                }
            }
            let (clip, frame, lowest) = low.expect("the walk and stand clips have frames");
            let column = board::px(unit.full_hp());
            HeightShare { unit, clip, frame, lowest, column, share: lowest / column }
        })
        .collect()
}

/// The least share of the full column height that every unit frame reaches (G19 2.8).
pub const HEIGHT_SHARE: f64 = 0.7;

#[derive(Clone, Debug, PartialEq)]
pub enum Draw {
    Shape(Shape),
    /// One tile of a layer: the whole picture scaled into the box.
    Tile { layer: Layer, x: f64, y: f64, w: f64, h: f64 },
    Sprite(Sprite),
    /// A flat ellipse with half width `rx` and half height `ry`.
    Ellipse { x: f64, y: f64, rx: f64, ry: f64, colour: Rgba },
    /// An ellipse at `colour` in the middle, falling to nothing at its edge.
    Halo { x: f64, y: f64, rx: f64, ry: f64, colour: Rgba },
    /// A line of words from the glyph sheets (G10a).
    Label(Label),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub what: What,
    pub draw: Draw,
}

/// The items of one frame in drawing order. `plain`: the board of G8 (a clip did not load).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pictures {
    pub items: Vec<Picture>,
    pub plain: bool,
}

impl Pictures {
    fn push(&mut self, what: What, draw: Draw) {
        self.items.push(Picture { what, draw });
    }

    pub fn find(&self, what: What) -> Option<&Draw> {
        self.items.iter().find(|i| i.what == what).map(|i| &i.draw)
    }

    pub fn all(&self, what: What) -> Vec<&Draw> {
        self.items.iter().filter(|i| i.what == what).map(|i| &i.draw).collect()
    }

    pub fn sprite(&self, what: What) -> Option<&Sprite> {
        match self.find(what) {
            Some(Draw::Sprite(s)) => Some(s),
            _ => None,
        }
    }

    /// The place of the first item of each kind, for order checks.
    pub fn position(&self, what: What) -> Option<usize> {
        self.items.iter().position(|i| i.what == what)
    }
}

/// The T of a unit's halo (G19 2.8, in place of G9 4.3): block height x s_u + 6, or 0.6 x block
/// width x s_u when it is down.
pub fn unit_halo_t(unit: Unit, stands: bool) -> f64 {
    let (w, h) = block_size(unit);
    if stands {
        h * UNIT_SCALE + 6.0
    } else {
        0.6 * w * UNIT_SCALE
    }
}

/// The w of a unit's ground shade: 0.55 x block width, or 0.6 x block height when it is down.
pub fn unit_shade_w(unit: Unit, stands: bool) -> f64 {
    let (w, h) = block_size(unit);
    if stands {
        0.55 * w
    } else {
        0.6 * h
    }
}

fn halo(p: &mut Pictures, owner: Owner, x: f64, t: f64) {
    p.push(
        What::Halo(owner),
        Draw::Halo { x, y: GROUND_Y - 0.45 * t, rx: 0.42 * t + 4.0, ry: 0.55 * t + 4.0, colour: at(HALO, HALO_SHARE) },
    );
}

fn shade(p: &mut Pictures, owner: Owner, x: f64, w: f64) {
    for (share_w, ry, share) in SHADE_RINGS {
        p.push(What::Shade(owner), Draw::Ellipse { x, y: SHADE_Y, rx: w * share_w, ry, colour: at(SHADE, share) });
    }
}

/// Whether two boxes (x, y, w, h) meet or overlap.
pub fn boxes_meet(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    a.0 <= b.0 + b.2 && b.0 <= a.0 + a.2 && a.1 <= b.1 + b.3 && b.1 <= a.1 + a.3
}

/// The picture board of one frame: a pure function of the rules state, the two drawn places,
/// the view clock with its marks, what loaded, and the glyph layout (for the widths of the
/// name tags and the plates).
pub fn picture_board(v: View, look: &Look, art: &Art, layout: &Layout) -> Pictures {
    let g8 = board::board(v);
    let mut p = Pictures::default();
    let copy = |p: &mut Pictures, part: Part| {
        for item in g8.items.iter().filter(|i| i.part == part) {
            p.push(What::G8(part), Draw::Shape(item.shape.clone()));
        }
    };

    // A clip that did not load: the whole board of G8, never a mix.
    let Some(clips) = art.clips.as_ref() else {
        p.plain = true;
        for item in &g8.items {
            p.push(What::G8(item.part), Draw::Shape(item.shape.clone()));
        }
        return p;
    };
    let clip = |c: Clip| &clips[c.index()];
    let m = v.m;
    let lit = art.lit();
    let outline = lit && art.one_colour;
    let light = if lit { WARM } else { WHITE };

    // Section 3: the plain colour, then the layers that loaded; with none, the G8 ground.
    copy(&mut p, Part::Background);
    if lit {
        p.items.extend(layer_pictures(art, m.distance()));
    } else {
        copy(&mut p, Part::Ground);
        copy(&mut p, Part::Dash);
    }
    // The dark layer of the preview, the button and the rings, as in G8.
    for part in [Part::PreviewShade, Part::Button, Part::ButtonEdge, Part::Arrow, Part::Ring] {
        copy(&mut p, part);
    }

    // Section 4: the units, the one further left first, each with its column.
    let mut units = [m.behind(), m.front()];
    units.sort_by(|a, b| v.places.x(*a).total_cmp(&v.places.x(*b)));
    for unit in units {
        let x = v.places.x(unit);
        let stands = m.stands(unit);
        if lit {
            halo(&mut p, Owner::Unit(unit), x, unit_halo_t(unit, stands));
            shade(&mut p, Owner::Unit(unit), x, unit_shade_w(unit, stands));
        }
        let (pose, raw) = unit_pose(m, unit, look);
        let c = Clip::of(unit, pose);
        let data = clip(c);
        let colour = if look.struck_ago(unit).is_some_and(|a| a < TINT_TICKS) { STRUCK } else { light };
        p.push(What::Unit(unit), Draw::Sprite(Sprite::at(data, c, frame_of(pose, raw, data), (x, GROUND_Y), UNIT_SCALE, colour, false)));
        if stands {
            let name = unit.name();
            let w = board::text_width(layout, name, TAG_SIZE) + 10.0;
            p.push(What::TagPlate(unit), Draw::Shape(Shape::Rect { x: x - w / 2.0, y: 464.0, w, h: 24.0, colour: unit_colour(unit) }));
            p.push(
                What::Tag(unit),
                Draw::Shape(Shape::Text { text: name.to_string(), size: TAG_SIZE, x, baseline: 483.0, centred: true, colour: TAG_TEXT }),
            );
        }
        for part in [Part::Column(unit), Part::Fill(unit), Part::Mark(unit), Part::ColumnEdge(unit), Part::Hp(unit)] {
            copy(&mut p, part);
        }
    }
    // G19 2.8: no unit picture covers a number. While the units pass each other, the picture of
    // the unit drawn second can reach the number above the column of the first; that number is
    // then drawn once more, over it.
    if let (Some(Draw::Sprite(s)), Some(hp)) = (p.find(What::Unit(units[1])), g8.find(Part::Hp(units[0]))) {
        if bounds(layout, hp).is_some_and(|b| boxes_meet(s.dest, b)) {
            copy(&mut p, Part::Hp(units[0]));
        }
    }

    // Section 5: a hunter behind every hit in view, nearest first.
    let run = clip(Clip::HunterRun);
    for (i, hit) in m.hits_in_view().iter().enumerate() {
        let before = hit.clock - m.clock();
        let t = hunter_height(hit.size);
        let s = t / run.cell.1;
        let x = hunter_x(board::hit_left(m.front(), before), s, run);
        if lit {
            halo(&mut p, Owner::Hunter(i), x, t);
            shade(&mut p, Owner::Hunter(i), x, 0.22 * t);
        }
        let (c, raw) = hunter_pose(before, s, run);
        let data = clip(c);
        let frame = raw % u64::from(data.n);
        if outline {
            for (dx, dy) in OUTLINE_MOVES {
                let o = Sprite::at(data, c, frame, (x + dx, GROUND_Y + dy), s, at(OUTLINE, OUTLINE_SHARE), true);
                p.push(What::Outline(i), Draw::Sprite(o));
            }
        }
        p.push(What::Hunter(i), Draw::Sprite(Sprite::at(data, c, frame, (x, GROUND_Y), s, light, false)));
        for item in g8.items.iter().filter(|it| it.part == Part::Hit(i)) {
            let mut shape = item.shape.clone();
            if let Shape::Rect { colour, .. } = &mut shape {
                *colour = at(*colour, HIT_SHARE);
            }
            p.push(What::G8(Part::Hit(i)), Draw::Shape(shape));
        }
        if outline {
            if let Some((bx, by, bw, bh)) = g8.find(Part::Damage(i)).and_then(|d| bounds(layout, d)) {
                p.push(
                    What::DamagePlate(i),
                    Draw::Shape(Shape::Rect { x: bx - 3.0, y: by - 2.0, w: bw + 6.0, h: bh + 4.0, colour: at(PLATE, PLATE_SHARE) }),
                );
            }
        }
        copy(&mut p, Part::Damage(i));
    }

    // Section 6: the ring of a blocked big hit.
    for unit in Unit::BOTH {
        if let Some(a) = look.blocked_ago(unit).filter(|&a| a < RING_TICKS) {
            let f = a as f64 / RING_TICKS as f64;
            p.push(
                What::BlockRing(unit),
                Draw::Shape(Shape::Ring { x: v.places.x(unit), y: 380.0, r: 20.0 + 156.0 * f, thickness: 10.0, colour: at(BLOCK_RING, 1.0 - f) }),
            );
        }
    }

    // Distance, time and the finger of the preview, as in G8.
    for part in [Part::Distance, Part::TimeTrack, Part::TimeBar, Part::Time, Part::Finger, Part::FingerRing] {
        copy(&mut p, part);
    }
    p
}

/// The box (x, y, w, h) of an item that must lie inside the screen.
pub fn picture_bounds(layout: &Layout, draw: &Draw) -> Option<(f64, f64, f64, f64)> {
    match draw {
        Draw::Shape(s) => bounds(layout, s),
        Draw::Tile { x, y, w, h, .. } => Some((*x, *y, *w, *h)),
        Draw::Sprite(s) => Some(s.dest),
        Draw::Ellipse { x, y, rx, ry, .. } | Draw::Halo { x, y, rx, ry, .. } => Some((x - rx, y - ry, 2.0 * rx, 2.0 * ry)),
        Draw::Label(l) => l.glyph_box(layout),
    }
}

/// Whether the hit `i` of a picture board is still coming in at the right edge (G19 2.6).
pub fn picture_hit_coming_in(p: &Pictures, i: usize) -> bool {
    matches!(p.find(What::G8(Part::Hit(i))), Some(Draw::Shape(Shape::Rect { x, w, .. })) if board::coming_in(*x, *w))
}

/// The items that must lie inside the screen and do not, with their boxes. The damage number
/// of a hit and its plate count from the step its block is fully inside x 0..960 (G19 2.6).
pub fn outside_pictures(layout: &Layout, p: &Pictures) -> Vec<(What, (f64, f64, f64, f64))> {
    p.items
        .iter()
        .filter(|i| i.what.must_be_inside())
        .filter(|i| !matches!(i.what, What::G8(Part::Damage(k)) | What::DamagePlate(k) if picture_hit_coming_in(p, k)))
        .filter_map(|i| picture_bounds(layout, &i.draw).map(|b| (i.what, b)))
        .filter(|(_, b)| !board::inside(*b))
        .collect()
}

/// The one plan given while loading: the steps and digits of G8, and the characters of the
/// name tags at the step of 22 px.
pub fn view_plan() -> Vec<(u16, Vec<char>)> {
    let mut plan = board::plan();
    let step = board::step_for(TAG_SIZE);
    let names: Vec<char> = Unit::BOTH.iter().flat_map(|u| u.name().chars()).collect();
    let at_step = match plan.iter().position(|(s, _)| *s == step) {
        Some(i) => i,
        None => {
            plan.push((step, Vec::new()));
            plan.sort_by_key(|(s, _)| *s);
            plan.iter().position(|(s, _)| *s == step).unwrap_or_default()
        }
    };
    for c in names {
        if !plan[at_step].1.contains(&c) {
            plan[at_step].1.push(c);
        }
    }
    plan
}

/// The glyph layout of the one plan, built without a window.
pub fn view_glyph_sheets() -> glyph_sheet::Sheets {
    glyph_sheet::build(board::FONT_BYTES, &view_plan()).unwrap_or_else(|e| panic!("glyph sheets: {e}"))
}

/// A scene of the picture check: the control, the look and the pop-up words as they are then.
#[derive(Clone, Debug)]
pub struct ViewScene {
    pub name: String,
    pub control: Control,
    pub look: Look,
    pub talk: Talk,
}

fn tick(c: &mut Control, look: &mut Look, talk: &mut Talk, presses: &[Press]) {
    c.frame(1.0 / 60.0, presses);
    look.frame(1.0 / 60.0, c);
    talk.frame(look, c);
}

/// G34 2.1: every step of the first loop of the preview as the game opens on the default
/// seed, one frame of 1/60 s apart: `PREVIEW_LOOP_STEPS` scenes, `preview_step_000` to
/// `preview_step_110`, by the step of the loop. The test of the rings and the picture program
/// look at the same frames.
pub fn preview_loop() -> Vec<ViewScene> {
    let mut c = Control::new(crate::DEFAULT_SEED);
    let mut look = Look::new();
    let mut talk = Talk::new();
    let mut out = Vec::new();
    while let Some(p) = c.preview().filter(|p| p.loops() == 0) {
        out.push(ViewScene { name: format!("preview_step_{:03}", p.steps()), control: c.clone(), look: look.clone(), talk: talk.clone() });
        tick(&mut c, &mut look, &mut talk, &[]);
    }
    out
}

/// The scenes of G9 check 8, each after frames of 1/60 s: Ready after one match; the preview
/// at clocks 35, 71 and 100; Walking at clocks 60 and 1500 with the Planner; half way through a
/// crossing; 12 ticks after a blocked big hit; a unit down at L = 100 (from the match of
/// EarlyFall on the same seed when the Planner does not fall, G27 2.3); the three hit sizes in
/// view (one picture, or one for each size when they never are in view together); Over.
pub fn view_scenes(seed: u64) -> Vec<ViewScene> {
    let scene = |name: &str, c: &Control, look: &Look, talk: &Talk| {
        ViewScene { name: name.to_string(), control: c.clone(), look: look.clone(), talk: talk.clone() }
    };

    // The preview, as the game opens.
    let mut previews = Vec::new();
    let mut c = Control::new(seed);
    let mut look = Look::new();
    let mut talk = Talk::new();
    for clock in [35, 71, 100] {
        while c.preview().map(|p| p.rules().clock()) != Some(clock) {
            tick(&mut c, &mut look, &mut talk, &[]);
        }
        previews.push(scene(&format!("preview_clock_{clock}"), &c, &look, &talk));
    }

    // The real match with the Planner.
    let mut c = Control::new(seed);
    let mut look = Look::new();
    let mut talk = Talk::new();
    let (mut w60, mut w1500, mut crossing, mut blocked, mut down, mut all_sizes) = (None, None, None, None, None, None);
    let mut each_size: [Option<ViewScene>; 3] = [None, None, None];
    let sizes = [HitSize::Small, HitSize::Medium, HitSize::Big];
    while c.real().phase() != Phase::Over {
        autoplay_frame(&mut c, Autoplayer::Planner);
        look.frame(1.0 / 60.0, &c);
        talk.frame(&look, &c);
        let m = c.real();
        if m.phase() != Phase::Walking {
            continue;
        }
        if m.clock() == 60 {
            w60 = Some(scene("walking_clock_60", &c, &look, &talk));
        }
        if m.clock() == 1500 {
            w1500 = Some(scene("walking_clock_1500", &c, &look, &talk));
        }
        if crossing.is_none() && m.clock() > 60 && m.crossing() == 9 && m.both_stand() {
            crossing = Some(scene("crossing_half_way", &c, &look, &talk));
        }
        if blocked.is_none() && Unit::BOTH.iter().any(|&u| look.blocked_ago(u) == Some(12)) {
            blocked = Some(scene("blocked_hit_12_ticks", &c, &look, &talk));
        }
        if down.is_none() && Unit::BOTH.iter().any(|&u| m.down_time(u) == 100) {
            down = Some(scene("unit_down_l_100", &c, &look, &talk));
        }
        let in_view: Vec<HitSize> = m.hits_in_view().iter().map(|h| h.size).collect();
        if all_sizes.is_none() && sizes.iter().all(|s| in_view.contains(s)) {
            all_sizes = Some(scene("hits_all_sizes", &c, &look, &talk));
        }
        for (k, size) in sizes.iter().enumerate() {
            let shown = m.hits_in_view().iter().any(|h| h.size == *size && (30..=70).contains(&(h.clock - m.clock())));
            if each_size[k].is_none() && shown {
                each_size[k] = Some(scene(&format!("hit_{}", ["small", "medium", "big"][k]), &c, &look, &talk));
            }
        }
    }
    let over = scene("over", &c, &look, &talk);
    // G27 2.3: when no unit falls in the match of the Planner, the unit down at L = 100 comes
    // from the match of EarlyFall on the same seed.
    if down.is_none() {
        let mut e = Control::new(seed);
        let (mut e_look, mut e_talk) = (Look::new(), Talk::new());
        while down.is_none() && e.real().phase() != Phase::Over {
            autoplay_frame(&mut e, Autoplayer::EarlyFall);
            e_look.frame(1.0 / 60.0, &e);
            e_talk.frame(&e_look, &e);
            let m = e.real();
            if m.phase() == Phase::Walking && Unit::BOTH.iter().any(|&u| m.down_time(u) == 100) {
                down = Some(scene("unit_down_l_100", &e, &e_look, &e_talk));
            }
        }
    }

    // Ready after one match: 1.5 s in Over, then a press.
    c.frame(1.5, &[]);
    look.frame(1.5, &c);
    talk.frame(&look, &c);
    tick(&mut c, &mut look, &mut talk, &[Press::Pointer]);
    assert_eq!(c.real().phase(), Phase::Ready, "the press after 1.5 s goes to Ready");

    let need = |s: Option<ViewScene>, what: &str| s.unwrap_or_else(|| panic!("seed {seed}: no scene {what}"));
    let mut all = vec![scene("ready_after_one_match", &c, &look, &talk)];
    all.extend(previews);
    all.push(need(w60, "walking_clock_60"));
    all.push(need(w1500, "walking_clock_1500"));
    all.push(need(crossing, "crossing_half_way"));
    all.push(need(blocked, "blocked_hit_12_ticks"));
    all.push(need(down, "unit_down_l_100"));
    match all_sizes {
        Some(s) => all.push(s),
        None => {
            for (k, s) in each_size.into_iter().enumerate() {
                all.push(need(s, ["hit_small", "hit_medium", "hit_big"][k]));
            }
        }
    }
    all.push(over);
    all
}
