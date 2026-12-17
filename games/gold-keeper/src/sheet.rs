//! Frame sheets: the data files beside each Gold Keeper clip (G4 spec, section 2).
//! Pure parsing and geometry; no window and no engine types.

use std::path::Path;

/// A point or a vector, in whatever units the caller says.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct P2 {
    pub x: f64,
    pub y: f64,
}

impl P2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    pub fn add(self, o: P2) -> P2 {
        P2::new(self.x + o.x, self.y + o.y)
    }
    pub fn sub(self, o: P2) -> P2 {
        P2::new(self.x - o.x, self.y - o.y)
    }
    pub fn scale(self, k: f64) -> P2 {
        P2::new(self.x * k, self.y * k)
    }
    pub fn flip_x(self) -> P2 {
        P2::new(-self.x, self.y)
    }
    pub fn len(self) -> f64 {
        self.x.hypot(self.y)
    }
    pub fn dist(self, o: P2) -> f64 {
        self.sub(o).len()
    }
    pub fn mid(self, o: P2) -> P2 {
        P2::new((self.x + o.x) / 2.0, (self.y + o.y) / 2.0)
    }
    pub fn unit(self) -> P2 {
        self.scale(1.0 / self.len())
    }
}

/// The two ground points of a scout frame (render px) and how high each foot is lifted (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feet {
    pub left: P2,
    pub left_lift: f64,
    pub right: P2,
    pub right_lift: f64,
}

/// One frame sheet data file.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetData {
    pub frames: usize,
    pub cols: usize,
    pub cell: (u32, u32),
    pub crop: P2,
    pub bake: f64,
    pub board: f64,
    pub step: Option<P2>,
    pub origin: Option<P2>,
    pub run_step: Option<P2>,
    /// `F PUSH a->b dx dy`: the body shift from stop frame a to stop frame b.
    pub push: Vec<(usize, usize, P2)>,
    /// Scout files: the feet of each frame, in file order. Hunter files: empty.
    pub feet: Vec<Feet>,
    /// Count of per-frame lines in the file.
    pub frame_lines: usize,
}

fn num(s: &str) -> Result<f64, String> {
    s.parse::<f64>().map_err(|_| format!("not a number: {s:?}"))
}

fn two(t: &[&str], at: usize) -> Result<P2, String> {
    match (t.get(at), t.get(at + 1)) {
        (Some(a), Some(b)) => Ok(P2::new(num(a)?, num(b)?)),
        _ => Err(format!("two numbers expected in {t:?}")),
    }
}

impl SheetData {
    /// Parse the text of a data file. Lines with other first words are notes; any line may
    /// end with a `#` note.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut d = SheetData {
            frames: 0,
            cols: 0,
            cell: (0, 0),
            crop: P2::default(),
            bake: 0.0,
            board: 0.0,
            step: None,
            origin: None,
            run_step: None,
            push: Vec::new(),
            feet: Vec::new(),
            frame_lines: 0,
        };
        for raw in text.lines() {
            let line = raw.split('#').next().unwrap_or("");
            let t: Vec<&str> = line.split_whitespace().collect();
            let Some(&word) = t.first() else { continue };
            match word {
                "N" => d.frames = num(t.get(1).ok_or("N")?)? as usize,
                "COLS" => d.cols = num(t.get(1).ok_or("COLS")?)? as usize,
                "CELL" => {
                    let c = two(&t, 1)?;
                    d.cell = (c.x as u32, c.y as u32);
                }
                "CROP" => d.crop = two(&t, 1)?,
                "BAKE" => d.bake = num(t.get(1).ok_or("BAKE")?)?,
                "BOARD" => d.board = num(t.get(1).ok_or("BOARD")?)?,
                "F" => match t.get(1).copied() {
                    Some("STEP") => d.step = Some(two(&t, 2)?),
                    Some("ORIGIN") => d.origin = Some(two(&t, 2)?),
                    Some("RUNSTEP") => d.run_step = Some(two(&t, 2)?),
                    Some("PUSH") => {
                        let ab = t.get(2).ok_or("PUSH a->b")?;
                        let (a, b) = ab.split_once("->").ok_or("PUSH a->b")?;
                        let a = a.parse::<usize>().map_err(|e| e.to_string())?;
                        let b = b.parse::<usize>().map_err(|e| e.to_string())?;
                        d.push.push((a, b, two(&t, 3)?));
                    }
                    Some(first) if first.parse::<f64>().is_ok() => {
                        let n: Vec<f64> = t[1..].iter().map(|s| num(s)).collect::<Result<_, _>>()?;
                        d.frame_lines += 1;
                        if n.len() == 11 {
                            d.feet.push(Feet {
                                left: P2::new(n[5], n[6]),
                                left_lift: n[7],
                                right: P2::new(n[8], n[9]),
                                right_lift: n[10],
                            });
                        } else if n.len() != 5 {
                            return Err(format!("frame line with {} numbers", n.len()));
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        if d.frames == 0 || d.cols == 0 || d.cell.0 == 0 || d.bake == 0.0 || d.board == 0.0 {
            return Err("N, COLS, CELL, BAKE and BOARD are needed".into());
        }
        Ok(d)
    }

    /// The source rectangle of frame k in the sheet: (x, y, w, h) in sheet px.
    pub fn cell_rect(&self, k: usize) -> (u32, u32, u32, u32) {
        let (w, h) = self.cell;
        let row = (k / self.cols) as u32;
        let col = (k % self.cols) as u32;
        (col * w, row * h, w, h)
    }

    /// Whether `frames` cells fit in a sheet of this size.
    pub fn fits(&self, sheet_w: u32, sheet_h: u32) -> bool {
        let rows = self.frames.div_ceil(self.cols) as u32;
        self.cols as u32 * self.cell.0 <= sheet_w && rows * self.cell.1 <= sheet_h
    }

    /// The summed `F PUSH` shift from stop frame `from` to stop frame `to` (render px).
    pub fn push_between(&self, from: usize, to: usize) -> P2 {
        self.push
            .iter()
            .filter(|(a, b, _)| *a >= from && *b <= to)
            .fold(P2::default(), |s, (_, _, p)| s.add(*p))
    }
}

/// The nine Gold Keeper clips.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClipId {
    ScoutIdle,
    ScoutLook,
    ScoutPick,
    ScoutRun,
    ScoutStop,
    HunterRun,
    HunterStop,
    HunterReach,
    HunterLost,
}

impl ClipId {
    pub const ALL: [ClipId; 9] = [
        ClipId::ScoutIdle,
        ClipId::ScoutLook,
        ClipId::ScoutPick,
        ClipId::ScoutRun,
        ClipId::ScoutStop,
        ClipId::HunterRun,
        ClipId::HunterStop,
        ClipId::HunterReach,
        ClipId::HunterLost,
    ];

    /// The file name without extension, under `materials/gold-keeper/art/`.
    pub fn file_stem(self) -> &'static str {
        match self {
            ClipId::ScoutIdle => "scout_idle",
            ClipId::ScoutLook => "scout_look",
            ClipId::ScoutPick => "scout_pick",
            ClipId::ScoutRun => "scout_run",
            ClipId::ScoutStop => "scout_stop",
            ClipId::HunterRun => "hunter_run",
            ClipId::HunterStop => "hunter_stop",
            ClipId::HunterReach => "hunter_reach",
            ClipId::HunterLost => "hunter_lost",
        }
    }

    pub fn is_scout(self) -> bool {
        matches!(
            self,
            ClipId::ScoutIdle
                | ClipId::ScoutLook
                | ClipId::ScoutPick
                | ClipId::ScoutRun
                | ClipId::ScoutStop
        )
    }

    pub fn index(self) -> usize {
        ClipId::ALL.iter().position(|c| *c == self).unwrap()
    }
}

/// Default ground origin of scout clips (render px).
pub const SCOUT_ORIGIN: P2 = P2::new(384.0, 584.03);
/// Default ground origin of hunter clips (render px).
pub const HUNTER_ORIGIN: P2 = P2::new(512.0, 825.8);
/// Default step of hunter clips (render px per frame).
pub const HUNTER_STEP: P2 = P2::new(-9.708, 1.666);

/// All nine clips with their defaults applied.
#[derive(Clone, Debug, PartialEq)]
pub struct Rig {
    pub clips: Vec<SheetData>,
}

impl Rig {
    /// Read the nine data files from a folder (`materials/gold-keeper/art`).
    pub fn load(dir: &Path) -> Result<Self, String> {
        let mut clips = Vec::new();
        for id in ClipId::ALL {
            let path = dir.join(format!("{}.txt", id.file_stem()));
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("{}: {e}", id.file_stem()))?;
            clips.push(SheetData::parse(&text).map_err(|e| format!("{}: {e}", id.file_stem()))?);
        }
        Ok(Self { clips })
    }

    pub fn clip(&self, id: ClipId) -> &SheetData {
        &self.clips[id.index()]
    }

    /// Ground origin of a clip (render px), with the defaults of the spec.
    pub fn origin(&self, id: ClipId) -> P2 {
        self.clip(id).origin.unwrap_or(if id.is_scout() {
            SCOUT_ORIGIN
        } else {
            HUNTER_ORIGIN
        })
    }

    /// Body shift per frame of a clip (render px), with the defaults of the spec.
    pub fn step(&self, id: ClipId) -> P2 {
        match self.clip(id).step {
            Some(s) => s,
            None if id.is_scout() => self.clip(ClipId::ScoutRun).step.unwrap_or(P2::default()),
            None => HUNTER_STEP,
        }
    }

    /// World position of a render point of frame data drawn with its ground origin at the
    /// world point `at`.
    pub fn world_of(&self, id: ClipId, at: P2, render: P2, flip: bool) -> P2 {
        let rel = render.sub(self.origin(id)).scale(self.clip(id).board);
        at.add(if flip { rel.flip_x() } else { rel })
    }
}

/// Hunter marks of one frame, in sheet px relative to the top-left of its cell.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marks {
    pub eye: Option<P2>,
    pub lantern: Option<P2>,
}

/// Find the eye slit (centre of the red pixels in the top 30% of the cell) and the lantern
/// glass (centre of the bright orange pixels) of one cell of an RGBA sheet.
pub fn find_marks(rgba: &[u8], sheet_w: u32, cell: (u32, u32, u32, u32)) -> Marks {
    let (cx, cy, cw, ch) = cell;
    let top = (f64::from(ch) * 0.3) as u32;
    let (mut ex, mut ey, mut en) = (0.0, 0.0, 0u32);
    let (mut lx, mut ly, mut ln) = (0.0, 0.0, 0u32);
    for y in 0..ch {
        for x in 0..cw {
            let i = (((cy + y) * sheet_w + cx + x) * 4) as usize;
            let (r, g, b, a) = (rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]);
            if a < 128 {
                continue;
            }
            let (r, g, b) = (i32::from(r), i32::from(g), i32::from(b));
            if y < top && is_red(r, g, b) {
                ex += f64::from(x);
                ey += f64::from(y);
                en += 1;
            }
            if is_bright_orange(r, g, b) {
                lx += f64::from(x);
                ly += f64::from(y);
                ln += 1;
            }
        }
    }
    let centre = |sx: f64, sy: f64, n: u32| (n > 0).then(|| P2::new(sx / f64::from(n), sy / f64::from(n)));
    Marks {
        eye: centre(ex, ey, en),
        lantern: centre(lx, ly, ln),
    }
}

/// The box of the pixels with alpha above zero in a cell, in cell px: (x0, y0, x1, y1), the
/// ends exclusive. `None` for an empty cell.
pub fn opaque_bounds(
    rgba: &[u8],
    sheet_w: u32,
    cell: (u32, u32, u32, u32),
) -> Option<(u32, u32, u32, u32)> {
    let (cx, cy, cw, ch) = cell;
    let mut b: Option<(u32, u32, u32, u32)> = None;
    for y in 0..ch {
        for x in 0..cw {
            let i = (((cy + y) * sheet_w + cx + x) * 4) as usize;
            if rgba[i + 3] > 0 {
                b = Some(match b {
                    None => (x, y, x + 1, y + 1),
                    Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1)),
                });
            }
        }
    }
    b
}

/// Red: a strong red channel well above green and blue. Measured on the hunter sheets: the
/// eye slit is a salmon red from (221, 119, 85) to (255, 153, 136), the reddest colour in the
/// top 30% of every cell (red minus green 102).
pub fn is_red(r: i32, g: i32, b: i32) -> bool {
    r >= 200 && r - g >= 95 && r - b >= 100
}

/// Bright orange: very bright red, clearly less blue, green between.
pub fn is_bright_orange(r: i32, g: i32, b: i32) -> bool {
    r >= 230 && (120..=215).contains(&g) && b <= 140 && g - b >= 40
}

/// Read the width and height of a PNG from its header.
pub fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[1..4] != b"PNG" || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    Some((w, h))
}
