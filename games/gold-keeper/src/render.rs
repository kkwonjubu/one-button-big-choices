//! Drawing a `Frame` with the engine: the G4 view, the words with the imported font, the
//! boxes of the start and result screens. Everything here only draws; it never touches the
//! rules.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};

use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Equation, PipelineParams, ShaderSource,
};
use macroquad::prelude::*;

use crate::font::{step_for, Align, FontMetrics, EXTRA_CHARS, KOREAN_STEPS, LADDER};
use crate::screens::{Frame, Layer, PressDot, TextItem, LAYERS};
use crate::sheet::{find_marks, ClipId, Marks, P2};
use crate::upright::{UprightScreen, UprightShape};
use crate::view::{
    cell_dest, layout, map_path, to_screen, Stage, ViewState, BG_WORLD, K, SCREEN_H, SCREEN_W,
};
use crate::web::Materials;
use crate::words::{is_hangul, Words, ENGLISH, KOREAN};

/// The characters of a player name (G6 section 4) and the marks drawn with it, baked at
/// every step besides the word files.
pub const NAME_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_";

/// The nine clips' data, parsed from the files built into the program.
#[cfg(not(target_arch = "wasm32"))]
pub fn built_in_rig() -> crate::sheet::Rig {
    Materials::built_in().rig().unwrap_or_else(|e| panic!("{e}"))
}

const GLOW_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}"#;

const GLOW_FRAGMENT: &str = r#"#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = color * texture2D(Texture, uv);
}"#;

/// Textures, hunter marks and the additive material.
pub struct Art {
    pub stage: Stage,
    bg: Texture2D,
    sheets: Vec<Texture2D>,
    /// Hunter marks per clip (scout clips: empty).
    marks: Vec<Vec<Marks>>,
    soft: Texture2D,
    column: Texture2D,
    column_foot: Texture2D,
    additive: Material,
}

impl Art {
    /// Load everything from the materials built into the program. Needs the window
    /// (textures live on the GPU).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Self {
        Self::from_materials(&Materials::built_in())
    }

    /// Make everything from loaded materials. Needs the window.
    pub fn from_materials(mats: &Materials) -> Self {
        let rig = mats.rig().expect("the frame data files parse");
        let mut sheets = Vec::new();
        let mut marks = Vec::new();
        for id in ClipId::ALL {
            let bytes = &mats.sheets[id.index()][..];
            let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
            tex.set_filter(FilterMode::Linear);
            let clip_marks = if id.is_scout() {
                Vec::new()
            } else {
                let img = Image::from_file_with_format(bytes, Some(ImageFormat::Png))
                    .expect("hunter sheet decodes");
                let d = rig.clip(id);
                (0..d.frames)
                    .map(|k| find_marks(&img.bytes, u32::from(img.width), d.cell_rect(k)))
                    .collect()
            };
            sheets.push(tex);
            marks.push(clip_marks);
        }
        let bg = Texture2D::from_file_with_format(&mats.bg, Some(ImageFormat::Png));
        bg.set_filter(FilterMode::Linear);
        let soft = soft_texture();
        let column = column_texture();
        let column_foot = column_foot_texture();
        let additive = load_material(
            ShaderSource::Glsl {
                vertex: GLOW_VERTEX,
                fragment: GLOW_FRAGMENT,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .expect("additive material");
        Self {
            stage: Stage::new(rig),
            bg,
            sheets,
            marks,
            soft,
            column,
            column_foot,
            additive,
        }
    }

    /// Marks of a hunter frame.
    pub fn marks(&self, id: ClipId, frame: usize) -> Marks {
        self.marks[id.index()].get(frame).copied().unwrap_or_default()
    }
}

/// The opacity of the Recall column (G5 section 10.2) at `across` (0 left .. 1 right) and
/// `up` (0 at its foot .. 1 at its top): COLUMN_ALPHA at the foot in the middle, falling
/// smoothly to nothing at the top, the left and the right. Across, it is full in the middle
/// and falls off over the outer 35% of each half (a smoothstep), so it shows on both sides
/// of the scout who stands in front of it.
pub fn column_alpha(across: f64, up: f64) -> f64 {
    let from_edge = across.clamp(0.0, 1.0).min(1.0 - across.clamp(0.0, 1.0));
    let s = (from_edge / COLUMN_EDGE).min(1.0);
    let side = s * s * (3.0 - 2.0 * s);
    layout::COLUMN_ALPHA * side * (1.0 - up.clamp(0.0, 1.0))
}

/// The part of each half of the column's width over which it fades out at the sides.
const COLUMN_EDGE: f64 = 0.35;

/// The column's foot band: COLUMN_FOOT px (at zoom 1) below G, where the column fades out
/// downwards, so its foot shows no straight edge.
pub const COLUMN_FOOT: f64 = 16.0;

/// The opacity of the foot band at `across` and `down` (0 at G .. 1 at its bottom): the
/// column's foot opacity at the top, nothing at the bottom, smooth between.
pub fn column_foot_alpha(across: f64, down: f64) -> f64 {
    let d = down.clamp(0.0, 1.0);
    column_alpha(across, 0.0) * (1.0 - d * d * (3.0 - 2.0 * d))
}

/// A picture of `w` x `h` with white colour and the opacity `alpha(x, y)` (both 0..1, y
/// from the top), drawn stretched with a linear filter.
fn alpha_texture(w: usize, h: usize, alpha: impl Fn(f64, f64) -> f64) -> Texture2D {
    let mut bytes = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let a = alpha(x as f64 / (w - 1) as f64, y as f64 / (h - 1) as f64);
            bytes.extend_from_slice(&[255, 255, 255, (a * 255.0).round() as u8]);
        }
    }
    let t = Texture2D::from_rgba8(w as u16, h as u16, &bytes);
    t.set_filter(FilterMode::Linear);
    t
}

/// The column as one picture, stretched when drawn (linear filter, so no steps show): white,
/// with the opacity of `column_alpha`; row 0 is the top.
fn column_texture() -> Texture2D {
    alpha_texture(64, 128, |across, y| column_alpha(across, 1.0 - y))
}

/// The foot band as one picture; row 0 is at G.
fn column_foot_texture() -> Texture2D {
    alpha_texture(64, 16, column_foot_alpha)
}

/// A round soft spot: white, alpha falling from the centre to the edge.
fn soft_texture() -> Texture2D {
    let n = 64u16;
    let mut img = Image::gen_image_color(n, n, Color::new(1.0, 1.0, 1.0, 0.0));
    for y in 0..n {
        for x in 0..n {
            let dx = (f32::from(x) + 0.5) / f32::from(n) * 2.0 - 1.0;
            let dy = (f32::from(y) + 0.5) / f32::from(n) * 2.0 - 1.0;
            let r = (dx * dx + dy * dy).sqrt().min(1.0);
            let a = (1.0 - r) * (1.0 - r);
            img.set_pixel(u32::from(x), u32::from(y), Color::new(1.0, 1.0, 1.0, a));
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Linear);
    t
}

/// Set the camera so that the 1280 x 720 virtual screen fills the window, scaled by
/// min(width/1280, height/720) and centred.
pub fn set_virtual_screen() {
    set_camera(&virtual_camera(screen_width(), screen_height()));
}

/// The camera of `set_virtual_screen` for a window of `sw` x `sh` pixels: virtual (0, 0) at
/// the top left of the picture area, (1280, 720) at its bottom right.
///
/// Drawing to the screen (no render target), the engine's camera matrix turns y over itself
/// (macroquad 0.4.16 `Camera2D::matrix`), so the zoom is positive in y here; with
/// `Camera2D::from_display_rect`, whose zoom is negative in y, the picture stood upside down.
/// The viewport (GL: x from the left, y from the bottom) has its edges rounded to whole
/// pixels, so every point lies within 0.5 px of its place.
pub fn virtual_camera(sw: f32, sh: f32) -> Camera2D {
    let s = (sw / SCREEN_W as f32).min(sh / SCREEN_H as f32);
    let (w, h) = (SCREEN_W as f32 * s, SCREEN_H as f32 * s);
    let (left, bottom) = ((sw - w) / 2.0, (sh - h) / 2.0);
    let (x0, x1) = (left.round() as i32, (left + w).round() as i32);
    let (y0, y1) = (bottom.round() as i32, (bottom + h).round() as i32);
    Camera2D {
        target: vec2(SCREEN_W as f32 / 2.0, SCREEN_H as f32 / 2.0),
        zoom: vec2(2.0 / SCREEN_W as f32, 2.0 / SCREEN_H as f32),
        viewport: Some((x0, y0, x1 - x0, y1 - y0)),
        ..Default::default()
    }
}

fn c(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::new(r, g, b, a)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// The lantern light: orange far away, turning red as the hunter nears its stop point
/// (`near` 0 -> 1).
fn lamp_colour(near: f32) -> Color {
    c(1.0, lerp(0.55, 0.12, near), lerp(0.12, 0.05, near), 1.0)
}

const CYAN: Color = Color::new(0.35, 0.9, 1.0, 1.0);
const TEAL: Color = Color::new(0.04, 0.2, 0.22, 0.92);

fn soft_spot(art: &Art, centre: P2, w: f64, h: f64, colour: Color) {
    draw_texture_ex(
        &art.soft,
        (centre.x - w / 2.0) as f32,
        (centre.y - h / 2.0) as f32,
        colour,
        DrawTextureParams {
            dest_size: Some(vec2(w as f32, h as f32)),
            ..Default::default()
        },
    );
}

/// The characters baked at every step of the ladder: everything of both word files that is
/// not a Korean letter, and the extra characters of G5 section 3.
pub fn ladder_chars() -> Vec<char> {
    let mut set: Vec<char> = all_word_chars().into_iter().filter(|c| !is_hangul(*c)).collect();
    set.extend(NAME_CHARS.chars());
    set.sort_unstable();
    set.dedup();
    set
}

/// Every visible character of both word files (placeholders filled with digits), the extra
/// characters and the characters of a name.
pub fn all_word_chars() -> Vec<char> {
    let mut set: Vec<char> = EXTRA_CHARS.chars().chain(NAME_CHARS.chars()).collect();
    for file in [ENGLISH, KOREAN] {
        let w = Words::parse(file).expect("word file parses");
        for t in w.visible_with_digits() {
            set.extend(t.chars());
        }
    }
    set.sort_unstable();
    set.dedup();
    set
}

/// What the loading bakes, largest step first: each ladder step with `ladder_chars`, each
/// Korean step with every character of both word files and the extra characters.
pub fn bake_plan() -> Vec<(u16, Vec<char>)> {
    let ladder = ladder_chars();
    let all = all_word_chars();
    let mut steps: Vec<(u16, Vec<char>)> = LADDER.iter().map(|&s| (s, ladder.clone())).collect();
    steps.extend(KOREAN_STEPS.iter().map(|&s| (s, all.clone())));
    steps.sort_by(|a, b| b.0.cmp(&a.0));
    steps
}

/// Whether drawing `t` uses only glyphs of the bake plan (`plan` as from `bake_plan`).
pub fn missing_glyphs(plan: &[(u16, Vec<char>)], t: &TextItem) -> Vec<(char, u16)> {
    let step = step_for(t.size, &t.text);
    let chars = plan.iter().find(|(s, _)| *s == step).map(|(_, c)| c.as_slice()).unwrap_or(&[]);
    t.text.chars().filter(|c| !chars.contains(c)).map(|c| (c, step)).collect()
}

/// The largest side of a picture that goes to the graphics card: some phones and laptops take
/// no larger one.
pub const MAX_TEXTURE_SIDE: u32 = 4096;

/// For the native programs, set before the window opens: a panic writes its message and its
/// place to stderr and ends the process at once with exit code 1. So a failure never aborts
/// (the system would show a crash window), never ends with exit code 0, and the code after the
/// panic (such as the summary of the picture program) never runs.
#[cfg(not(target_arch = "wasm32"))]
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

/// The imported font with every step baked into its glyph textures once, while loading.
///
/// Each step of `bake_plan` has its own engine font, so its own glyph texture. The engine
/// keeps the glyphs of a font in one texture of 512 x 512 px that doubles when a glyph does
/// not fit and then packs all glyphs again in no fixed order, rows as tall as their tallest
/// glyph; it also doubles when a glyph would end 1 px before the end of a row. With all steps
/// in one font that texture grew to 32768 x 32768 px. With one font per step each texture
/// holds the engine's 255 characters at 15 px and one step; the picture program reads their
/// sizes from the graphics card and fails above `MAX_TEXTURE_SIDE`.
pub struct Text {
    /// One font per step: its step, a visible character of it and the font.
    fonts: Vec<(u16, char, Font)>,
    baked: HashSet<(char, u16)>,
    /// Glyphs drawn that were not baked (each would grow or rebuild the glyph texture).
    misses: RefCell<BTreeSet<(char, u16)>>,
}

impl Text {
    /// Load the font built into the program and bake it (`from_font`).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Text {
        Text::from_font(crate::font::FONT_BYTES)
    }

    /// Load the font and bake all steps, largest first: the ladder steps with every
    /// character that is not a Korean letter, the Korean steps with every character.
    pub fn from_font(bytes: &[u8]) -> Text {
        let mut fonts = Vec::new();
        let mut baked = HashSet::new();
        for (size, chars) in bake_plan() {
            let mut font = load_ttf_font_from_bytes(bytes).expect("the font loads");
            font.set_filter(FilterMode::Linear);
            font.populate_font_cache(&chars, size);
            baked.extend(chars.iter().map(|&c| (c, size)));
            let first = chars.iter().copied().find(|c| !c.is_whitespace()).unwrap_or(chars[0]);
            fonts.push((size, first, font));
            // The glyph texture goes to the GPU at its first use after it grew; use it once
            // here, so that happens while loading and not at the first word of the game.
            Text::draw_out_of_sight(&fonts[fonts.len() - 1]);
        }
        // The engine bakes ASCII at 15 when it loads a font; 15 is a ladder step, and every
        // font has them.
        baked.extend(Font::ascii_character_list().into_iter().map(|c| (c, 15)));
        Text {
            fonts,
            baked,
            misses: RefCell::new(BTreeSet::new()),
        }
    }

    /// Draw the first glyph of a font out of sight, fully transparent.
    fn draw_out_of_sight((size, first, font): &(u16, char, Font)) {
        draw_text_ex(
            first.to_string(),
            -300.0,
            -300.0,
            TextParams {
                font: Some(font),
                font_size: *size,
                color: Color::new(0.0, 0.0, 0.0, 0.0),
                ..Default::default()
            },
        );
    }

    /// The step of each engine font, largest first (the order of `bake_plan`).
    pub fn font_steps(&self) -> Vec<u16> {
        self.fonts.iter().map(|(s, _, _)| *s).collect()
    }

    /// Draw one baked glyph of the engine font `i`, out of sight and fully transparent: after
    /// the drawing is flushed, the glyph texture of that font is the texture bound last.
    pub fn draw_glyph_of_font(&self, i: usize) {
        Text::draw_out_of_sight(&self.fonts[i]);
    }

    /// The engine font of a step (every step the drawing uses is in `bake_plan`).
    fn font_index(&self, step: u16) -> usize {
        self.fonts.iter().position(|(s, _, _)| *s == step).unwrap_or(0)
    }

    /// Glyphs drawn so far that were not baked.
    pub fn misses(&self) -> usize {
        self.misses.borrow().len()
    }

    /// The (character, step) pairs drawn that were not baked.
    pub fn missed(&self) -> Vec<(char, u16)> {
        self.misses.borrow().iter().copied().collect()
    }

    /// Glyphs baked while loading.
    pub fn baked(&self) -> usize {
        self.baked.len()
    }

    /// Draw one text: from its nearest step, scaled to its size.
    pub fn draw(&self, fm: &FontMetrics, t: &TextItem) {
        if t.text.is_empty() || t.size <= 0.0 {
            return;
        }
        let step = step_for(t.size, &t.text);
        for ch in t.text.chars() {
            if !self.baked.contains(&(ch, step)) {
                self.misses.borrow_mut().insert((ch, step));
            }
        }
        let w = fm.width(&t.text, t.size);
        let x = match t.align {
            Align::Left => t.x,
            Align::Centre => t.x - w / 2.0,
            Align::Right => t.x - w,
        };
        let [r, g, b, a] = t.colour;
        draw_text_ex(
            &t.text,
            x as f32,
            t.baseline as f32,
            TextParams {
                font: Some(&self.fonts[self.font_index(step)].2),
                font_size: step,
                font_scale: (t.size / f64::from(step)) as f32,
                color: Color::new(r, g, b, a),
                ..Default::default()
            },
        );
    }
}

/// The id of a new 1 x 1 texture: miniquad gives ids in order, so two probes made around
/// some drawing differ by exactly 1 when that drawing made no texture (the glyph texture
/// neither grew nor was rebuilt).
pub fn texture_probe() -> u64 {
    let t = Texture2D::from_rgba8(1, 1, &[0, 0, 0, 0]);
    let id = format!("{:?}", t.raw_miniquad_id());
    id.chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or(0)
}

fn sprite(art: &Art, s: &crate::view::SpriteDraw, cam: P2, zoom: f64, tint: Color) {
    let d = art.stage.rig.clip(s.clip);
    let (x, y, w, h) = cell_dest(&art.stage.rig, s, cam, zoom);
    let (sx, sy, sw, sh) = d.cell_rect(s.frame);
    draw_texture_ex(
        &art.sheets[s.clip.index()],
        x as f32,
        y as f32,
        Color::new(tint.r, tint.g, tint.b, tint.a * s.alpha as f32),
        DrawTextureParams {
            dest_size: Some(vec2(w as f32, h as f32)),
            source: Some(Rect::new(sx as f32, sy as f32, sw as f32, sh as f32)),
            flip_x: s.flip,
            ..Default::default()
        },
    );
}

fn hexagon(cx: f32, cy: f32, w: f32, h: f32, fill: Color, edge: Color) {
    let (hw, hh, cut) = (w / 2.0, h / 2.0, h / 2.0 * 0.7);
    let p = [
        vec2(cx - hw, cy),
        vec2(cx - hw + cut, cy - hh),
        vec2(cx + hw - cut, cy - hh),
        vec2(cx + hw, cy),
        vec2(cx + hw - cut, cy + hh),
        vec2(cx - hw + cut, cy + hh),
    ];
    let centre = vec2(cx, cy);
    for i in 0..6 {
        draw_triangle(centre, p[i], p[(i + 1) % 6], fill);
    }
    for i in 0..6 {
        let (a, b) = (p[i], p[(i + 1) % 6]);
        draw_line(a.x, a.y, b.x, b.y, 2.0, edge);
    }
}

/// The cyan Recall column (G5 section 10.2): `width` x `height`, its foot centred at `foot`;
/// the column picture stretched over it and, under it without overlap, the foot band that
/// fades it out downwards; both tinted cyan.
fn draw_column(art: &Art, foot: P2, width: f64, height: f64) {
    if height <= 0.0 {
        return;
    }
    let tint = c(0.35, 0.9, 1.0, 1.0);
    let left = (foot.x - width / 2.0) as f32;
    draw_texture_ex(
        &art.column,
        left,
        (foot.y - height) as f32,
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(width as f32, height as f32)),
            ..Default::default()
        },
    );
    let band = COLUMN_FOOT * width / layout::COLUMN_SIZE.0;
    draw_texture_ex(
        &art.column_foot,
        left,
        foot.y as f32,
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(width as f32, band as f32)),
            ..Default::default()
        },
    );
}

/// Draw the world of one tick of the play view: background, ground marks, characters, glows
/// and the moments (G4, with the corrections of G5 section 10).
pub fn draw_world(art: &Art, v: &ViewState) {
    clear_background(BLACK);
    set_virtual_screen();
    let (cam, z) = (v.cam, v.zoom);
    let stage = &art.stage;

    // World picture.
    let (bx, by, bw, bh) = BG_WORLD;
    let tl = to_screen(P2::new(bx, by), cam, z);
    draw_texture_ex(
        &art.bg,
        tl.x as f32,
        tl.y as f32,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2((bw * K * z) as f32, (bh * K * z) as f32)),
            ..Default::default()
        },
    );

    // Camp spot: where gold piles up, centred at the foot point G.
    let s_scr = to_screen(v.ground, cam, z);
    let (ew, eh) = (
        layout::CAMP_SPOT_WORLD.0 * K * z / 2.0,
        layout::CAMP_SPOT_WORLD.1 * K * z / 2.0,
    );
    draw_ellipse(s_scr.x as f32, s_scr.y as f32, ew as f32, eh as f32, 0.0, c(1.0, 0.8, 0.3, 0.12));
    draw_ellipse_lines(s_scr.x as f32, s_scr.y as f32, ew as f32, eh as f32, 0.0, 4.0, c(1.0, 0.8, 0.3, 0.8));

    // Ground arc around the scout, facing the hunter.
    if let Some(w) = v.warning {
        let r = w.arc_radius * K * z;
        let facing = (-stage.hunter_dir.y).atan2(-stage.hunter_dir.x);
        let half = 32f64.to_radians();
        let steps = 24;
        let col = c(1.0, 0.12, 0.08, w.arc_alpha as f32);
        let pt = |a: f64| {
            vec2(
                (s_scr.x + r * a.cos()) as f32,
                (s_scr.y + layout::GROUND_FLAT * r * a.sin()) as f32,
            )
        };
        for i in 0..steps {
            let a0 = facing - half + 2.0 * half * f64::from(i) / f64::from(steps);
            let a1 = facing - half + 2.0 * half * f64::from(i + 1) / f64::from(steps);
            let (p0, p1) = (pt(a0), pt(a1));
            draw_line(p0.x, p0.y, p1.x, p1.y, 9.0, col);
        }
    }

    // Soft shadows under the characters: the scout's at its shadow point (G while it
    // stands), the hunter's at its ground origin.
    let shadow = |s: &crate::view::SpriteDraw, at: P2| {
        let board = stage.rig.clip(s.clip).board;
        soft_spot(
            art,
            to_screen(at, cam, z),
            150.0 * board * K * z,
            48.0 * board * K * z,
            c(0.0, 0.0, 0.0, 0.3 * s.alpha as f32),
        );
    };
    if let (Some(s), Some(at)) = (&v.scout, v.scout_shadow) {
        shadow(s, at);
    }
    if let Some(h) = &v.hunter {
        shadow(h, h.at);
    }

    // Recall: a cyan column of light behind the scout, its foot at G.
    if let Some(u) = v.recall_column {
        let (w, h) = layout::COLUMN_SIZE;
        draw_column(art, s_scr, w * z, h * u * z);
    }

    // The hunter's lantern pool lies on the ground, so it goes under the characters: a soft
    // dark ring 1.15 times its size, then the additive pool 40 px below the lantern glass.
    if let (Some(h), Some(g)) = (&v.hunter, v.hunter_glow) {
        if let Some(m) = art.marks(h.clip, h.frame).lantern {
            let (x, y, _, _) = cell_dest(&stage.rig, h, cam, z);
            let a = h.alpha as f32;
            let lamp = lamp_colour(g.near as f32);
            let board = stage.rig.clip(h.clip).board;
            let pool = P2::new(x + m.x * z, y + m.y * z + 40.0 * z);
            let (pw, ph) = (200.0 * board * K * z * g.pool_scale, 70.0 * board * K * z * g.pool_scale);
            soft_spot(art, pool, pw * 1.15, ph * 1.15, c(0.0, 0.0, 0.0, 0.35 * a));
            gl_use_material(&art.additive);
            soft_spot(art, pool, pw, ph, Color::new(lamp.r, lamp.g, lamp.b, 0.55 * a));
            gl_use_default_material();
        }
    }

    // The scout.
    if let Some(s) = &v.scout {
        let red = v.scout_red as f32;
        let tint = c(1.0, lerp(1.0, 0.45, red), lerp(1.0, 0.4, red), 1.0);
        sprite(art, s, cam, z, tint);
    }

    // The hunter.
    if let Some(h) = &v.hunter {
        sprite(art, h, cam, z, WHITE);
    }

    // Additive glows over the characters: red light on a lost scout, the hunter's lantern
    // glass and eyes.
    gl_use_material(&art.additive);
    if let (Some(s), true) = (&v.scout, v.scout_red > 0.0) {
        let (x, y, w, h) = cell_dest(&stage.rig, s, cam, z);
        soft_spot(art, P2::new(x + w / 2.0, y + h * 0.55), w * 1.3, h * 1.1, c(1.0, 0.1, 0.05, 0.8 * v.scout_red as f32));
    }
    if let (Some(h), Some(g)) = (&v.hunter, v.hunter_glow) {
        let marks = art.marks(h.clip, h.frame);
        let (x, y, _, _) = cell_dest(&stage.rig, h, cam, z);
        let a = h.alpha as f32;
        let lamp = lamp_colour(g.near as f32);
        if let Some(m) = marks.lantern {
            let glass = P2::new(x + m.x * z, y + m.y * z);
            let gs = 70.0 * z * g.pool_scale;
            soft_spot(art, glass, gs, gs, Color::new(lamp.r, lamp.g, lamp.b, 0.9 * a));
        }
        if let Some(m) = marks.eye {
            let eye = P2::new(x + m.x * z, y + m.y * z);
            let k = z * g.eye_scale;
            soft_spot(art, eye, 60.0 * k, 26.0 * k, c(1.0, 0.08, 0.05, 0.85 * a));
            soft_spot(art, eye, 20.0 * k, 9.0 * k, c(1.0, 0.85, 0.75, 0.95 * a));
        }
    }
    gl_use_default_material();

    // Homeward: a ring on the ground around G and a cyan flash.
    if let Some((r, a)) = v.ring {
        let rx = (r * z) as f32;
        draw_ellipse_lines(
            s_scr.x as f32,
            s_scr.y as f32,
            rx,
            rx * layout::GROUND_FLAT as f32,
            0.0,
            4.0,
            c(0.35, 0.9, 1.0, a as f32),
        );
    }
    if v.flash > 0.0 {
        draw_rectangle(0.0, 0.0, SCREEN_W as f32, SCREEN_H as f32, c(0.35, 0.9, 1.0, v.flash as f32 * 0.5));
    }

    // Red edge: strongest at the edge, clear inside.
    if let Some(w) = v.warning {
        let strips = 32;
        for i in 0..strips {
            let f = i as f32 / strips as f32;
            let a = (w.edge as f32) * (1.0 - f) * (1.0 - f);
            let col = c(0.95, 0.05, 0.03, a);
            let (sw, sh) = (256.0 / strips as f32, 144.0 / strips as f32);
            draw_rectangle(f * 256.0, 0.0, sw, SCREEN_H as f32, col);
            draw_rectangle(SCREEN_W as f32 - (f * 256.0) - sw, 0.0, sw, SCREEN_H as f32, col);
            draw_rectangle(0.0, f * 144.0, SCREEN_W as f32, sh, col);
            draw_rectangle(0.0, SCREEN_H as f32 - (f * 144.0) - sh, SCREEN_W as f32, sh, col);
        }
    }

}

/// The shapes of the G4 panels; their words and numbers come with the frame.
fn draw_panel_shapes(v: &ViewState, show_time: bool) {
    // Kept gold.
    let (hx, hy) = (layout::HEX_CENTRE.0 as f32, layout::HEX_CENTRE.1 as f32);
    hexagon(hx, hy, layout::HEX_SIZE.0 as f32, layout::HEX_SIZE.1 as f32, TEAL, CYAN);

    // Time left.
    if show_time && v.time_text.is_some() {
        let (bx, by, bw, bh) = layout::TIME_BAR;
        draw_rectangle(bx as f32, by as f32, bw as f32, bh as f32, c(1.0, 1.0, 1.0, 0.15));
        draw_rectangle(bx as f32, by as f32, (bw * v.time_fraction.clamp(0.0, 1.0)) as f32, bh as f32, c(0.55, 0.8, 1.0, 1.0));
    }

    // Bank button.
    let (x, y, w, h) = layout::BANK;
    let fill = if v.bank_lit { c(0.1, 0.55, 0.62, 0.95) } else { TEAL };
    draw_rectangle(x as f32, y as f32, w as f32, h as f32, fill);
    draw_rectangle_lines(x as f32, y as f32, w as f32, h as f32, 3.0, CYAN);
    let (bx, by, bw, bh) = layout::BANK_BAR;
    if v.bank_bar > 0.0 {
        draw_rectangle(bx as f32, by as f32, bw as f32, bh as f32, c(1.0, 1.0, 1.0, 0.12));
        draw_rectangle(bx as f32, by as f32, (bw * v.bank_bar) as f32, bh as f32, CYAN);
    }

    // Map.
    let (mx, my, mw, mh) = layout::MAP_BOX;
    draw_rectangle(mx as f32, my as f32, mw as f32, mh as f32, c(0.0, 0.0, 0.0, 0.5));
    draw_rectangle_lines(mx as f32, my as f32, mw as f32, mh as f32, 2.0, c(0.7, 0.9, 1.0, 0.6));
    let (cx, cy) = (layout::MAP_CENTRE.0 as f32, layout::MAP_CENTRE.1 as f32);
    draw_circle(cx, cy, layout::MAP_RADIUS as f32, c(0.04, 0.09, 0.11, 0.9));
    draw_circle_lines(cx, cy, layout::MAP_RADIUS as f32, 2.0, c(0.7, 0.9, 1.0, 0.5));
    for i in 0..=24 {
        let p = map_path(f64::from(i) / 24.0);
        draw_circle(p.x as f32, p.y as f32, 1.8, c(0.9, 0.9, 0.8, 0.6));
    }
    let camp = (cx + layout::MAP_CAMP.0 as f32, cy + layout::MAP_CAMP.1 as f32);
    draw_circle(camp.0, camp.1, layout::MAP_CAMP_RADIUS as f32, c(0.35, 0.05, 0.05, 0.85));
    draw_circle_lines(camp.0, camp.1, layout::MAP_CAMP_RADIUS as f32, 1.5, c(0.8, 0.2, 0.2, 0.8));
    let base = (cx + layout::MAP_BASE.0 as f32, cy + layout::MAP_BASE.1 as f32);
    draw_poly(base.0, base.1, 6, layout::MAP_BASE_RADIUS as f32, 30.0, CYAN);
    draw_circle(v.map_scout.x as f32, v.map_scout.y as f32, 5.0, WHITE);
    if let Some((p, pulse)) = v.map_hunter {
        draw_circle(p.x as f32, p.y as f32, 5.0, c(1.0, 0.15, 0.1, 1.0));
        draw_circle_lines(p.x as f32, p.y as f32, (8.0 + 6.0 * pulse) as f32, 2.0, c(1.0, 0.15, 0.1, (1.0 - 0.6 * pulse) as f32));
    }
}

/// The finger mark of the preview: a white dot, and after the press a cyan ring.
fn draw_press_dot(d: &PressDot) {
    let (x, y) = (d.at.x as f32, d.at.y as f32);
    if let Some((r, a)) = d.ring {
        draw_circle_lines(x, y, r as f32, 4.0, c(0.35, 0.9, 1.0, a as f32));
    }
    draw_circle(x, y, d.radius as f32, c(1.0, 1.0, 1.0, d.alpha as f32));
}

fn fill(b: &crate::screens::FilledBox) {
    let ((x, y, w, h), [r, g, bl, a]) = *b;
    draw_rectangle(x as f32, y as f32, w as f32, h as f32, c(r, g, bl, a));
}

/// Draw one frame, layer by layer in the order of `LAYERS`: the G4 view, its panels with
/// their words and coins, the dark layer, boxes and edges, the red flash, the bands, the
/// words and the press dot.
pub fn draw_frame(art: &Art, text: &Text, fm: &FontMetrics, f: &Frame) {
    for layer in LAYERS {
        match layer {
            Layer::World => draw_world(art, &f.view),
            Layer::Panels => {
                draw_panel_shapes(&f.view, f.show_time);
                let (hw, hh) = layout::COIN_HALF;
                for (at, scale, alpha) in &f.coins {
                    let (x, y, s, a) = (at.x as f32, at.y as f32, *scale as f32, *alpha as f32);
                    draw_ellipse(x, y, hw as f32 * s, hh as f32 * s, 0.0, c(0.85, 0.62, 0.15, a));
                    draw_ellipse_lines(x, y, hw as f32 * s, hh as f32 * s, 0.0, 1.5, c(1.0, 0.9, 0.5, a));
                }
                for t in &f.panel_texts {
                    text.draw(fm, t);
                }
            }
            Layer::Dark => {
                if f.dark > 0.0 {
                    draw_rectangle(0.0, 0.0, SCREEN_W as f32, SCREEN_H as f32, c(0.0, 0.0, 0.0, f.dark as f32));
                }
            }
            Layer::Boxes => f.boxes.iter().for_each(fill),
            Layer::Edges => {
                for ((x, y, w, h), [r, g, b, a], width) in &f.edges {
                    draw_rectangle_lines(*x as f32, *y as f32, *w as f32, *h as f32, *width as f32, c(*r, *g, *b, *a));
                }
            }
            Layer::RedFlash => {
                if f.red_flash > 0.0 {
                    draw_rectangle(0.0, 0.0, SCREEN_W as f32, SCREEN_H as f32, c(0.95, 0.08, 0.05, f.red_flash as f32));
                }
            }
            Layer::Bands => f.bands.iter().for_each(fill),
            Layer::Texts => {
                for t in &f.texts {
                    text.draw(fm, t);
                }
            }
            Layer::PressDot => {
                if let Some(d) = &f.press_dot {
                    draw_press_dot(d);
                }
            }
        }
    }
}

/// Draw the upright-phone screen (G6 section 7) in window pixels: black, the two phone
/// outlines, the arrow and the word.
pub fn draw_upright(text: &Text, fm: &FontMetrics, u: &UprightScreen) {
    clear_background(BLACK);
    set_default_camera();
    for s in &u.shapes {
        match s {
            UprightShape::Lines { points, width, colour } => {
                let [r, g, b, a] = *colour;
                for w in points.windows(2) {
                    draw_line(w[0].x as f32, w[0].y as f32, w[1].x as f32, w[1].y as f32, *width as f32, c(r, g, b, a));
                }
                // Round joins, so thick outlines have no gaps at their corners.
                for p in points {
                    draw_circle(p.x as f32, p.y as f32, (*width / 2.0) as f32, c(r, g, b, a));
                }
            }
            UprightShape::Triangle { points, colour } => {
                let [r, g, b, a] = *colour;
                let v = |p: P2| vec2(p.x as f32, p.y as f32);
                draw_triangle(v(points[0]), v(points[1]), v(points[2]), c(r, g, b, a));
            }
        }
    }
    text.draw(fm, &u.word);
}

/// The loading screen: one word on black, before the pictures of the game are loaded.
pub fn draw_loading(text: &Text, fm: &FontMetrics, words: &Words) {
    clear_background(BLACK);
    set_virtual_screen();
    text.draw(fm, &crate::screens::loading_item(words));
}

/// Turn the rows of an RGBA picture upside down, in place. A screen capture comes bottom row
/// first (the GL order); a PNG wants the top row first.
pub fn flip_rows(bytes: &mut [u8], width: usize, height: usize) {
    let row = width * 4;
    assert_eq!(bytes.len(), row * height, "RGBA picture of {width}x{height}");
    for y in 0..height / 2 {
        let (top, bottom) = bytes.split_at_mut((height - 1 - y) * row);
        top[y * row..(y + 1) * row].swap_with_slice(&mut bottom[..row]);
    }
}

/// Set every alpha of an RGBA picture to 255 and leave red, green and blue as they are (G6
/// section 10.4: a capture has alpha below 1 in many places).
pub fn set_opaque(bytes: &mut [u8]) {
    for px in bytes.chunks_exact_mut(4) {
        px[3] = 255;
    }
}

/// The lowest alpha of an RGBA picture (255 for an empty one).
pub fn lowest_alpha(bytes: &[u8]) -> u8 {
    bytes.chunks_exact(4).map(|px| px[3]).min().unwrap_or(255)
}

/// Count the distinct colours of an RGBA image (stops counting at `limit`).
pub fn distinct_colours(img: &Image, limit: usize) -> usize {
    let mut seen = std::collections::HashSet::new();
    for px in img.bytes.chunks_exact(4) {
        seen.insert(u32::from_le_bytes([px[0], px[1], px[2], px[3]]));
        if seen.len() >= limit {
            break;
        }
    }
    seen.len()
}
