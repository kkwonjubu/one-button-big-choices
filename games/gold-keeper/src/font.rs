//! The imported font and the text sizes (G5 section 3), without the engine: which characters
//! the font has (its `cmap`), how wide a text is (its `hmtx`), and the fixed size ladder. The
//! engine draws with the same font; widths here are the sums of the glyph advances, which is
//! what the engine adds up too (the font has no `kern` table).

use crate::words::has_hangul;

/// The imported font of G1, built into the program (not into the web build, which loads it
/// from its `assets/` folder).
#[cfg(not(target_arch = "wasm32"))]
pub const FONT_BYTES: &[u8] = include_bytes!("../../../materials/font/c9_ko_subset.otf");

/// The size ladder: a size between steps is drawn from the nearest step and scaled.
pub const LADDER: [u16; 14] = [10, 12, 15, 19, 24, 30, 38, 48, 60, 75, 94, 118, 148, 185];
/// Text with Korean letters uses only these steps.
pub const KOREAN_STEPS: [u16; 3] = [16, 26, 40];

/// Characters that must be in the font besides the word files: digits, `+ - . , : ; ( ) # !`
/// and space.
pub const EXTRA_CHARS: &str = "0123456789+-.,:;()#! ";

/// The step a text of this size is drawn from: the nearest step of its ladder (the lower one
/// when it lies exactly between two).
pub fn step_for(size: f64, text: &str) -> u16 {
    let steps: &[u16] = if has_hangul(text) {
        &KOREAN_STEPS
    } else {
        &LADDER
    };
    let mut best = steps[0];
    for &s in steps {
        if (f64::from(s) - size).abs() < (f64::from(best) - size).abs() {
            best = s;
        }
    }
    best
}

fn u16_at(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*b.get(o)?, *b.get(o + 1)?]))
}

fn i16_at(b: &[u8], o: usize) -> Option<i16> {
    u16_at(b, o).map(|v| v as i16)
}

fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_be_bytes([
        *b.get(o)?,
        *b.get(o + 1)?,
        *b.get(o + 2)?,
        *b.get(o + 3)?,
    ]))
}

/// One mapping range of the character map.
#[derive(Clone, Copy, Debug)]
enum Range {
    /// Format 12 group: characters start..=end map to glyphs from `glyph` on.
    Group { start: u32, end: u32, glyph: u32 },
}

/// What the text layout needs from the font file.
#[derive(Clone, Debug)]
pub struct FontMetrics {
    units_per_em: f64,
    /// Typographic ascender and descender (descender is negative), in font units.
    ascender: f64,
    descender: f64,
    /// The em box of the OS/2 table (typographic ascender and descender, in font units): the
    /// box the letters are designed in, one em high for this font.
    em_top: f64,
    em_bottom: f64,
    advances: Vec<u16>,
    groups: Vec<Range>,
    /// Format 4 segments: end, start, delta, range offset, and where the range offset lives.
    segments: Vec<(u16, u16, i16, u16, usize)>,
    cmap4: Vec<u8>,
}

impl FontMetrics {
    /// Read the font built into the program.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn built_in() -> FontMetrics {
        FontMetrics::parse(FONT_BYTES).expect("the built-in font has cmap, head, hhea and hmtx")
    }

    /// Read the tables of an OpenType font.
    pub fn parse(b: &[u8]) -> Result<FontMetrics, String> {
        let n = usize::from(u16_at(b, 4).ok_or("short file")?);
        let table = |tag: &[u8; 4]| -> Option<(usize, usize)> {
            (0..n).find_map(|i| {
                let r = 12 + 16 * i;
                (b.get(r..r + 4)? == tag)
                    .then(|| Some((u32_at(b, r + 8)? as usize, u32_at(b, r + 12)? as usize)))?
            })
        };
        let (head, _) = table(b"head").ok_or("no head table")?;
        let (hhea, _) = table(b"hhea").ok_or("no hhea table")?;
        let (hmtx, _) = table(b"hmtx").ok_or("no hmtx table")?;
        let (cmap, _) = table(b"cmap").ok_or("no cmap table")?;
        let (os2, _) = table(b"OS/2").ok_or("no OS/2 table")?;
        let em_top = f64::from(i16_at(b, os2 + 68).ok_or("OS/2")?);
        let em_bottom = f64::from(i16_at(b, os2 + 70).ok_or("OS/2")?);
        let units_per_em = f64::from(u16_at(b, head + 18).ok_or("head")?);
        let ascender = f64::from(i16_at(b, hhea + 4).ok_or("hhea")?);
        let descender = f64::from(i16_at(b, hhea + 6).ok_or("hhea")?);
        let n_metrics = usize::from(u16_at(b, hhea + 34).ok_or("hhea")?);
        let advances = (0..n_metrics)
            .map(|i| u16_at(b, hmtx + 4 * i).ok_or("hmtx"))
            .collect::<Result<Vec<u16>, _>>()?;

        // Character map: a format 12 table if there is one, else format 4.
        let count = usize::from(u16_at(b, cmap + 2).ok_or("cmap")?);
        let mut f12 = None;
        let mut f4 = None;
        for i in 0..count {
            let r = cmap + 4 + 8 * i;
            let platform = u16_at(b, r).ok_or("cmap")?;
            let encoding = u16_at(b, r + 2).ok_or("cmap")?;
            let sub = cmap + u32_at(b, r + 4).ok_or("cmap")? as usize;
            let unicode = platform == 0 || (platform == 3 && (encoding == 1 || encoding == 10));
            if !unicode {
                continue;
            }
            match u16_at(b, sub) {
                Some(12) => f12 = Some(sub),
                Some(4) => f4 = Some(sub),
                _ => {}
            }
        }
        let mut groups = Vec::new();
        let mut segments = Vec::new();
        let mut cmap4 = Vec::new();
        if let Some(sub) = f12 {
            let n = u32_at(b, sub + 12).ok_or("cmap 12")? as usize;
            for i in 0..n {
                let g = sub + 16 + 12 * i;
                groups.push(Range::Group {
                    start: u32_at(b, g).ok_or("cmap 12")?,
                    end: u32_at(b, g + 4).ok_or("cmap 12")?,
                    glyph: u32_at(b, g + 8).ok_or("cmap 12")?,
                });
            }
        } else if let Some(sub) = f4 {
            let len = usize::from(u16_at(b, sub + 2).ok_or("cmap 4")?);
            cmap4 = b.get(sub..sub + len).ok_or("cmap 4")?.to_vec();
            let seg = usize::from(u16_at(&cmap4, 6).ok_or("cmap 4")? / 2);
            let ends = 14;
            let starts = ends + 2 * seg + 2;
            let deltas = starts + 2 * seg;
            let offsets = deltas + 2 * seg;
            for i in 0..seg {
                segments.push((
                    u16_at(&cmap4, ends + 2 * i).ok_or("cmap 4")?,
                    u16_at(&cmap4, starts + 2 * i).ok_or("cmap 4")?,
                    i16_at(&cmap4, deltas + 2 * i).ok_or("cmap 4")?,
                    u16_at(&cmap4, offsets + 2 * i).ok_or("cmap 4")?,
                    offsets + 2 * i,
                ));
            }
        } else {
            return Err("no Unicode character map of format 4 or 12".to_string());
        }
        Ok(FontMetrics {
            units_per_em,
            ascender,
            descender,
            em_top,
            em_bottom,
            advances,
            groups,
            segments,
            cmap4,
        })
    }

    /// The glyph of a character; `None` when the font does not have it.
    pub fn glyph(&self, c: char) -> Option<u32> {
        let cp = c as u32;
        for r in &self.groups {
            let Range::Group { start, end, glyph } = *r;
            if (start..=end).contains(&cp) {
                let g = glyph + (cp - start);
                return (g != 0).then_some(g);
            }
        }
        if cp > 0xFFFF {
            return None;
        }
        let cp = cp as u16;
        for &(end, start, delta, range_offset, at) in &self.segments {
            if cp > end || cp < start {
                continue;
            }
            let g = if range_offset == 0 {
                (i32::from(cp) + i32::from(delta)).rem_euclid(65536) as u32
            } else {
                let o = at + usize::from(range_offset) + 2 * usize::from(cp - start);
                let raw = u16_at(&self.cmap4, o)?;
                if raw == 0 {
                    0
                } else {
                    (i32::from(raw) + i32::from(delta)).rem_euclid(65536) as u32
                }
            };
            return (g != 0).then_some(g);
        }
        None
    }

    /// Whether the font has a glyph for the character. Space has an empty glyph but is in
    /// the map like any other character.
    pub fn has(&self, c: char) -> bool {
        self.glyph(c).is_some()
    }

    fn advance_units(&self, c: char) -> f64 {
        let g = self.glyph(c).unwrap_or(0) as usize;
        let a = self
            .advances
            .get(g)
            .or(self.advances.last())
            .copied()
            .unwrap_or(0);
        f64::from(a)
    }

    /// Width of a text drawn at `size` px: the sum of the glyph advances.
    pub fn width(&self, text: &str, size: f64) -> f64 {
        text.chars().map(|c| self.advance_units(c)).sum::<f64>() * size / self.units_per_em
    }

    /// Height above the base line of the font's line box at `size` px.
    pub fn ascent(&self, size: f64) -> f64 {
        self.ascender * size / self.units_per_em
    }

    /// Depth below the base line of the font's line box at `size` px (positive).
    pub fn descent(&self, size: f64) -> f64 {
        -self.descender * size / self.units_per_em
    }

    /// Height above the base line of the font's em box at `size` px.
    pub fn em_ascent(&self, size: f64) -> f64 {
        self.em_top * size / self.units_per_em
    }

    /// Depth below the base line of the font's em box at `size` px (positive).
    pub fn em_descent(&self, size: f64) -> f64 {
        -self.em_bottom * size / self.units_per_em
    }
}

/// The em box (x, y, w, h) of a text: as wide as `text_box`, and from the em box top above
/// its base line to the em box bottom below it (G6: the box a band or a box edge must hold).
pub fn em_box(m: &FontMetrics, text: &str, size: f64, x: f64, baseline: f64, align: Align) -> (f64, f64, f64, f64) {
    let (left, _, w, _) = text_box(m, text, size, x, baseline, align);
    (left, baseline - m.em_ascent(size), w, m.em_ascent(size) + m.em_descent(size))
}

/// How a text is placed against its x.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Centre,
    Right,
}

/// The size a result-screen line is drawn at: its own size, or smaller so that it is at most
/// `max_width` wide (G5 section 3, shrink to fit).
pub fn fit_size(m: &FontMetrics, text: &str, size: f64, max_width: f64) -> f64 {
    let w = m.width(text, size);
    if w > max_width {
        size * max_width / w
    } else {
        size
    }
}

/// The box (x, y, w, h) of a text: from the left of its first advance to the right of its
/// last, and from the ascent above its base line to the descent below it.
pub fn text_box(
    m: &FontMetrics,
    text: &str,
    size: f64,
    x: f64,
    baseline: f64,
    align: Align,
) -> (f64, f64, f64, f64) {
    let w = m.width(text, size);
    let left = match align {
        Align::Left => x,
        Align::Centre => x - w / 2.0,
        Align::Right => x - w,
    };
    let top = baseline - m.ascent(size);
    (left, top, w, m.ascent(size) + m.descent(size))
}
