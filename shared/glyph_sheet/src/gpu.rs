//! The sheets on the graphics card: made once while loading and never changed after that.

use macroquad::prelude::*;

use crate::{Layout, Sheets};

/// The sheets of a layout as textures. After `upload` no sheet is changed, grown or made
/// again.
pub struct GpuSheets {
    layout: Layout,
    textures: Vec<Texture2D>,
}

impl GpuSheets {
    /// Send every sheet to the graphics card once, with a linear filter, and use each once
    /// right away (out of sight, fully transparent), so that all of it happens while loading.
    pub fn upload(sheets: Sheets) -> GpuSheets {
        let textures = sheets
            .layout
            .sheets()
            .iter()
            .zip(&sheets.pixels)
            .map(|(&(w, h), bytes)| {
                // Sides are at most 2048, so they fit into u16.
                let t = Texture2D::from_rgba8(w as u16, h as u16, bytes);
                t.set_filter(FilterMode::Linear);
                t
            })
            .collect();
        let gpu = GpuSheets {
            layout: sheets.layout,
            textures,
        };
        for i in 0..gpu.textures.len() {
            gpu.draw_probe(i);
        }
        gpu
    }

    /// The layout of the sheets.
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// The texture of every sheet.
    pub fn textures(&self) -> &[Texture2D] {
        &self.textures
    }

    /// Draw one pixel of sheet `i` out of sight, fully transparent: after the drawing is
    /// flushed, the texture of that sheet is the texture bound last.
    pub fn draw_probe(&self, i: usize) {
        draw_texture_ex(
            &self.textures[i],
            -300.0,
            -300.0,
            Color::new(0.0, 0.0, 0.0, 0.0),
            DrawTextureParams {
                dest_size: Some(vec2(1.0, 1.0)),
                source: Some(Rect::new(0.0, 0.0, 1.0, 1.0)),
                ..Default::default()
            },
        );
    }

    /// Draw a text from the sheet of `step`, scaled by `scale`, with its pen starting at `x`
    /// on the baseline `baseline` (`Layout::quads`). Returns the characters that the plan does
    /// not have at `step`: they are not drawn and are never baked later.
    pub fn draw_text(&self, step: u16, text: &str, x: f32, baseline: f32, scale: f32, colour: Color) -> Vec<char> {
        let (quads, missing) = self.layout.quads(step, text, x, baseline, scale);
        for q in quads {
            let (sx, sy, sw, sh) = q.source;
            let (dx, dy, dw, dh) = q.dest;
            draw_texture_ex(
                &self.textures[q.sheet as usize],
                dx,
                dy,
                colour,
                DrawTextureParams {
                    dest_size: Some(vec2(dw, dh)),
                    source: Some(Rect::new(sx as f32, sy as f32, sw as f32, sh as f32)),
                    ..Default::default()
                },
            );
        }
        missing
    }
}
