//! Drawing a `ViewState` with the engine. Everything here only draws; it never touches the
//! rules. Labels are placeholders of the same size and place until words come in G5.

use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Equation, PipelineParams, ShaderSource,
};
use macroquad::prelude::*;

use crate::sheet::{find_marks, ClipId, Marks, Rig, SheetData, P2};
use crate::view::{
    cell_dest, layout, map_path, to_screen, Stage, TimeColour, ViewState, BG_WORLD, CAMP_S, K,
    SCREEN_H, SCREEN_W,
};

/// The data files and sheets of the nine clips, built into the program.
const DATA: [&str; 9] = [
    include_str!("../../../materials/gold-keeper/art/scout_idle.txt"),
    include_str!("../../../materials/gold-keeper/art/scout_look.txt"),
    include_str!("../../../materials/gold-keeper/art/scout_pick.txt"),
    include_str!("../../../materials/gold-keeper/art/scout_run.txt"),
    include_str!("../../../materials/gold-keeper/art/scout_stop.txt"),
    include_str!("../../../materials/gold-keeper/art/hunter_run.txt"),
    include_str!("../../../materials/gold-keeper/art/hunter_stop.txt"),
    include_str!("../../../materials/gold-keeper/art/hunter_reach.txt"),
    include_str!("../../../materials/gold-keeper/art/hunter_lost.txt"),
];
const SHEETS: [&[u8]; 9] = [
    include_bytes!("../../../materials/gold-keeper/art/scout_idle.png"),
    include_bytes!("../../../materials/gold-keeper/art/scout_look.png"),
    include_bytes!("../../../materials/gold-keeper/art/scout_pick.png"),
    include_bytes!("../../../materials/gold-keeper/art/scout_run.png"),
    include_bytes!("../../../materials/gold-keeper/art/scout_stop.png"),
    include_bytes!("../../../materials/gold-keeper/art/hunter_run.png"),
    include_bytes!("../../../materials/gold-keeper/art/hunter_stop.png"),
    include_bytes!("../../../materials/gold-keeper/art/hunter_reach.png"),
    include_bytes!("../../../materials/gold-keeper/art/hunter_lost.png"),
];
const BG: &[u8] = include_bytes!("../../../materials/gold-keeper/art/bg.png");

/// The nine clips' data, parsed from the files built into the program.
pub fn built_in_rig() -> Rig {
    let clips = DATA
        .iter()
        .zip(ClipId::ALL)
        .map(|(t, id)| {
            SheetData::parse(t).unwrap_or_else(|e| panic!("{}: {e}", id.file_stem()))
        })
        .collect();
    Rig { clips }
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
    additive: Material,
}

impl Art {
    /// Load everything. Needs the window (textures live on the GPU).
    pub fn load() -> Self {
        let rig = built_in_rig();
        let mut sheets = Vec::new();
        let mut marks = Vec::new();
        for id in ClipId::ALL {
            let bytes = SHEETS[id.index()];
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
        let bg = Texture2D::from_file_with_format(BG, Some(ImageFormat::Png));
        bg.set_filter(FilterMode::Linear);
        let soft = soft_texture();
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
            additive,
        }
    }

    /// Marks of a hunter frame.
    pub fn marks(&self, id: ClipId, frame: usize) -> Marks {
        self.marks[id.index()].get(frame).copied().unwrap_or_default()
    }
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
    let (sw, sh) = (screen_width(), screen_height());
    let s = (sw / SCREEN_W as f32).min(sh / SCREEN_H as f32);
    let (w, h) = (SCREEN_W as f32 * s, SCREEN_H as f32 * s);
    let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, SCREEN_W as f32, SCREEN_H as f32));
    cam.viewport = Some((
        ((sw - w) / 2.0) as i32,
        ((sh - h) / 2.0) as i32,
        w as i32,
        h as i32,
    ));
    set_camera(&cam);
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
const GOLD: Color = Color::new(1.0, 0.8, 0.28, 1.0);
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

fn placeholder(r: (f64, f64, f64, f64)) {
    let (x, y, w, h) = (r.0 as f32, r.1 as f32, r.2 as f32, r.3 as f32);
    draw_rectangle(x, y, w, h, c(1.0, 1.0, 1.0, 0.14));
    draw_rectangle_lines(x, y, w, h, 1.5, c(1.0, 1.0, 1.0, 0.45));
}

fn text_centred(t: &str, cx: f32, cy: f32, size: f32, colour: Color) {
    let d = measure_text(t, None, size as u16, 1.0);
    draw_text(t, cx - d.width / 2.0, cy + d.offset_y / 2.0 - 2.0, size, colour);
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

/// Draw one tick of the play view.
pub fn draw_view(art: &Art, v: &ViewState) {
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

    // Camp spot: where gold piles up.
    let s_scr = to_screen(CAMP_S, cam, z);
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
        let pt = |a: f64| vec2((s_scr.x + r * a.cos()) as f32, (s_scr.y + 0.42 * r * a.sin()) as f32);
        for i in 0..steps {
            let a0 = facing - half + 2.0 * half * f64::from(i) / f64::from(steps);
            let a1 = facing - half + 2.0 * half * f64::from(i + 1) / f64::from(steps);
            let (p0, p1) = (pt(a0), pt(a1));
            draw_line(p0.x, p0.y, p1.x, p1.y, 9.0, col);
        }
    }

    // Soft shadows under the characters.
    let shadow = |s: &crate::view::SpriteDraw| {
        let board = stage.rig.clip(s.clip).board;
        let at = to_screen(s.at, cam, z);
        soft_spot(
            art,
            at,
            150.0 * board * K * z,
            48.0 * board * K * z,
            c(0.0, 0.0, 0.0, 0.3 * s.alpha as f32),
        );
    };
    if let Some(s) = &v.scout {
        shadow(s);
    }
    if let Some(h) = &v.hunter {
        shadow(h);
    }

    // Recall: a cyan column of light behind the scout.
    if let Some(u) = v.recall_column {
        let height = 320.0 * u * z;
        let strips = 24;
        for i in 0..strips {
            let f = f64::from(i) / f64::from(strips);
            let y = s_scr.y - height * (f + 1.0 / f64::from(strips));
            draw_rectangle(
                (s_scr.x - 30.0 * z) as f32,
                y as f32,
                (60.0 * z) as f32,
                (height / f64::from(strips)) as f32 + 1.0,
                c(0.35, 0.9, 1.0, (0.45 * (1.0 - f)) as f32),
            );
        }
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

    // Homeward: a ring from the scout's feet and a cyan flash.
    if let Some((r, a)) = v.ring {
        draw_circle_lines(s_scr.x as f32, s_scr.y as f32, (r * z) as f32, 4.0, c(0.35, 0.9, 1.0, a as f32));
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

    draw_panels(art, v);
}

fn draw_panels(art: &Art, v: &ViewState) {
    // Kept gold.
    let (hx, hy) = (layout::HEX_CENTRE.0 as f32, layout::HEX_CENTRE.1 as f32);
    hexagon(hx, hy, layout::HEX_SIZE.0 as f32, layout::HEX_SIZE.1 as f32, TEAL, CYAN);
    placeholder(layout::HEX_LABEL);
    let size = (layout::SCORE_SIZE * v.score_scale) as f32;
    text_centred(&v.score.to_string(), hx, layout::SCORE_CENTRE_Y as f32, size, GOLD);

    // Time left.
    if let Some((t, size, colour)) = &v.time_text {
        let (bx, by, bw, bh) = layout::TIME_BAR;
        draw_rectangle(bx as f32, by as f32, bw as f32, bh as f32, c(1.0, 1.0, 1.0, 0.15));
        draw_rectangle(bx as f32, by as f32, (bw * v.time_fraction.clamp(0.0, 1.0)) as f32, bh as f32, c(0.55, 0.8, 1.0, 1.0));
        let col = match colour {
            TimeColour::Normal => c(0.92, 0.96, 1.0, 1.0),
            TimeColour::White => WHITE,
            TimeColour::Orange => c(1.0, 0.6, 0.15, 1.0),
        };
        let d = measure_text(t, None, *size as u16, 1.0);
        let right = (bx - layout::TIME_GAP) as f32;
        draw_text(t, right - d.width, (by + bh / 2.0) as f32 + d.offset_y / 2.0 - 2.0, *size as f32, col);
    }

    // Carried gold over the scout's head; flies to the hexagon in Homeward.
    if let Some(cg) = v.carried {
        let stand = SpriteDrawHead::head(art, v);
        let target = P2::new(layout::HEX_CENTRE.0, layout::HEX_CENTRE.1 + layout::HEX_SIZE.1 / 2.0);
        let f = cg.fly;
        let at = P2::new(lerp(stand.x as f32, target.x as f32, f as f32) as f64, lerp(stand.y as f32, target.y as f32, f as f32) as f64);
        let scale = (1.0 - 0.5 * f) as f32;
        let alpha = (1.0 - f) as f32;
        let text = format!("+{}", cg.gold);
        let size = layout::CARRIED_SIZE as f32 * scale;
        let d = measure_text(&text, None, size as u16, 1.0);
        let tx = at.x as f32 - d.width / 2.0;
        draw_text(&text, tx, at.y as f32, size, Color::new(GOLD.r, GOLD.g, GOLD.b, alpha));
        for i in 0..cg.coins {
            let cx = tx - 18.0 * scale;
            let cy = at.y as f32 - 8.0 * scale - i as f32 * 6.0 * scale;
            draw_ellipse(cx, cy, 13.0 * scale, 5.0 * scale, 0.0, Color::new(0.85, 0.62, 0.15, alpha));
            draw_ellipse_lines(cx, cy, 13.0 * scale, 5.0 * scale, 0.0, 1.5, Color::new(1.0, 0.9, 0.5, alpha));
        }
    }

    // Bank button.
    let (x, y, w, h) = layout::BANK;
    let fill = if v.bank_lit { c(0.1, 0.55, 0.62, 0.95) } else { TEAL };
    draw_rectangle(x as f32, y as f32, w as f32, h as f32, fill);
    draw_rectangle_lines(x as f32, y as f32, w as f32, h as f32, 3.0, CYAN);
    placeholder(layout::BANK_LABEL);
    placeholder(layout::BANK_HINT);
    let (bx, by, bw, bh) = layout::BANK_BAR;
    if v.bank_bar > 0.0 {
        draw_rectangle(bx as f32, by as f32, bw as f32, bh as f32, c(1.0, 1.0, 1.0, 0.12));
        draw_rectangle(bx as f32, by as f32, (bw * v.bank_bar) as f32, bh as f32, CYAN);
    }

    // Map.
    let (mx, my, mw, mh) = layout::MAP_BOX;
    draw_rectangle(mx as f32, my as f32, mw as f32, mh as f32, c(0.0, 0.0, 0.0, 0.5));
    draw_rectangle_lines(mx as f32, my as f32, mw as f32, mh as f32, 2.0, c(0.7, 0.9, 1.0, 0.6));
    placeholder(layout::MAP_LABEL);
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

/// Where the carried gold sits: above the head of the last stop frame at the camp.
struct SpriteDrawHead;

impl SpriteDrawHead {
    fn head(art: &Art, v: &ViewState) -> P2 {
        let s = crate::view::SpriteDraw {
            clip: ClipId::ScoutStop,
            frame: art.stage.rig.clip(ClipId::ScoutStop).frames - 1,
            at: CAMP_S,
            flip: true,
            alpha: 1.0,
        };
        let (x, y, w, _) = cell_dest(&art.stage.rig, &s, v.cam, v.zoom);
        P2::new(x + w / 2.0, y - 8.0)
    }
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
