//! The window part of docs/spec/G8_frontline_swap_match_input.md: the upright camera of the
//! 960 x 540 virtual screen, the input of a frame, the digits from the shared glyph sheets and
//! the drawing of the board. No engine text function is used: every digit comes from
//! `glyph_sheet`.

use glyph_sheet::GpuSheets;
use macroquad::miniquad::{self, KeyCode, KeyMods, MouseButton, TouchPhase};
use macroquad::prelude::*;

use crate::board::{glyph_sheets, text_quads, Board, Rgba, Shape, SCREEN_H, SCREEN_W};
use crate::control::RawInput;

/// The camera of the virtual screen for a window of `sw` x `sh` pixels: the screen scaled by
/// min(width/960, height/540) and centred, virtual (0, 0) at the top left of the picture area
/// and (960, 540) at its bottom right.
///
/// Drawing to the screen (no render target), the engine's camera matrix turns y over itself
/// (macroquad 0.4.16 `Camera2D::matrix`), so the zoom is positive in y here. The viewport (GL:
/// x from the left, y from the bottom) has its edges rounded to whole pixels.
pub fn virtual_camera(sw: f32, sh: f32) -> Camera2D {
    let (vw, vh) = (SCREEN_W as f32, SCREEN_H as f32);
    let s = (sw / vw).min(sh / vh);
    let (w, h) = (vw * s, vh * s);
    let (left, bottom) = ((sw - w) / 2.0, (sh - h) / 2.0);
    let (x0, x1) = (left.round() as i32, (left + w).round() as i32);
    let (y0, y1) = (bottom.round() as i32, (bottom + h).round() as i32);
    Camera2D {
        target: vec2(vw / 2.0, vh / 2.0),
        zoom: vec2(2.0 / vw, 2.0 / vh),
        viewport: Some((x0, y0, x1 - x0, y1 - y0)),
        ..Default::default()
    }
}

/// A point of a window of `width` x `height` pixels on the virtual screen.
pub fn to_virtual(x: f64, y: f64, width: f64, height: f64) -> (f64, f64) {
    let s = (width / SCREEN_W).min(height / SCREEN_H);
    let (ox, oy) = ((width - SCREEN_W * s) / 2.0, (height - SCREEN_H * s) / 2.0);
    ((x - ox) / s, (y - oy) / s)
}

/// Before the window opens: a panic writes its message and place to stderr and ends the
/// process at once with exit code 1.
pub fn exit_on_panic() {
    std::panic::set_hook(Box::new(|info| {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "(no message)".to_string());
        let place = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "(unknown place)".to_string());
        eprintln!("panic: {message} at {place}");
        std::process::exit(1);
    }));
}

/// What the window saw since the last frame, from the engine's events in their order: Space,
/// the left mouse button and touches. The engine also sends a mouse press for a touch; the
/// one button (`control::Buttons`) makes that one press.
pub struct InputEvents {
    subscriber: usize,
    seen: Vec<RawInput>,
}

impl InputEvents {
    pub fn new() -> InputEvents {
        InputEvents {
            subscriber: macroquad::input::utils::register_input_subscriber(),
            seen: Vec::new(),
        }
    }

    /// The events since the last call.
    pub fn take(&mut self) -> Vec<RawInput> {
        let subscriber = self.subscriber;
        macroquad::input::utils::repeat_all_miniquad_input(self, subscriber);
        std::mem::take(&mut self.seen)
    }
}

impl Default for InputEvents {
    fn default() -> InputEvents {
        InputEvents::new()
    }
}

impl miniquad::EventHandler for InputEvents {
    fn update(&mut self) {}

    fn draw(&mut self) {}

    fn key_down_event(&mut self, keycode: KeyCode, _mods: KeyMods, repeat: bool) {
        if keycode == KeyCode::Space {
            self.seen.push(RawInput::SpaceDown { repeat });
        }
    }

    fn key_up_event(&mut self, keycode: KeyCode, _mods: KeyMods) {
        if keycode == KeyCode::Space {
            self.seen.push(RawInput::SpaceUp);
        }
    }

    fn mouse_button_down_event(&mut self, button: MouseButton, _x: f32, _y: f32) {
        if button == MouseButton::Left {
            self.seen.push(RawInput::MouseDown);
        }
    }

    fn mouse_button_up_event(&mut self, button: MouseButton, _x: f32, _y: f32) {
        if button == MouseButton::Left {
            self.seen.push(RawInput::MouseUp);
        }
    }

    fn touch_event(&mut self, phase: TouchPhase, id: u64, _x: f32, _y: f32) {
        self.seen.push(match phase {
            TouchPhase::Started => RawInput::TouchDown(id),
            TouchPhase::Moved => RawInput::TouchMove(id),
            TouchPhase::Ended | TouchPhase::Cancelled => RawInput::TouchUp(id),
        });
    }
}

fn colour(c: Rgba) -> Color {
    Color::from_rgba(c[0], c[1], c[2], c[3])
}

/// The digits of the board: the glyph sheets of its plan, sent to the graphics card once while
/// loading.
pub struct Digits {
    sheets: GpuSheets,
    misses: usize,
}

impl Digits {
    /// Build the sheets of the board's plan and send them to the graphics card.
    pub fn load() -> Digits {
        Digits {
            sheets: GpuSheets::upload(glyph_sheets()),
            misses: 0,
        }
    }

    pub fn sheets(&self) -> &GpuSheets {
        &self.sheets
    }

    /// Characters drawn that the plan did not have (never baked later).
    pub fn misses(&self) -> usize {
        self.misses
    }

    fn draw(&mut self, shape: &Shape) {
        let Shape::Text { colour: c, .. } = shape else {
            return;
        };
        let Some((_, quads, missing)) = text_quads(self.sheets.layout(), shape) else {
            return;
        };
        self.misses += missing.len();
        let textures = self.sheets.textures();
        for q in quads {
            let (sx, sy, sw, sh) = q.source;
            let (dx, dy, dw, dh) = q.dest;
            draw_texture_ex(
                &textures[q.sheet as usize],
                dx,
                dy,
                colour(*c),
                DrawTextureParams {
                    dest_size: Some(vec2(dw, dh)),
                    source: Some(Rect::new(sx as f32, sy as f32, sw as f32, sh as f32)),
                    ..Default::default()
                },
            );
        }
    }
}

/// Draw one board on the virtual screen of the window as it is now: black bars around it.
pub fn draw_board(board: &Board, digits: &mut Digits) {
    set_default_camera();
    clear_background(BLACK);
    set_camera(&virtual_camera(screen_width(), screen_height()));
    for item in &board.items {
        match &item.shape {
            Shape::Rect { x, y, w, h, colour: c } => {
                draw_rectangle(*x as f32, *y as f32, *w as f32, *h as f32, colour(*c));
            }
            Shape::Edge { x, y, w, h, thickness, colour: c } => {
                draw_rectangle_lines(*x as f32, *y as f32, *w as f32, *h as f32, (*thickness * 2.0) as f32, colour(*c));
            }
            Shape::Circle { x, y, r, colour: c } => {
                draw_circle(*x as f32, *y as f32, *r as f32, colour(*c));
            }
            Shape::Ring { x, y, r, thickness, colour: c } => {
                draw_poly_lines(*x as f32, *y as f32, 64, (*r - *thickness / 2.0) as f32, 0.0, *thickness as f32, colour(*c));
            }
            Shape::Triangle { a, b, c: p, colour: c } => {
                draw_triangle(
                    vec2(a.0 as f32, a.1 as f32),
                    vec2(b.0 as f32, b.1 as f32),
                    vec2(p.0 as f32, p.1 as f32),
                    colour(*c),
                );
            }
            Shape::Text { .. } => digits.draw(&item.shape),
        }
    }
}
