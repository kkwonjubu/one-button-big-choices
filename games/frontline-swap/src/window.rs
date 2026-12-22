//! The window part of docs/spec/G8_frontline_swap_match_input.md: the upright camera of the
//! 960 x 540 virtual screen, the input of a frame, the digits from the shared glyph sheets and
//! the drawing of the board. No engine text function is used: every digit comes from
//! `glyph_sheet`.

use glyph_sheet::GpuSheets;
use macroquad::miniquad::{self, KeyCode, KeyMods, MouseButton, TouchPhase};
use macroquad::prelude::*;

use crate::board::keypad::{KeyIn, Physical};
use crate::board::upright::{UprightScreen, UprightShape};
use crate::board::view::{Clip, Draw, Layer, Loaded, Pictures, Sprite};
use crate::board::words::{word_glyph_sheets, word_glyph_sheets_of, Label};
use crate::board::{ring_polygon_radius, text_quads, Board, Rgba, Shape, RING_SIDES, SCREEN_H, SCREEN_W};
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
/// one button (`control::Buttons`) makes that one press. For the page (G10b) also where
/// clicks and new touches landed, the physical keys of the keypad and Enter.
pub struct InputEvents {
    subscriber: usize,
    seen: Vec<RawInput>,
    clicks: Vec<(f64, f64)>,
    touches: Vec<(f64, f64)>,
    keys: Vec<KeyIn>,
    enter: bool,
    /// G11: Esc went down; a key, a mouse button or a finger went down since the last frame;
    /// the mouse buttons and the fingers that are down now.
    escape: bool,
    went_down: bool,
    buttons_down: u8,
    fingers_down: std::collections::BTreeSet<u64>,
}

/// The page input of a frame besides the raw events: taps on the virtual screen, the keys of
/// the keypad in their order, whether Enter or Esc went down, and whether there was input for
/// the idle count of G11 (a key, a mouse button or a finger went down, or a button or a finger
/// is held; moving the mouse is not input).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PageEvents {
    pub raw: Vec<RawInput>,
    pub taps: Vec<(f64, f64)>,
    pub keys: Vec<KeyIn>,
    pub enter: bool,
    pub escape: bool,
    pub active: bool,
}

/// A physical key by its place on the keyboard, for the keypad.
pub fn physical(keycode: KeyCode) -> Option<Physical> {
    use KeyCode::*;
    let letters = [A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z];
    let digits = [Key0, Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9];
    let pad = [Kp0, Kp1, Kp2, Kp3, Kp4, Kp5, Kp6, Kp7, Kp8, Kp9];
    if let Some(i) = letters.iter().position(|k| *k == keycode) {
        return Some(Physical::Char((b'A' + i as u8) as char));
    }
    if let Some(i) = digits.iter().position(|k| *k == keycode).or_else(|| pad.iter().position(|k| *k == keycode)) {
        return Some(Physical::Char((b'0' + i as u8) as char));
    }
    match keycode {
        Backspace => Some(Physical::Backspace),
        Space | Enter | KpEnter => Some(Physical::Accept),
        _ => None,
    }
}

impl InputEvents {
    pub fn new() -> InputEvents {
        InputEvents {
            subscriber: macroquad::input::utils::register_input_subscriber(),
            seen: Vec::new(),
            clicks: Vec::new(),
            touches: Vec::new(),
            keys: Vec::new(),
            enter: false,
            escape: false,
            went_down: false,
            buttons_down: 0,
            fingers_down: std::collections::BTreeSet::new(),
        }
    }

    /// The events since the last call.
    pub fn take(&mut self) -> Vec<RawInput> {
        self.take_page(1.0, 1.0).raw
    }

    /// The events since the last call with the page input; taps are put on the virtual screen
    /// of a window of `width` x `height`. A touch also makes a mouse press, so the taps of a
    /// frame come from its new touches when there are any and from its clicks otherwise.
    pub fn take_page(&mut self, width: f64, height: f64) -> PageEvents {
        let subscriber = self.subscriber;
        macroquad::input::utils::repeat_all_miniquad_input(self, subscriber);
        let points = if self.touches.is_empty() { std::mem::take(&mut self.clicks) } else { std::mem::take(&mut self.touches) };
        self.clicks.clear();
        self.touches.clear();
        let active = std::mem::take(&mut self.went_down) || self.buttons_down != 0 || !self.fingers_down.is_empty();
        PageEvents {
            raw: std::mem::take(&mut self.seen),
            taps: points.into_iter().map(|(x, y)| to_virtual(x, y, width, height)).collect(),
            keys: std::mem::take(&mut self.keys),
            enter: std::mem::take(&mut self.enter),
            escape: std::mem::take(&mut self.escape),
            active,
        }
    }
}

/// One bit for each mouse button, for the buttons held down.
fn mouse_bit(button: MouseButton) -> u8 {
    match button {
        MouseButton::Left => 1,
        MouseButton::Right => 2,
        MouseButton::Middle => 4,
        _ => 8,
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

    fn key_down_event(&mut self, keycode: KeyCode, mods: KeyMods, repeat: bool) {
        if keycode == KeyCode::Space {
            self.seen.push(RawInput::SpaceDown { repeat });
        }
        if repeat {
            return;
        }
        self.went_down = true;
        if keycode == KeyCode::Escape {
            self.escape = true;
        }
        if matches!(keycode, KeyCode::Enter | KeyCode::KpEnter) {
            self.enter = true;
        }
        if let Some(key) = physical(keycode) {
            self.keys.push(KeyIn { key, ctrl_alt_cmd: mods.ctrl || mods.alt || mods.logo });
        }
    }

    fn key_up_event(&mut self, keycode: KeyCode, _mods: KeyMods) {
        if keycode == KeyCode::Space {
            self.seen.push(RawInput::SpaceUp);
        }
    }

    fn mouse_button_down_event(&mut self, button: MouseButton, x: f32, y: f32) {
        self.went_down = true;
        self.buttons_down |= mouse_bit(button);
        if button == MouseButton::Left {
            self.seen.push(RawInput::MouseDown);
            self.clicks.push((f64::from(x), f64::from(y)));
        }
    }

    fn mouse_button_up_event(&mut self, button: MouseButton, _x: f32, _y: f32) {
        self.buttons_down &= !mouse_bit(button);
        if button == MouseButton::Left {
            self.seen.push(RawInput::MouseUp);
        }
    }

    fn touch_event(&mut self, phase: TouchPhase, id: u64, x: f32, y: f32) {
        match phase {
            TouchPhase::Started => {
                self.went_down = true;
                self.fingers_down.insert(id);
            }
            TouchPhase::Moved => {}
            TouchPhase::Ended | TouchPhase::Cancelled => {
                self.fingers_down.remove(&id);
            }
        }
        if phase == TouchPhase::Started {
            self.touches.push((f64::from(x), f64::from(y)));
        }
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
    /// Build the sheets of the one plan (the digits of the board and every word of both word
    /// sets at every size it is drawn at) and send them to the graphics card.
    pub fn load() -> Digits {
        Digits {
            sheets: GpuSheets::upload(word_glyph_sheets()),
            misses: 0,
        }
    }

    /// The same from the bytes of the font (the web page loads the font as a file).
    pub fn load_from(font: &[u8]) -> Digits {
        Digits {
            sheets: GpuSheets::upload(word_glyph_sheets_of(font)),
            misses: 0,
        }
    }

    /// Draw a line of words from its step, scaled.
    pub fn draw_label(&mut self, label: &Label) {
        let (quads, missing) = label.quads(self.sheets.layout());
        self.misses += missing.len();
        self.draw_quads(&quads, label.colour);
    }

    fn draw_quads(&self, quads: &[glyph_sheet::Quad], c: Rgba) {
        let textures = self.sheets.textures();
        for q in quads {
            let (sx, sy, sw, sh) = q.source;
            let (dx, dy, dw, dh) = q.dest;
            draw_texture_ex(
                &textures[q.sheet as usize],
                dx,
                dy,
                colour(c),
                DrawTextureParams {
                    dest_size: Some(vec2(dw, dh)),
                    source: Some(Rect::new(sx as f32, sy as f32, sw as f32, sh as f32)),
                    ..Default::default()
                },
            );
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
        self.draw_quads(&quads, *c);
    }
}

fn draw_shape(shape: &Shape, digits: &mut Digits) {
    match shape {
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
            draw_poly_lines(*x as f32, *y as f32, RING_SIDES, ring_polygon_radius(*r, *thickness) as f32, 0.0, *thickness as f32, colour(*c));
        }
        Shape::Triangle { a, b, c: p, colour: c } => {
            draw_triangle(
                vec2(a.0 as f32, a.1 as f32),
                vec2(b.0 as f32, b.1 as f32),
                vec2(p.0 as f32, p.1 as f32),
                colour(*c),
            );
        }
        Shape::Text { .. } => digits.draw(shape),
    }
}

/// Draw one board on the virtual screen of the window as it is now: black bars around it.
pub fn draw_board(board: &Board, digits: &mut Digits) {
    set_default_camera();
    clear_background(BLACK);
    set_camera(&virtual_camera(screen_width(), screen_height()));
    for item in &board.items {
        draw_shape(&item.shape, digits);
    }
}

/// The pictures that loaded, sent to the graphics card once while loading: the 12 sheets, a
/// one-colour copy of the two hunter sheets (white with the sheet's alpha) for the outline, and
/// the layers.
pub struct ArtTextures {
    pub art: crate::board::view::Art,
    clips: Vec<Texture2D>,
    outlines: Vec<Option<Texture2D>>,
    layers: Vec<Option<Texture2D>>,
}

fn texture_of(image: &Image) -> Texture2D {
    let t = Texture2D::from_image(image);
    t.set_filter(FilterMode::Linear);
    t
}

impl ArtTextures {
    pub fn upload(loaded: &Loaded) -> ArtTextures {
        let clips: Vec<Texture2D> = loaded.clip_images.iter().map(texture_of).collect();
        let outlines = if loaded.art.one_colour {
            loaded
                .clip_images
                .iter()
                .zip(Clip::ALL)
                .map(|(image, clip)| {
                    matches!(clip, Clip::HunterRun | Clip::HunterReach).then(|| {
                        let mut one = image.clone();
                        for px in one.bytes.chunks_exact_mut(4) {
                            px[0] = 255;
                            px[1] = 255;
                            px[2] = 255;
                        }
                        texture_of(&one)
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        let layers = loaded.layer_images.iter().map(|i| i.as_ref().map(texture_of)).collect();
        ArtTextures { art: loaded.art.clone(), clips, outlines, layers }
    }

    /// Every texture with its name, for the size checks.
    pub fn textures(&self) -> Vec<(String, &Texture2D)> {
        let mut all = Vec::new();
        for (clip, t) in Clip::ALL.iter().zip(&self.clips) {
            all.push((format!("{}.png", clip.stem()), t));
        }
        for (clip, t) in Clip::ALL.iter().zip(&self.outlines) {
            if let Some(t) = t {
                all.push((format!("{}.png (one colour)", clip.stem()), t));
            }
        }
        for (layer, t) in Layer::ALL.iter().zip(&self.layers) {
            if let Some(t) = t {
                all.push((layer.file().to_string(), t));
            }
        }
        all
    }
}

fn draw_sprite(s: &Sprite, art: &ArtTextures) {
    let texture = if s.one_colour {
        art.outlines.get(s.clip.index()).and_then(Option::as_ref)
    } else {
        art.clips.get(s.clip.index())
    };
    let Some(texture) = texture else {
        return;
    };
    let (sx, sy, sw, sh) = s.source;
    let (dx, dy, dw, dh) = s.dest;
    draw_texture_ex(
        texture,
        dx as f32,
        dy as f32,
        colour(s.colour),
        DrawTextureParams {
            dest_size: Some(vec2(dw as f32, dh as f32)),
            source: Some(Rect::new(sx as f32, sy as f32, sw as f32, sh as f32)),
            ..Default::default()
        },
    );
}

/// An ellipse at `c` in the middle, falling to nothing at its edge.
fn draw_halo(x: f64, y: f64, rx: f64, ry: f64, c: Rgba) {
    const SIDES: u16 = 40;
    let mid = colour(c);
    let edge = Color::new(mid.r, mid.g, mid.b, 0.0);
    let mut vertices = vec![Vertex::new(x as f32, y as f32, 0.0, 0.0, 0.0, mid)];
    let mut indices = Vec::new();
    for i in 0..=SIDES {
        let a = f64::from(i) / f64::from(SIDES) * std::f64::consts::TAU;
        vertices.push(Vertex::new((x + rx * a.cos()) as f32, (y + ry * a.sin()) as f32, 0.0, 0.0, 0.0, edge));
        if i > 0 {
            indices.extend([0, i, i + 1]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// Draw one picture board on the virtual screen of the window as it is now.
pub fn draw_pictures(p: &Pictures, art: &ArtTextures, digits: &mut Digits) {
    set_default_camera();
    clear_background(BLACK);
    set_camera(&virtual_camera(screen_width(), screen_height()));
    for item in &p.items {
        match &item.draw {
            Draw::Shape(shape) => draw_shape(shape, digits),
            Draw::Tile { layer, x, y, w, h } => {
                if let Some(Some(t)) = art.layers.get(layer.index()) {
                    draw_texture_ex(
                        t,
                        *x as f32,
                        *y as f32,
                        WHITE,
                        DrawTextureParams { dest_size: Some(vec2(*w as f32, *h as f32)), ..Default::default() },
                    );
                }
            }
            Draw::Sprite(s) => draw_sprite(s, art),
            Draw::Ellipse { x, y, rx, ry, colour: c } => draw_ellipse(*x as f32, *y as f32, *rx as f32, *ry as f32, 0.0, colour(*c)),
            Draw::Halo { x, y, rx, ry, colour: c } => draw_halo(*x, *y, *rx, *ry, *c),
            Draw::Label(l) => digits.draw_label(l),
        }
    }
}

/// Draw one line of words alone on black (the loading screen).
pub fn draw_alone(label: &Label, digits: &mut Digits) {
    set_default_camera();
    clear_background(BLACK);
    set_camera(&virtual_camera(screen_width(), screen_height()));
    digits.draw_label(label);
}

/// Draw the upright screen (G10b section 6) in window pixels with the engine's default camera.
pub fn draw_upright(screen: &UprightScreen, digits: &mut Digits) {
    set_default_camera();
    clear_background(BLACK);
    for shape in &screen.shapes {
        match shape {
            UprightShape::Lines { points, width, colour: c } => {
                for pair in points.windows(2) {
                    let (a, b) = (pair[0], pair[1]);
                    draw_line(a.0 as f32, a.1 as f32, b.0 as f32, b.1 as f32, *width as f32, colour(*c));
                    draw_circle(b.0 as f32, b.1 as f32, (*width / 2.0) as f32, colour(*c));
                }
            }
            UprightShape::Triangle { points: [a, b, p], colour: c } => {
                draw_triangle(vec2(a.0 as f32, a.1 as f32), vec2(b.0 as f32, b.1 as f32), vec2(p.0 as f32, p.1 as f32), colour(*c));
            }
        }
    }
    digits.draw_label(&screen.word);
}
