//! Glyph sheets: every glyph of a plan drawn once into pixels and packed into sheets in a
//! fixed order, so the size of every sheet and the place of every glyph are the same in every
//! run.
//!
//! The crate knows nothing of a game. It gets the bytes of a font and a plan: steps in px,
//! each with its characters. `build` draws and packs without a window; `GpuSheets::upload`
//! sends the sheets to the graphics card once, while loading; `GpuSheets::draw_text` draws a
//! text from the sheet of its step.
//!
//! Rules:
//! - Drawing a glyph: fontdue with `FontSettings::default()` and the step as the size, the
//!   settings the engine uses for its own glyphs. A pixel is (255, 255, 255, coverage); an
//!   empty pixel is (0, 0, 0, 0).
//! - Order: duplicates removed, steps from the largest to the smallest, inside a step the
//!   characters by code point. The order of the plan that comes in does not matter.
//! - Packing: every sheet is `SHEET_WIDTH` px wide. Glyphs go into rows from left to right; a
//!   row is as high as its tallest glyph; a new step starts a new row; a glyph that does not
//!   fit into the row starts a new one; a row that does not fit into the sheet starts a new
//!   sheet. `GAP` empty px between two glyphs and at every edge. The height of a sheet is the
//!   smallest power of two that holds its rows (and the gap under the last one), at most
//!   `MAX_SHEET_HEIGHT`. Glyphs without pixels (space) take no place.

mod gpu;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub use fontdue;
pub use gpu::GpuSheets;

/// The width of every sheet in px.
pub const SHEET_WIDTH: u32 = 2048;
/// The largest height of a sheet in px.
pub const MAX_SHEET_HEIGHT: u32 = 2048;
/// Empty px between two glyphs and at every edge of a sheet.
pub const GAP: u32 = 2;

/// A plan: steps in px, each with its characters.
pub type Plan = [(u16, Vec<char>)];

/// Where a glyph lies: its sheet and its top left pixel there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub sheet: u32,
    pub x: u32,
    pub y: u32,
}

/// One glyph of the plan at one step.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    pub step: u16,
    pub ch: char,
    /// `None` for a glyph without pixels (it takes no place).
    pub place: Option<Place>,
    pub width: u32,
    pub height: u32,
    /// Left offset of the pixels from the pen, in whole px (fontdue `xmin`).
    pub xmin: i32,
    /// Bottom offset of the pixels from the baseline, in whole px, up is positive (fontdue
    /// `ymin`).
    pub ymin: i32,
    /// Advance in px at the step.
    pub advance: f32,
}

/// What can go wrong while building the sheets. Never a panic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SheetError {
    /// The font bytes do not load.
    Font(String),
    /// A glyph with its gaps is larger than a sheet can ever be.
    TooLarge { ch: char, step: u16, width: u32, height: u32 },
    /// A size sum does not fit into its type.
    Overflow { ch: char, step: u16 },
}

impl fmt::Display for SheetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SheetError::Font(e) => write!(f, "the font does not load: {e}"),
            SheetError::TooLarge { ch, step, width, height } => write!(
                f,
                "glyph {ch:?} at step {step}: {width} x {height} px never fits into a sheet of {SHEET_WIDTH} x {MAX_SHEET_HEIGHT} px with gaps of {GAP} px"
            ),
            SheetError::Overflow { ch, step } => {
                write!(f, "glyph {ch:?} at step {step}: a size sum does not fit into its type")
            }
        }
    }
}

impl std::error::Error for SheetError {}

/// The (step, character) pairs of a plan in the order of the rules: duplicates removed, steps
/// from the largest to the smallest, characters by code point.
pub fn order(plan: &Plan) -> Vec<(u16, char)> {
    let set: BTreeSet<(std::cmp::Reverse<u16>, char)> = plan
        .iter()
        .flat_map(|(step, chars)| chars.iter().map(move |&c| (std::cmp::Reverse(*step), c)))
        .collect();
    set.into_iter().map(|(s, c)| (s.0, c)).collect()
}

/// The glyphs and sheet sizes of a plan, in the order of `order`.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    glyphs: Vec<Glyph>,
    sheets: Vec<(u32, u32)>,
    index: BTreeMap<(u16, char), usize>,
}

/// One quad of a drawn text: the source rectangle in its sheet and the place on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    pub ch: char,
    pub sheet: u32,
    /// x, y, width, height in the sheet, in px.
    pub source: (u32, u32, u32, u32),
    /// x, y (top left), width, height on the screen.
    pub dest: (f32, f32, f32, f32),
}

impl Layout {
    /// Every glyph, in the order of `order`.
    pub fn glyphs(&self) -> &[Glyph] {
        &self.glyphs
    }

    /// Width and height of every sheet.
    pub fn sheets(&self) -> &[(u32, u32)] {
        &self.sheets
    }

    /// The glyph of a character at a step, if the plan has it.
    pub fn glyph(&self, step: u16, ch: char) -> Option<&Glyph> {
        self.index.get(&(step, ch)).map(|&i| &self.glyphs[i])
    }

    /// The steps that have glyphs on a sheet, largest first.
    pub fn steps_of_sheet(&self, sheet: u32) -> Vec<u16> {
        let mut steps: Vec<u16> = Vec::new();
        for g in &self.glyphs {
            if g.place.is_some_and(|p| p.sheet == sheet) && steps.last() != Some(&g.step) {
                steps.push(g.step);
            }
        }
        steps
    }

    /// The count of glyphs with pixels on a sheet.
    pub fn glyphs_on_sheet(&self, sheet: u32) -> usize {
        self.glyphs.iter().filter(|g| g.place.is_some_and(|p| p.sheet == sheet)).count()
    }

    /// The layout value: 64-bit FNV-1a over step, character, sheet, x, y, width, height, left
    /// and bottom offset of every glyph, in the order of `order`. Each field goes in as its
    /// little-endian bytes: step as u16, character as u32, sheet, x, y, width and height as
    /// u32, the offsets as i32. A glyph without place has sheet `u32::MAX` and x and y 0.
    pub fn value(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut eat = |bytes: &[u8]| {
            for b in bytes {
                h ^= u64::from(*b);
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        for g in &self.glyphs {
            let (sheet, x, y) = g.place.map_or((u32::MAX, 0, 0), |p| (p.sheet, p.x, p.y));
            eat(&g.step.to_le_bytes());
            eat(&u32::from(g.ch).to_le_bytes());
            eat(&sheet.to_le_bytes());
            eat(&x.to_le_bytes());
            eat(&y.to_le_bytes());
            eat(&g.width.to_le_bytes());
            eat(&g.height.to_le_bytes());
            eat(&g.xmin.to_le_bytes());
            eat(&g.ymin.to_le_bytes());
        }
        h
    }

    /// The quads of a text drawn from the glyphs of `step`, scaled by `scale`, with its pen
    /// starting at `x` on the baseline `baseline` (y down): the same places as the engine's
    /// text drawing gives. A glyph's pixels start at the sum of the advances before it plus its
    /// left offset; their bottom lies its bottom offset above the baseline; all times `scale`,
    /// with no rounding. A character the plan does not have at `step` is not drawn, takes no
    /// width and comes back in the second list.
    pub fn quads(&self, step: u16, text: &str, x: f32, baseline: f32, scale: f32) -> (Vec<Quad>, Vec<char>) {
        let mut quads = Vec::new();
        let mut missing = Vec::new();
        let mut pen = 0.0f32;
        for ch in text.chars() {
            let Some(g) = self.glyph(step, ch) else {
                missing.push(ch);
                continue;
            };
            if let Some(p) = g.place {
                let h = g.height as f32 * scale;
                quads.push(Quad {
                    ch,
                    sheet: p.sheet,
                    source: (p.x, p.y, g.width, g.height),
                    dest: (
                        g.xmin as f32 * scale + pen + x,
                        -h - g.ymin as f32 * scale + baseline,
                        g.width as f32 * scale,
                        h,
                    ),
                });
            }
            pen += g.advance * scale;
        }
        (quads, missing)
    }
}

/// A layout with the pixels of its sheets.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheets {
    pub layout: Layout,
    /// RGBA bytes of every sheet, rows from the top, `width * height * 4` each.
    pub pixels: Vec<Vec<u8>>,
}

/// The places of glyphs of the given sizes, in the given order, by the packing rules, and the
/// width and height of every sheet. `sizes` holds (step, character, width, height); a glyph
/// with width or height 0 gets no place.
pub fn pack(sizes: &[(u16, char, u32, u32)]) -> Result<(Vec<Option<Place>>, Vec<(u32, u32)>), SheetError> {
    // Rows first: (step, height, members as (glyph index, x)).
    let mut rows: Vec<(u16, u32, Vec<(usize, u32)>)> = Vec::new();
    let mut x = GAP;
    for (i, &(step, ch, w, h)) in sizes.iter().enumerate() {
        if w == 0 || h == 0 {
            continue;
        }
        let over = SheetError::Overflow { ch, step };
        let w_gaps = w.checked_add(2 * GAP).ok_or(over.clone())?;
        let h_gaps = h.checked_add(2 * GAP).ok_or(over.clone())?;
        if w_gaps > SHEET_WIDTH || h_gaps > MAX_SHEET_HEIGHT {
            return Err(SheetError::TooLarge { ch, step, width: w, height: h });
        }
        let end = x.checked_add(w).and_then(|e| e.checked_add(GAP)).ok_or(over.clone())?;
        let same_row = rows.last().is_some_and(|r| r.0 == step) && end <= SHEET_WIDTH;
        if !same_row {
            rows.push((step, 0, Vec::new()));
            x = GAP;
        }
        let row = rows.last_mut().expect("a row");
        row.1 = row.1.max(h);
        row.2.push((i, x));
        x = x.checked_add(w).and_then(|e| e.checked_add(GAP)).ok_or(over)?;
    }
    // Then the rows into sheets.
    let mut places = vec![None; sizes.len()];
    let mut used: Vec<u32> = Vec::new();
    let mut y = GAP;
    for (step, h, members) in &rows {
        let (first_ch, step) = (sizes[members[0].0].1, *step);
        let over = SheetError::Overflow { ch: first_ch, step };
        let end = y.checked_add(*h).and_then(|e| e.checked_add(GAP)).ok_or(over.clone())?;
        if used.is_empty() || end > MAX_SHEET_HEIGHT {
            used.push(0);
            y = GAP;
        }
        let sheet = u32::try_from(used.len() - 1).map_err(|_| over.clone())?;
        for &(i, gx) in members {
            places[i] = Some(Place { sheet, x: gx, y });
        }
        y = y.checked_add(*h).and_then(|e| e.checked_add(GAP)).ok_or(over)?;
        *used.last_mut().expect("a sheet") = y;
    }
    let mut sheets = Vec::with_capacity(used.len());
    for u in used {
        // u is at most MAX_SHEET_HEIGHT, so this power of two is too.
        let h = u.checked_next_power_of_two().unwrap_or(MAX_SHEET_HEIGHT);
        sheets.push((SHEET_WIDTH, h));
    }
    Ok((places, sheets))
}

/// Draw every glyph of the plan once and pack it into sheets. No window is needed.
pub fn build(font_bytes: &[u8], plan: &Plan) -> Result<Sheets, SheetError> {
    let font = fontdue::Font::from_bytes(font_bytes, fontdue::FontSettings::default())
        .map_err(|e| SheetError::Font(e.to_string()))?;
    let order = order(plan);
    let mut drawn = Vec::with_capacity(order.len());
    let mut sizes = Vec::with_capacity(order.len());
    for &(step, ch) in &order {
        let (m, coverage) = font.rasterize(ch, f32::from(step));
        let over = || SheetError::Overflow { ch, step };
        let w = u32::try_from(m.width).map_err(|_| over())?;
        let h = u32::try_from(m.height).map_err(|_| over())?;
        sizes.push((step, ch, w, h));
        drawn.push((m, coverage));
    }
    let (places, sheet_sizes) = pack(&sizes)?;
    let mut pixels: Vec<Vec<u8>> = Vec::with_capacity(sheet_sizes.len());
    for &(w, h) in &sheet_sizes {
        // At most 2048 x 2048 x 4 bytes, which fits into usize on every target.
        pixels.push(vec![0u8; w as usize * h as usize * 4]);
    }
    let mut glyphs = Vec::with_capacity(order.len());
    let mut index = BTreeMap::new();
    for (i, (&(step, ch), (m, coverage))) in order.iter().zip(drawn).enumerate() {
        let place = places[i];
        if let Some(p) = place {
            let sheet_w = sheet_sizes[p.sheet as usize].0 as usize;
            let bytes = &mut pixels[p.sheet as usize];
            for row in 0..m.height {
                for col in 0..m.width {
                    let at = ((p.y as usize + row) * sheet_w + p.x as usize + col) * 4;
                    bytes[at..at + 4].copy_from_slice(&[255, 255, 255, coverage[row * m.width + col]]);
                }
            }
        }
        index.insert((step, ch), i);
        glyphs.push(Glyph {
            step,
            ch,
            place,
            width: sizes[i].2,
            height: sizes[i].3,
            xmin: m.xmin,
            ymin: m.ymin,
            advance: m.advance_width,
        });
    }
    Ok(Sheets {
        layout: Layout {
            glyphs,
            sheets: sheet_sizes,
            index,
        },
        pixels,
    })
}

// The window place and size code of the picture programs and the capture commands (G22 2.3), for
// the desktop build only. It stands at the end of this file so that no line above it moves.
#[cfg(not(target_arch = "wasm32"))]
pub mod window_place;
