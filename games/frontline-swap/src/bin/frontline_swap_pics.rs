//! Picture check of the board with its pictures and words (docs/spec/G10b_frontline_swap_web_board.md
//! check 9; before it G10a checks 3 and 9, G9 check 8 and G8 check 10). Runs to its end without
//! a hand on it: one window without sound opens for a short time, draws every word of both word
//! sets at every size the game uses for it, checks the direction of the screen, draws the
//! scenes of `board::screen::word_scenes` and `board::screen::page_scenes` (the keypad, the
//! name line and the BEST 3 box, with scores kept in memory, never a browser's) in the words of
//! this build (English by default, Korean with `--features korean`), writes one PNG per scene
//! and `summary.txt` into the folder given as the first argument (outside the repository), and
//! closes by itself. It plays no sound.
//!
//! It also makes the measurements and overlap checks of docs/spec/G19_frontline_swap_polish.md
//! and writes the measured values into `summary.txt`: the start band with the name line (2.2),
//! the sign over `will_fall` and `pop_wasted` with the longest words (2.3, 2.4, in two scenes set
//! up for them), the result screens without the match HUD (2.5), and the height share of the
//! units and that no unit picture covers a number or a word (2.8). Each check below its limit
//! ends the program with exit code 1 and the scene and values in stderr. The mean grey of the
//! wall of G19 2.7 gave way to the checks of G26 2.1 below.
//!
//! And those of docs/spec/G22_start_band_result_window_code.md: the gap between the lines of the
//! start band in every scene that shows it (2.1), and on the four result screens the pixels
//! where the words and numbers of the match and the SWAP button would be (2.2). A failing check
//! ends the program in the same way.
//!
//! And those of docs/spec/G26_frontline_swap_screen.md 2.1: the background alone (the plain
//! colour and the layers) at five distances over one tile of the wall, each written as a PNG
//! file `bg_<k>_<mm>mm.png`, with the mean grey of its rows; and the contrast of every word and
//! number drawn above y 200 in a match, in the preview and on the start band against the
//! picture of the same moment without words. With `--before <folder>` it also makes check 3 of
//! G26: each picture is compared with the PNG file of the same name in that folder (made at
//! the commit before G26), and every pixel that differs is given to the background, the box of
//! `hud_wasted`, the name tags or the words of the preview, or counted as outside all four.
//!
//! `cargo run --release -p frontline_swap --bin frontline_swap_pics -- <out-folder> [<left> <top>] [--before <folder>]`
//!
//! The two optional numbers place the window: its left and top in points, counted from the
//! top left corner of the main screen with y downwards (negative numbers are allowed). On
//! macOS the window is moved before anything else happens, and the frame read back from the
//! window goes into `summary.txt`. A failure ends the program with exit code 1 and the reason
//! in stderr, without a summary.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use frontline_swap::board::scores::{part_problems, Part};
use frontline_swap::board::screen::{
    band_line_gaps, check_scenes, games_scenes, hidden_on_result, hud_items, is_hud, is_tag, labels, name_line_space, page_scenes, page_screen,
    result_hidden_items, result_ring_items, ring_moment, ring_ticks, screen, screen_with_all_tags, sign_gaps, sign_of, smallest,
    start_band_gaps, tag_plates_overlap, touching_result_lines, under_games_button, unit_cover_gaps, wasted_gaps, word_scenes, Gap, Talk,
    BLACK as BOX_BLACK, RING_MOMENT_NAME, RING_MOMENT_SEEDS, SIGN_YELLOW, WASTED_ORANGE, YELLOW as WORD_YELLOW,
};
use frontline_swap::control::booth::{BUTTON, WORD_SIZE};
use frontline_swap::board::view::{
    art_dir, background_check_distances, background_pictures, height_shares, hunter_height, load_art, outside_pictures, picture_bounds,
    BackgroundMeasure, Draw, Layer, Look, Opaque, Picture, Pictures, What, HEIGHT_SHARE, UNIT_SCALE,
};
use frontline_swap::HitSize;
use frontline_swap::board::words::{sample_texts, sizes, width_at, word_plan, word_step, Label, Lang, Value, Words, KEYS, PAGE_TEXTS};
use frontline_swap::board::{at, Part as BoardPart, Rgba, Shape, View, SCREEN_H, SCREEN_W};
use frontline_swap::control::Control;
use frontline_swap::window::{draw_pictures, exit_on_panic, virtual_camera, ArtTextures, Digits};
use frontline_swap::{Phase, Unit, DEFAULT_SEED};
use macroquad::prelude::*;

/// One scene with what it shows: the pictures, the parts of the overlap check (G10b scenes),
/// and a note on the page for the summary.
struct Scene {
    name: String,
    control: Control,
    look: Look,
    talk: Talk,
    pictures: Pictures,
    parts: Vec<Part>,
    page: String,
}

/// The program gives up and closes after this many seconds.
const TIME_LIMIT: f64 = 50.0;
/// The largest side of a texture.
const TEXTURE_LIMIT: u32 = 4096;

fn conf() -> Conf {
    // Before the window opens: a panic ends the program with exit code 1 and no summary.
    exit_on_panic();
    Conf {
        window_title: "Frontline Swap pictures".to_string(),
        window_width: SCREEN_W as i32,
        window_height: SCREEN_H as i32,
        high_dpi: false,
        window_resizable: false,
        ..Default::default()
    }
}

// The window place and its frame line: the one place of G22 2.3, shared by the picture programs
// and the capture commands of both games.
use glyph_sheet::window_place as place;

/// The size of a texture as the graphics card holds it.
#[cfg(target_os = "macos")]
mod gpu {
    use macroquad::miniquad::gl::{glActiveTexture, glGetIntegerv, GL_TEXTURE0, GL_TEXTURE_2D};

    const GL_TEXTURE_BINDING_2D: u32 = 0x8069;
    const GL_TEXTURE_WIDTH: u32 = 0x1000;
    const GL_TEXTURE_HEIGHT: u32 = 0x1001;

    // Not among the engine's GL functions; part of the system's OpenGL, which the engine uses.
    #[link(name = "OpenGL", kind = "framework")]
    extern "C" {
        fn glGetTexLevelParameteriv(target: u32, level: i32, pname: u32, params: *mut i32);
    }

    /// The GL name, width and height of the texture bound to unit 0, read from the graphics
    /// card. Call it right after the drawing was flushed.
    pub fn bound_texture() -> Option<(u32, u32, u32)> {
        let (mut name, mut w, mut h) = (0i32, 0i32, 0i32);
        // SAFETY: plain GL queries on the thread of the GL context.
        unsafe {
            glActiveTexture(GL_TEXTURE0);
            glGetIntegerv(GL_TEXTURE_BINDING_2D, &mut name);
            glGetTexLevelParameteriv(GL_TEXTURE_2D, 0, GL_TEXTURE_WIDTH, &mut w);
            glGetTexLevelParameteriv(GL_TEXTURE_2D, 0, GL_TEXTURE_HEIGHT, &mut h);
        }
        (name > 0 && w > 0 && h > 0).then_some((name as u32, w as u32, h as u32))
    }
}

#[cfg(not(target_os = "macos"))]
mod gpu {
    /// No size query of the graphics card is used on this system.
    pub fn bound_texture() -> Option<(u32, u32, u32)> {
        None
    }
}

/// A new texture of 1 x 1 px; its engine id shows how many textures were made before it.
fn texture_probe() -> u64 {
    let t = Texture2D::from_rgba8(1, 1, &[0, 0, 0, 0]);
    format!("{:?}", t.raw_miniquad_id())
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or(0)
}

/// Ends the program with exit code 1, without a summary, when a screen capture is not 960 x 540.
fn check_capture_size(img: &Image, what: &str) {
    if f64::from(img.width) != SCREEN_W || f64::from(img.height) != SCREEN_H {
        eprintln!("capture {what}: {} x {}, not {SCREEN_W} x {SCREEN_H}", img.width, img.height);
        std::process::exit(1);
    }
}

/// The two pictures of the direction check (not scenes).
const DIRECTION_FILES: [&str; 2] = ["00_direction_default_camera.png", "00_direction_virtual_screen.png"];

/// The direction check before the scenes: one white box at x 20, y 20, 60 x 30 px on black,
/// drawn once with the engine's default camera and once through the virtual screen, each
/// captured and saved as a PNG (not a scene), then read back from disk: the pixel at (50, 35)
/// must be white and the one at (50, 505) black in both. Ends the program with exit code 1,
/// without a summary, when not.
async fn direction_check(dir: &Path, summary: &mut String) {
    let mut failed = Vec::new();
    for (file, virtual_screen) in [(DIRECTION_FILES[0], false), (DIRECTION_FILES[1], true)] {
        // A few frames first, so the window is on screen before the capture.
        for i in 0..=20 {
            set_default_camera();
            clear_background(BLACK);
            if virtual_screen {
                set_camera(&virtual_camera(screen_width(), screen_height()));
            }
            draw_rectangle(20.0, 20.0, 60.0, 30.0, WHITE);
            if i == 20 {
                let img = get_screen_data();
                check_capture_size(&img, file);
                // The capture comes bottom row first; `export_png` turns it over once.
                img.export_png(dir.join(file).to_str().expect("path"));
            }
            next_frame().await;
        }
        set_default_camera();
        let bytes = std::fs::read(dir.join(file)).expect("direction picture");
        let read = Image::from_file_with_format(&bytes, None).expect("a PNG");
        let rgb = |x: u32, y: u32| {
            let i = ((y * u32::from(read.width) + x) * 4) as usize;
            [read.bytes[i], read.bytes[i + 1], read.bytes[i + 2]]
        };
        let (top, bottom) = (rgb(50, 35), rgb(50, 505));
        if top != [255, 255, 255] || bottom != [0, 0, 0] {
            failed.push(file);
        }
        writeln!(
            summary,
            "direction {file}: {} x {} read back from disk; pixel (50, 35) {top:?} {}, pixel (50, 505) {bottom:?} {}",
            read.width,
            read.height,
            if top == [255, 255, 255] { "white" } else { "NOT WHITE" },
            if bottom == [0, 0, 0] { "black" } else { "NOT BLACK" }
        )
        .unwrap();
    }
    if !failed.is_empty() {
        eprint!("{summary}");
        eprintln!("direction check failed: {failed:?}");
        std::process::exit(1);
    }
}

/// One summary line per texture of the glyph sheets with its size read from the graphics card
/// (a pixel of the sheet drawn alone and flushed; the texture bound last is its texture). Ends
/// the program with exit code 1, without a summary, when a size cannot be read, differs from
/// the layout, or has a side above 4096. Returns the sizes read and the layout value.
fn texture_lines(digits: &Digits, when: &str, summary: &mut String) -> (Vec<(u32, u32)>, u64) {
    let sheets = digits.sheets();
    let layout = sheets.layout();
    let mut failed = Vec::new();
    let mut largest = 0;
    let mut read = Vec::new();
    for (i, &(lw, lh)) in layout.sheets().iter().enumerate() {
        // SAFETY: the engine's own flush, on the main thread.
        unsafe { get_internal_gl().flush() };
        sheets.draw_probe(i);
        unsafe { get_internal_gl().flush() };
        let steps: Vec<String> = layout.steps_of_sheet(i as u32).iter().map(|s| s.to_string()).collect();
        let size = match gpu::bound_texture() {
            Some((name, w, h)) => {
                if (w, h) != (lw, lh) {
                    failed.push(format!("sheet {i}: {w} x {h} on the graphics card, {lw} x {lh} in the layout"));
                }
                if w > TEXTURE_LIMIT || h > TEXTURE_LIMIT {
                    failed.push(format!("sheet {i}: {w} x {h} is above {TEXTURE_LIMIT}"));
                }
                largest = largest.max(w).max(h);
                read.push((w, h));
                format!("{w} x {h} (GL texture {name}; layout {lw} x {lh})")
            }
            None => {
                failed.push(format!("sheet {i}: size not read"));
                "NOT READ".to_string()
            }
        };
        writeln!(
            summary,
            "texture of glyph sheet {i} {when}: {size}; steps {}; {} glyphs",
            steps.join(" "),
            layout.glyphs_on_sheet(i as u32)
        )
        .unwrap();
    }
    writeln!(
        summary,
        "textures {when}: {} glyph sheets; largest side {largest} (limit {TEXTURE_LIMIT}); layout value {:016x}",
        layout.sheets().len(),
        layout.value()
    )
    .unwrap();
    if !failed.is_empty() {
        eprint!("{summary}");
        eprintln!("texture check failed {when}: {failed:?}");
        std::process::exit(1);
    }
    (read, layout.value())
}

/// One summary line per texture of the loaded pictures with its size read from the graphics
/// card (one pixel of it drawn alone and flushed; the texture bound last is its texture). Ends
/// the program with exit code 1, without a summary, when a size cannot be read, differs from
/// the picture, or has a side above 4096.
fn art_texture_lines(art: &ArtTextures, when: &str, summary: &mut String) {
    let mut failed = Vec::new();
    let mut largest = 0;
    let all = art.textures();
    for (name, texture) in &all {
        // SAFETY: the engine's own flush, on the main thread.
        unsafe { get_internal_gl().flush() };
        draw_texture_ex(
            texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(1.0, 1.0)),
                source: Some(Rect::new(0.0, 0.0, 1.0, 1.0)),
                ..Default::default()
            },
        );
        unsafe { get_internal_gl().flush() };
        let (pw, ph) = (texture.width() as u32, texture.height() as u32);
        let size = match gpu::bound_texture() {
            Some((gl, w, h)) => {
                if (w, h) != (pw, ph) {
                    failed.push(format!("{name}: {w} x {h} on the graphics card, {pw} x {ph} as loaded"));
                }
                if w > TEXTURE_LIMIT || h > TEXTURE_LIMIT {
                    failed.push(format!("{name}: {w} x {h} is above {TEXTURE_LIMIT}"));
                }
                largest = largest.max(w).max(h);
                format!("{w} x {h} (GL texture {gl})")
            }
            None => {
                failed.push(format!("{name}: size not read"));
                "NOT READ".to_string()
            }
        };
        writeln!(summary, "texture of {name} {when}: {size}").unwrap();
    }
    writeln!(summary, "picture textures {when}: {}; largest side {largest} (limit {TEXTURE_LIMIT})", all.len()).unwrap();
    if !failed.is_empty() {
        eprint!("{summary}");
        eprintln!("picture texture check failed {when}: {failed:?}");
        std::process::exit(1);
    }
}

/// Count the distinct colours of an RGBA picture (stops counting at `limit`).
fn distinct_colours(bytes: &[u8], limit: usize) -> usize {
    let mut seen = std::collections::HashSet::new();
    for px in bytes.chunks_exact(4) {
        seen.insert(u32::from_le_bytes([px[0], px[1], px[2], px[3]]));
        if seen.len() >= limit {
            break;
        }
    }
    seen.len()
}

fn lowest_alpha(bytes: &[u8]) -> u8 {
    bytes.chunks_exact(4).map(|px| px[3]).min().unwrap_or(255)
}

/// The four result cases of G10a check 9 (G19 2.5).
const RESULT_CASES: [&str; 4] = ["result_crossing", "result_other", "result_nobody", "result_none"];

/// The moment G24 2.2 adds to the G22 2.2 check: the match has just ended, less than 36 ticks
/// after a blocked big hit. G27 2.3: a picture with its own name, from the smallest seed whose
/// match with Planner has it (`ring_moment`); `13_over` stays the end of the default match.
const RING_CASE: &str = RING_MOMENT_NAME;

/// A screen capture of 960 x 540 (bottom row first, the GL order) with its top row first.
fn top_down(bytes: &[u8]) -> Vec<u8> {
    let row = SCREEN_W as usize * 4;
    bytes.chunks_exact(row).rev().flatten().copied().collect()
}

/// A box (x, y, w, h).
type Area = (f64, f64, f64, f64);

/// The pixels of a box with `pad` px around it, inside 960 x 540: x0, y0, x1, y1 (ends left out).
fn pixels_of(b: Area, pad: f64) -> (usize, usize, usize, usize) {
    let x0 = (b.0 - pad).floor().max(0.0) as usize;
    let y0 = (b.1 - pad).floor().max(0.0) as usize;
    let x1 = (b.0 + b.2 + pad).ceil().clamp(0.0, SCREEN_W) as usize;
    let y1 = (b.1 + b.3 + pad).ceil().clamp(0.0, SCREEN_H) as usize;
    (x0, y0, x1, y1)
}

/// G26 2.1: the relative luminance of a colour (as WCAG 2 counts it), 0 to 1.
fn luminance(c: [u8; 3]) -> f64 {
    let lin = |v: u8| {
        let s = f64::from(v) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}

/// The contrast of two colours, 1 to 21 (as WCAG 2 counts it).
fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The words and numbers of a screen: a name, the box the text measurement of the game gives,
/// and the colour.
fn word_items(p: &Pictures, layout: &glyph_sheet::Layout) -> Vec<(String, Area, Rgba)> {
    p.items
        .iter()
        .filter_map(|i| {
            let (name, colour) = match &i.draw {
                Draw::Label(l) => (format!("{} {:?}", l.key, l.text), l.colour),
                Draw::Shape(Shape::Text { text, colour, .. }) => (format!("number {text:?}"), *colour),
                _ => return None,
            };
            picture_bounds(layout, &i.draw).map(|b| (name, b, colour))
        })
        .collect()
}

/// G26 2.1: the box of the sign of a blocked hit (its plate; the yellow edge lies inside it),
/// if the screen draws the sign.
fn sign_area(p: &Pictures) -> Option<Area> {
    p.items.iter().find_map(|i| match (&i.what, &i.draw) {
        (What::WordBox("sign_took"), Draw::Shape(Shape::Rect { x, y, w, h, .. })) => Some((*x, *y, *w, *h)),
        _ => None,
    })
}

/// G26 2.1, the contrast of one word or number: the pixels of its box that were left out
/// because the box of the sign covers them, the pixels measured, and the share of those
/// measured whose contrast is 3 to 1 or more (`None` when none is left).
struct Share {
    left_out: usize,
    measured: usize,
    share: Option<f64>,
}

/// G26 2.1: the share of the pixels inside a box of the picture without words (RGBA, top row
/// first) whose contrast with `colour` at full strength is 3 to 1 or more. With `skip` (the box
/// of the sign, for a word that is not the sign's own), the pixels that box covers are left out,
/// as the team decided at the middle stop of part 32.
fn contrast_share(bare: &[u8], b: Area, colour: Rgba, skip: Option<Area>) -> Share {
    let (x0, y0, x1, y1) = pixels_of(b, 0.0);
    let covered = |x: usize, y: usize| {
        skip.is_some_and(|s| {
            let (sx0, sy0, sx1, sy1) = pixels_of(s, 0.0);
            (sx0..sx1).contains(&x) && (sy0..sy1).contains(&y)
        })
    };
    let (mut left_out, mut n, mut good) = (0usize, 0usize, 0usize);
    for y in y0..y1 {
        for x in x0..x1 {
            if covered(x, y) {
                left_out += 1;
                continue;
            }
            let i = (y * SCREEN_W as usize + x) * 4;
            n += 1;
            good += usize::from(contrast([bare[i], bare[i + 1], bare[i + 2]], [colour[0], colour[1], colour[2]]) >= 3.0);
        }
    }
    Share { left_out, measured: n, share: (n > 0).then(|| good as f64 / n as f64) }
}

/// G26 2.1: the key of a name of `word_items` ("number" for a number).
fn key_of(name: &str) -> &str {
    name.split(' ').next().unwrap_or(name)
}

/// Check 3 of G26: the screen as the commit before G26 drew it at the same moment, and the
/// boxes, as that screen drew them, of three of the four groups of a changed pixel: `hud_wasted`
/// at a count of 0, the two name tags where their plates overlap, and in the preview the tag
/// and the sign (with the box of the sign as it is drawn now).
struct Earlier {
    pictures: Pictures,
    wasted: Vec<Area>,
    tags: Vec<Area>,
    preview: Vec<Area>,
}

/// The things of G26 2.2, 2.3 and 2.5 put back into a scene as the commit before G26 drew them:
/// `hud_wasted` at a count of 0 (G10a section 5), both name tags at a moment their plates
/// overlap (G9 4.4), and in the preview the tag (G10a 4.1) and the sign at 84 px with its top at
/// y 34, 16 px right of the tag if needed (G10a section 5).
fn earlier_scene(s: &Scene, art: &frontline_swap::board::view::Art, layout: &glyph_sheet::Layout, words: &Words) -> Earlier {
    let mut p = s.pictures.clone();
    let (mut wasted, mut tags, mut preview_boxes) = (Vec::new(), Vec::new(), Vec::new());
    let bounds = |pic: &Picture| picture_bounds(layout, &pic.draw);
    // The tags, each right after its unit as the picture board draws them.
    let all = screen_with_all_tags(&s.control, &s.look, &s.talk, art, layout, words);
    if tag_plates_overlap(&all) && !p.items.iter().any(|i| is_tag(i.what)) {
        for u in Unit::BOTH {
            let pair: Vec<Picture> = all.items.iter().filter(|i| matches!(i.what, What::TagPlate(v) | What::Tag(v) if v == u)).cloned().collect();
            tags.extend(pair.iter().filter_map(bounds));
            if let Some(k) = p.items.iter().position(|i| i.what == What::Unit(u)) {
                for (j, item) in pair.into_iter().enumerate() {
                    p.items.insert(k + 1 + j, item);
                }
            }
        }
    }
    let preview = s.control.preview().is_some();
    let m = View::of(&s.control).m;
    if !preview && m.phase() == Phase::Walking && m.counts().wasted == 0 {
        let l = Label::left("hud_wasted", words.text("hud_wasted", &[("count", Value::Whole(0))]), 28.0, 24.0, 522.0, WASTED_ORANGE);
        let item = Picture { what: What::Word("hud_wasted"), draw: Draw::Label(l) };
        wasted.extend(bounds(&item));
        let k = p.items.iter().rposition(|i| matches!(i.what, What::Word("btn_hint" | "will_fall" | "unit_down"))).map_or(p.items.len(), |k| k + 1);
        p.items.insert(k, item);
    }
    if preview {
        let text = words.text("tag_preview", &[]);
        let tw = width_at(layout, word_step("tag_preview", 30.0, &text), &text, 30.0);
        let tag = (18.0, 18.0, tw + 32.0, 48.0);
        let items = vec![
            Picture { what: What::WordBox("tag_preview"), draw: Draw::Shape(Shape::Rect { x: tag.0, y: tag.1, w: tag.2, h: tag.3, colour: at(BOX_BLACK, 0.65) }) },
            Picture { what: What::Word("tag_preview"), draw: Draw::Label(Label::left("tag_preview", text, 30.0, 34.0, 54.0, WORD_YELLOW)) },
        ];
        preview_boxes.extend(items.iter().filter_map(bounds));
        let k = p.items.iter().position(|i| i.what == What::WordBox("preview_frame")).map_or(0, |k| k + 1);
        for (j, item) in items.into_iter().enumerate() {
            p.items.insert(k + j, item);
        }
        if let Some((unit, a)) = sign_of(&s.look) {
            let now: Vec<usize> =
                p.items.iter().enumerate().filter(|(_, i)| matches!(i.what, What::WordBox("sign_took") | What::Word("sign_took"))).map(|(k, _)| k).collect();
            preview_boxes.extend(now.iter().filter_map(|&k| bounds(&p.items[k])));
            let text = words.text("sign_took", &[("unit", Value::Text(words.unit(unit)))]);
            let sw = width_at(layout, word_step("sign_took", 84.0, &text), &text, 84.0) + 48.0;
            let (x, y) = ((SCREEN_W / 2.0 - sw / 2.0).max(tag.0 + tag.2 + 16.0), 34.0);
            let old = vec![
                Picture { what: What::WordBox("sign_took"), draw: Draw::Shape(Shape::Rect { x, y, w: sw, h: 104.0, colour: at(BOX_BLACK, 0.75 * a) }) },
                Picture { what: What::WordBox("sign_took"), draw: Draw::Shape(Shape::Edge { x, y, w: sw, h: 104.0, thickness: 6.0, colour: at(SIGN_YELLOW, a) }) },
                Picture {
                    what: What::Word("sign_took"),
                    draw: Draw::Label(Label::centred(layout, "sign_took", text, 84.0, x + sw / 2.0, y + 80.0, at(SIGN_YELLOW, a))),
                },
            ];
            preview_boxes.extend(old.iter().filter_map(bounds));
            if let Some(&first) = now.first() {
                for &k in now.iter().rev() {
                    p.items.remove(k);
                }
                for (j, item) in old.into_iter().enumerate() {
                    p.items.insert(first + j, item);
                }
            }
        }
    }
    Earlier { pictures: p, wasted, tags, preview: preview_boxes }
}

/// A scene with the plain colour and the wall layer in one colour, all else as it is.
fn backdrop_in(p: &Pictures, colour: Rgba) -> Pictures {
    let mut q = p.clone();
    for item in &mut q.items {
        let place = match (item.what, &item.draw) {
            (What::G8(BoardPart::Background), Draw::Shape(Shape::Rect { x, y, w, h, .. })) | (What::Layer(Layer::Wall), Draw::Tile { x, y, w, h, .. }) => {
                Some((*x, *y, *w, *h))
            }
            _ => None,
        };
        if let Some((x, y, w, h)) = place {
            item.draw = Draw::Shape(Shape::Rect { x, y, w, h, colour });
        }
    }
    q
}

/// The px around each box of a group of check 3, for the soft edges of words and shapes.
const GROUP_PAD: f64 = 2.0;

fn in_boxes(boxes: &[Area], x: usize, y: usize) -> bool {
    boxes.iter().any(|&b| {
        let (x0, y0, x1, y1) = pixels_of(b, GROUP_PAD);
        x >= x0 && x < x1 && y >= y0 && y < y1
    })
}

/// The groups of check 3, in the order a pixel is given to them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Group {
    Wasted,
    Tags,
    Preview,
    Background,
    Outside,
}

fn group_of(e: &Earlier, backdrop: &[bool], x: usize, y: usize) -> Group {
    if in_boxes(&e.wasted, x, y) {
        Group::Wasted
    } else if in_boxes(&e.tags, x, y) {
        Group::Tags
    } else if in_boxes(&e.preview, x, y) {
        Group::Preview
    } else if backdrop[y * SCREEN_W as usize + x] {
        Group::Background
    } else {
        Group::Outside
    }
}

/// What check 3 found in one picture.
struct Changes {
    changed: usize,
    groups: [usize; 5],
    first_outside: Option<(usize, usize)>,
    /// Pixels of y 0 to 439 where the background does not show.
    not_background: usize,
    /// The largest difference of a colour channel from y 272 down, over the pixels of the
    /// background group in none of the other three.
    low_diff: u8,
}

fn count_changes(new: &[u8], old: &[u8], backdrop: &[bool], e: &Earlier) -> Changes {
    let w = SCREEN_W as usize;
    let mut c = Changes { changed: 0, groups: [0; 5], first_outside: None, not_background: 0, low_diff: 0 };
    for y in 0..SCREEN_H as usize {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let differs = new[i..i + 3] != old[i..i + 3];
            let group = group_of(e, backdrop, x, y);
            if y < 440 && !backdrop[y * w + x] {
                c.not_background += 1;
            }
            if y >= 272 && group == Group::Background {
                for k in 0..3 {
                    c.low_diff = c.low_diff.max(new[i + k].abs_diff(old[i + k]));
                }
            }
            if differs {
                c.changed += 1;
                c.groups[group as usize] += 1;
                if group == Group::Outside && c.first_outside.is_none() {
                    c.first_outside = Some((x, y));
                }
            }
        }
    }
    c
}

/// The pixels of two pictures (top row first) inside the boxes, each counted once (2 px around
/// each box): how many, and how many have the same red, green and blue.
fn compare_in(a: &[u8], b: &[u8], areas: &[(f64, f64, f64, f64)]) -> (usize, usize) {
    let (w, h) = (SCREEN_W as i64, SCREEN_H as i64);
    let mut seen = std::collections::HashSet::new();
    let (mut n, mut same) = (0, 0);
    for &(x, y, bw, bh) in areas {
        let (x0, y0) = ((x.floor() as i64 - 2).max(0), (y.floor() as i64 - 2).max(0));
        let (x1, y1) = (((x + bw).ceil() as i64 + 2).min(w), ((y + bh).ceil() as i64 + 2).min(h));
        for yy in y0..y1 {
            for xx in x0..x1 {
                if !seen.insert((xx, yy)) {
                    continue;
                }
                let i = ((yy * w + xx) * 4) as usize;
                n += 1;
                if a[i..i + 3] == b[i..i + 3] {
                    same += 1;
                }
            }
        }
    }
    (n, same)
}

#[macroquad::main(conf)]
async fn main() {
    // The window place comes first; `--before <folder>` (G26 check 3) is not part of it.
    let args: Vec<String> = std::env::args().collect();
    let before_at = args.iter().position(|a| a == "--before");
    let place_args: Vec<String> = args.iter().enumerate().filter(|(k, _)| before_at.is_none_or(|b| *k != b && *k != b + 1)).map(|(_, a)| a.clone()).collect();
    let asked = place::asked_place(&place_args, 2);
    let moved = asked.is_some_and(|(left, top)| place::move_to(left, top));
    let frame_after_move = place::frame_line("after the move", asked);
    let dir = PathBuf::from(std::env::args().nth(1).filter(|d| !d.is_empty()).expect("give the output folder"));
    std::fs::create_dir_all(&dir).expect("output folder");
    // G26 check 3: the folder of the pictures of the commit before G26, if given.
    let before: Option<PathBuf> = before_at.map(|k| PathBuf::from(args.get(k + 1).filter(|d| !d.is_empty()).expect("give the folder after --before")));

    let mut summary = String::new();
    match asked {
        Some(_) if moved => writeln!(summary, "window place asked: moved").unwrap(),
        Some(_) => writeln!(summary, "window place asked: NOT moved (no window found)").unwrap(),
        None => writeln!(summary, "window place: not asked").unwrap(),
    }
    writeln!(summary, "{frame_after_move}").unwrap();

    // The digits and letters: every size baked once while loading.
    let first = texture_probe();
    let loading = get_time();
    let mut digits = Digits::load();
    let loading = get_time() - loading;
    let after_loading = texture_probe();
    writeln!(
        summary,
        "glyph loading: {loading:.2} s; {} textures made for {} glyph sheets of the plan {:?}",
        after_loading - first - 1,
        digits.sheets().layout().sheets().len(),
        word_plan().iter().map(|(s, chars)| format!("{s}:{}", chars.iter().collect::<String>())).collect::<Vec<_>>()
    )
    .unwrap();
    let sheets_after_loading = texture_lines(&digits, "after loading", &mut summary);

    // Check 3: every key of both word sets at every size the game draws it at (each unit name
    // and digits in its placeholders) is drawn once; no glyph outside the plan may be asked for.
    let words = Words::active();
    let mut drawn = 0;
    set_default_camera();
    clear_background(BLACK);
    set_camera(&virtual_camera(screen_width(), screen_height()));
    for lang in Lang::BOTH {
        let set = Words::of(lang);
        for key in KEYS {
            for &size in sizes(key, lang) {
                for text in sample_texts(&set, key) {
                    digits.draw_label(&Label::left(key, text, size, 0.0, 100.0, [255, 255, 255, 255]));
                    drawn += 1;
                }
            }
        }
    }
    // And the texts of G10b that are not words of the files (name, keys, rows of the box).
    for (key, size, chars) in PAGE_TEXTS {
        digits.draw_label(&Label::left(key, chars.to_string(), size, 0.0, 100.0, [255, 255, 255, 255]));
        drawn += 1;
    }
    // And the word of the GAMES button of G11, in both sets.
    for lang in Lang::BOTH {
        digits.draw_label(&Label::left("btn_games", Words::of(lang).text("btn_games", &[]), WORD_SIZE, 0.0, 100.0, [255, 255, 255, 255]));
        drawn += 1;
    }
    next_frame().await;
    writeln!(
        summary,
        "words drawn after loading: {drawn} lines of both word sets at every size the game uses, and the name, key and row texts; glyphs asked for outside the plan: {}; words of this build: {:?}",
        digits.misses(),
        words.lang
    )
    .unwrap();

    // The pictures: read, decoded and sent to the graphics card once.
    let before_art = texture_probe();
    let loading = get_time();
    let loaded = load_art(&art_dir());
    let art = ArtTextures::upload(&loaded);
    let loading = get_time() - loading;
    let after_art = texture_probe();
    writeln!(
        summary,
        "pictures loading: {loading:.2} s; {} textures made; clips loaded: {}; layers loaded: {}; not loaded: {:?}",
        after_art - before_art - 1,
        art.art.clips.as_ref().map_or(0, Vec::len),
        art.art.layers.iter().filter(|l| l.is_some()).count(),
        loaded.problems
    )
    .unwrap();
    if !loaded.problems.is_empty() {
        eprint!("{summary}");
        eprintln!("pictures not loaded: {:?}", loaded.problems);
        std::process::exit(1);
    }
    // G19 2.8: the height share of each unit at s_u, from the sheets as read.
    let opaque = Opaque::of(&loaded).expect("all clips loaded");
    drop(loaded);
    let mut g19_failed: Vec<String> = Vec::new();
    for s in height_shares(&opaque) {
        writeln!(
            summary,
            "G19 2.8 height share: {} at s_u {UNIT_SCALE}: lowest non-transparent height of its walk and stand frames {:.1} px ({:?} frame {}), full column {} px, share {:.3} (at least {HEIGHT_SHARE})",
            s.unit.name(),
            s.lowest,
            s.clip,
            s.frame,
            s.column,
            s.share
        )
        .unwrap();
        if s.share < HEIGHT_SHARE {
            g19_failed.push(format!("2.8 height share of {} {:.3}", s.unit.name(), s.share));
        }
    }
    let big_cell = art.art.clip(frontline_swap::board::view::Clip::BigStand).map_or(0.0, |d| d.cell.1);
    writeln!(summary, "G19 2.8: the big hunter {} px, the BIG cell height x s_u {:.1} px", hunter_height(HitSize::Big), big_cell * UNIT_SCALE).unwrap();
    if hunter_height(HitSize::Big) <= big_cell * UNIT_SCALE {
        g19_failed.push("2.8 the big hunter is not taller than BIG as drawn".to_string());
    }
    art_texture_lines(&art, "after loading", &mut summary);

    // The scenes of G10a and of G10b (the keypad, the name line and the BEST 3 box, from pages
    // whose scores are kept in memory), and the checks that every panel, column, number, name
    // tag and text lies inside, that no two lines of a result screen touch and that no two
    // parts of the keypad, the name line or the BEST 3 box overlap.
    let layout = digits.sheets().layout().clone();
    let mut scenes: Vec<Scene> = word_scenes(DEFAULT_SEED)
        .into_iter()
        .map(|s| {
            let pictures = screen(&s.control, &s.look, &s.talk, &art.art, &layout, &words);
            Scene { name: s.name, control: s.control, look: s.look, talk: s.talk, pictures, parts: Vec::new(), page: String::new() }
        })
        .collect();
    for s in page_scenes(DEFAULT_SEED) {
        let (pictures, parts) = page_screen(&s.page, &s.look, &s.talk, &art.art, &layout, &words);
        let page = format!(
            " name={:?} keypad={:?} keypad_name={:?} mine={:?} place={:?} rows={} parts={}",
            s.page.name(),
            s.page.keypad_from(),
            s.page.keypad().map(|k| k.name().to_string()),
            s.page.mine().map(|r| r.line()),
            s.page.mine().and_then(|r| s.page.board().place(r)),
            s.page.board().rows().len(),
            parts.len()
        );
        scenes.push(Scene { name: s.name, control: s.page.control().clone(), look: s.look, talk: s.talk, pictures, parts, page });
    }
    // G11 check 7: pages of the booth set with the GAMES button (a store in memory, no name of
    // a browser); no text may lie under the button.
    let mut under_button = Vec::new();
    for s in games_scenes(DEFAULT_SEED) {
        let (pictures, parts) = page_screen(&s.page, &s.look, &s.talk, &art.art, &layout, &words);
        let shown = s.page.games_button_shown();
        for problem in under_games_button(&pictures, &layout) {
            under_button.push(format!("{} {problem}", s.name));
        }
        let page = format!(" GAMES button shown={shown} name={:?} parts={}", s.page.name(), parts.len());
        scenes.push(Scene { name: s.name, control: s.page.control().clone(), look: s.look, talk: s.talk, pictures, parts, page });
    }
    // G19 2.3 and 2.4: the states set up for the sign over `will_fall` and for `pop_wasted`
    // with the longest pop-up words.
    for s in check_scenes(&words, &layout) {
        let pictures = screen(&s.control, &s.look, &s.talk, &art.art, &layout, &words);
        scenes.push(Scene { name: s.name, control: s.control, look: s.look, talk: s.talk, pictures, parts: Vec::new(), page: String::new() });
    }
    // G27 2.3: the moment of G24 2.2 from another seed, after every earlier scene, so the names
    // of the earlier pictures stay.
    match ring_moment() {
        Some((seed, s)) => {
            writeln!(
                summary,
                "G27 2.3: the moment of G24 2.2 (a match with Planner that has just ended less than 36 ticks after a blocked big hit): the smallest seed of {}..={} that has it is {seed}; {} ticks since the blocked big hit; distance {} mm",
                RING_MOMENT_SEEDS.start(),
                RING_MOMENT_SEEDS.end(),
                ring_ticks(&s.look).map_or("-".to_string(), |t| t.to_string()),
                s.control.real().distance()
            )
            .unwrap();
            let pictures = screen(&s.control, &s.look, &s.talk, &art.art, &layout, &words);
            scenes.push(Scene { name: s.name, control: s.control, look: s.look, talk: s.talk, pictures, parts: Vec::new(), page: String::new() });
        }
        None => {
            writeln!(summary, "G27 2.3: no seed of {}..={} has the moment of G24 2.2", RING_MOMENT_SEEDS.start(), RING_MOMENT_SEEDS.end()).unwrap();
        }
    }
    // G19 2.2, 2.3, 2.4 and 2.8 in every scene where they apply; below a limit the program ends
    // with a failure that names the scene.
    let checks: [(&str, fn(&Pictures, &frontline_swap::board::view::Art, &Opaque, &glyph_sheet::Layout) -> Vec<Gap>); 4] = [
        ("2.2 start band and name line", |p, _, _, l| start_band_gaps(p, l)),
        ("2.3 sign and will_fall", |p, _, _, l| sign_gaps(p, l)),
        ("2.4 pop_wasted", |p, _, _, l| wasted_gaps(p, l)),
        ("2.8 no unit picture covers a number or a word", |p, a, o, l| unit_cover_gaps(p, a, o, l)),
    ];
    for (what, f) in checks {
        let mut least: Option<(String, Gap)> = None;
        let mut count = 0;
        let mut in_scenes = 0;
        for s in &scenes {
            let gaps = f(&s.pictures, &art.art, &opaque, &layout);
            if gaps.is_empty() {
                continue;
            }
            in_scenes += 1;
            // One line for each scene of 2.2, 2.3 and 2.4; for 2.8 only the smallest of all.
            if !what.starts_with("2.8") {
                if let Some(g) = smallest(&gaps) {
                    writeln!(summary, "G19 {what}: {}: {} gaps, the smallest {}", s.name, gaps.len(), g.line()).unwrap();
                }
            }
            for g in gaps {
                count += 1;
                if !g.ok() {
                    g19_failed.push(format!("{what}: {} {}", s.name, g.line()));
                    writeln!(summary, "G19 {what} BELOW THE LIMIT: {} {}", s.name, g.line()).unwrap();
                }
                if least.as_ref().is_none_or(|(_, l)| g.gap < l.gap) {
                    least = Some((s.name.clone(), g));
                }
            }
        }
        match least {
            Some((scene, g)) => writeln!(summary, "G19 {what}: {count} gaps in {in_scenes} scenes, the smallest in {scene}: {}", g.line()).unwrap(),
            None => {
                g19_failed.push(format!("{what}: nothing measured"));
                writeln!(summary, "G19 {what}: NOTHING MEASURED").unwrap();
            }
        }
    }
    // G22 2.1: in every scene that shows the start band, the lines of the band keep their least
    // gap from each other; below it the program ends with a failure that names the scene.
    let mut g22_failed: Vec<String> = Vec::new();
    let mut band_least: Option<(String, Gap)> = None;
    let mut band_scenes = Vec::new();
    for s in &scenes {
        let gaps = band_line_gaps(&s.pictures, &layout);
        let Some(g) = smallest(&gaps) else { continue };
        writeln!(summary, "G22 2.1 lines of the start band: {}: {} gaps, the smallest {}", s.name, gaps.len(), g.line()).unwrap();
        band_scenes.push(s.name.clone());
        for g in gaps {
            if !g.ok() {
                g22_failed.push(format!("2.1 {} {}", s.name, g.line()));
                writeln!(summary, "G22 2.1 BELOW THE LIMIT: {} {}", s.name, g.line()).unwrap();
            }
            if band_least.as_ref().is_none_or(|(_, l)| g.gap < l.gap) {
                band_least = Some((s.name.clone(), g));
            }
        }
    }
    match band_least {
        Some((scene, g)) => {
            writeln!(summary, "G22 2.1 lines of the start band, {:?}: {} scenes, the smallest in {scene}: {}", words.lang, band_scenes.len(), g.line()).unwrap()
        }
        None => g22_failed.push("2.1 no scene shows the start band".to_string()),
    }
    // The scene with the name line holds the name WWWWWWWW.
    if !band_scenes.iter().any(|n| n == "start_band_name_line") {
        g22_failed.push("2.1 the start band with the name WWWWWWWW was not measured".to_string());
    }
    // G24 2.1: in every scene with the name line, each line of the band keeps 4 px from its box,
    // the box keeps 6 px from every column and number (both in the G19 2.2 gaps), and the words
    // lie inside the 1 px edge without touching it; below a limit the program ends with a failure.
    let mut g24_failed: Vec<String> = Vec::new();
    let mut name_scenes = Vec::new();
    for s in &scenes {
        let Some(space) = name_line_space(&s.pictures, &layout) else { continue };
        let gaps = start_band_gaps(&s.pictures, &layout);
        let band: Vec<&Gap> = gaps.iter().filter(|g| g.b == "name line box").collect();
        let columns: Vec<&Gap> = gaps.iter().filter(|g| g.a == "name line box").collect();
        let least = |v: &[&Gap]| v.iter().map(|g| g.gap).fold(f64::INFINITY, f64::min);
        writeln!(
            summary,
            "G24 2.1 name line: {}: band line to box at least {:.1} px (at least 4, {} lines); box to a column or its number at least {:.1} px (at least 6, {} boxes); space between the words and the inner side of the edge: left {:.1}, top {:.1}, right {:.1}, bottom {:.1} (above 0)",
            s.name,
            least(&band),
            band.len(),
            least(&columns),
            columns.len(),
            space[0],
            space[1],
            space[2],
            space[3]
        )
        .unwrap();
        if band.len() != 3 || columns.len() != 4 {
            g24_failed.push(format!("2.1 {}: {} band lines and {} columns and numbers measured", s.name, band.len(), columns.len()));
        }
        for g in band.iter().chain(columns.iter()) {
            if !g.ok() {
                g24_failed.push(format!("2.1 {} {}", s.name, g.line()));
                writeln!(summary, "G24 2.1 BELOW THE LIMIT: {} {}", s.name, g.line()).unwrap();
            }
        }
        if space.iter().any(|&d| d <= 0.0) {
            g24_failed.push(format!("2.1 {}: the words touch the edge of the box: {space:?}", s.name));
            writeln!(summary, "G24 2.1 WORDS TOUCH THE EDGE: {} {space:?}", s.name).unwrap();
        }
        name_scenes.push(s.name.clone());
    }
    if !name_scenes.iter().any(|n| n == "start_band_name_line") {
        g24_failed.push("2.1 the name line with the name WWWWWWWW was not measured".to_string());
    }
    writeln!(summary, "G24 2.1 name line, {:?}: {} scenes measured", words.lang, name_scenes.len()).unwrap();
    writeln!(summary, "GAMES button {BUTTON:?}: texts under it in the preview, start band and result scenes: {}", under_button.len()).unwrap();
    for u in &under_button {
        writeln!(summary, "TEXT UNDER THE GAMES BUTTON: {u}").unwrap();
    }
    let mut all_inside = true;
    let mut none_touch = true;
    let mut none_overlap = true;
    for s in &scenes {
        for (what, b) in outside_pictures(&layout, &s.pictures) {
            all_inside = false;
            writeln!(summary, "OUTSIDE 960x540: {} {what:?} {b:?}", s.name).unwrap();
        }
        let touching = touching_result_lines(&layout, &s.pictures);
        if !touching.is_empty() {
            none_touch = false;
            writeln!(summary, "RESULT LINES TOUCH: {} {touching:?}", s.name).unwrap();
        }
        for problem in part_problems(&s.parts) {
            none_overlap = false;
            writeln!(summary, "OVERLAP: {} {problem}", s.name).unwrap();
        }
    }
    writeln!(summary, "panels, columns, numbers, name tags and texts inside 960x540 in every scene: {all_inside}").unwrap();
    writeln!(summary, "no two lines of a result screen touch: {none_touch}").unwrap();
    writeln!(
        summary,
        "no two parts of the keypad, the name line or the BEST 3 box overlap (with the result lines and the words of the start band), and the words of each key and band lie inside it: {none_overlap}"
    )
    .unwrap();
    // Something of these outside the screen, two result lines that touch, or two parts that
    // overlap end the program with exit code 1, as the direction check does, without a summary.
    if !all_inside || !none_touch || !none_overlap || !under_button.is_empty() {
        eprint!("{summary}");
        eprintln!("a column, number, name tag, panel or text lies outside 960x540, two result lines touch, two parts overlap, or a text lies under the GAMES button");
        std::process::exit(1);
    }
    if !g19_failed.is_empty() || !g22_failed.is_empty() || !g24_failed.is_empty() {
        eprint!("{summary}");
        eprintln!("G19 checks below a limit: {g19_failed:?}; G22 checks failed: {g22_failed:?}; G24 checks failed: {g24_failed:?}");
        std::process::exit(1);
    }

    direction_check(&dir, &mut summary).await;

    let mid = texture_probe();
    let start = get_time();
    let mut warm = 0;
    let mut next = 0;
    let mut empty = 0;
    let mut lowest_written = 255u8;
    let mut result_cases = 0;
    // G26 2.1 contrast and check 3.
    let mut g26_failed: Vec<String> = Vec::new();
    let mut contrast_words = 0;
    let mut contrast_scenes = 0;
    let mut lowest_share: Option<(f64, String, String, Area)> = None;
    let mut sign_overlaps = 0;
    let mut wholly_under: Vec<(String, String)> = Vec::new();
    let mut overlapped: Vec<(String, String)> = Vec::new();
    let mut clear_of_sign: std::collections::BTreeMap<String, Vec<(String, String, f64)>> = std::collections::BTreeMap::new();
    let mut unchanged: Vec<String> = Vec::new();
    let mut changed_files = 0;
    let mut self_checked = false;
    let mut g22_cases = 0;
    let mut ring_cases = 0;
    while next < scenes.len() && get_time() - start < TIME_LIMIT {
        let scene = &scenes[next];
        let (name, c, look, talk, pictures) = (&scene.name, &scene.control, &scene.look, &scene.talk, &scene.pictures);
        draw_pictures(pictures, &art, &mut digits);
        // A few frames first, so the window is on screen before the first capture.
        if warm < 20 {
            warm += 1;
        } else {
            let mut img = get_screen_data();
            check_capture_size(&img, name);
            // Every alpha 255, red, green and blue as read (G6 section 10.4).
            let read_alpha = lowest_alpha(&img.bytes);
            for px in img.bytes.chunks_exact_mut(4) {
                px[3] = 255;
            }
            let written_alpha = lowest_alpha(&img.bytes);
            lowest_written = lowest_written.min(written_alpha);
            let colours = distinct_colours(&img.bytes, 100_000);
            if colours <= 1 {
                empty += 1;
            }
            let file = format!("{:02}_{name}.png", next + 1);
            // G26 2.1: in a match, in the preview and on the start band (not on the result
            // screen or under the keypad), every word and number drawn above y 200 against the
            // picture of the same moment without words.
            let layered = pictures.items.iter().any(|i| matches!(i.what, What::WordBox("result_layer" | "name_layer")));
            let high: Vec<(String, Area, Rgba)> = word_items(pictures, &layout).into_iter().filter(|(_, b, _)| b.1 < 200.0).collect();
            if !layered && !high.is_empty() {
                let mut bare = pictures.clone();
                bare.items.retain(|i| !matches!(i.draw, Draw::Label(_) | Draw::Shape(Shape::Text { .. })));
                draw_pictures(&bare, &art, &mut digits);
                let bg = top_down(&get_screen_data().bytes);
                let mut least: Option<(f64, String, Area)> = None;
                let sign = sign_area(pictures);
                for (word, b, colour) in high {
                    // The team's decision at the middle stop of part 32: where the sign is
                    // drawn, a word or number whose box overlaps the sign's box is measured
                    // without the pixels that the sign's box covers; the sign's own word as before.
                    let skip = sign.filter(|_| key_of(&word) != "sign_took");
                    let s = contrast_share(&bg, b, colour, skip);
                    contrast_words += 1;
                    if s.left_out > 0 {
                        sign_overlaps += 1;
                        overlapped.push((file.clone(), word.clone()));
                        match s.share {
                            Some(v) => writeln!(
                                summary,
                                "G26 2.1 contrast under the sign: {file}: {word} (key {}): {} pixels left out under the sign box, {} measured, share {:.2}% over those",
                                key_of(&word),
                                s.left_out,
                                s.measured,
                                v * 100.0
                            )
                            .unwrap(),
                            None => {
                                writeln!(
                                    summary,
                                    "G26 2.1 contrast under the sign: {file}: {word} (key {}): wholly under the sign box ({} pixels left out, none left to measure)",
                                    key_of(&word),
                                    s.left_out
                                )
                                .unwrap();
                                wholly_under.push((file.clone(), word.clone()));
                            }
                        }
                    } else if let Some(v) = s.share {
                        clear_of_sign.entry(key_of(&word).to_string()).or_default().push((file.clone(), word.clone(), v));
                    }
                    let Some(share) = s.share else { continue };
                    if share < 0.95 {
                        g26_failed.push(format!("2.1 contrast {file} {word} {b:?}: {:.1}%", share * 100.0));
                    }
                    if least.as_ref().is_none_or(|(l, _, _)| share < *l) {
                        least = Some((share, word, b));
                    }
                }
                if let Some((share, word, b)) = least {
                    writeln!(summary, "G26 2.1 contrast: {file}: the lowest share {:.2}% for {word} (box x {:.1}, y {:.1}, {:.1} x {:.1})", share * 100.0, b.0, b.1, b.2, b.3).unwrap();
                    if lowest_share.as_ref().is_none_or(|(l, ..)| share < *l) {
                        lowest_share = Some((share, file.clone(), word, b));
                    }
                }
                contrast_scenes += 1;
            }
            // G26 check 3: compared with the picture of the same name made before G26.
            if let Some(before) = &before {
                let new = top_down(&img.bytes);
                let old = std::fs::read(before.join(&file)).ok().and_then(|b| Image::from_file_with_format(&b, Some(ImageFormat::Png)).ok());
                match old {
                    None => g26_failed.push(format!("check 3: {file} not found in the earlier folder")),
                    Some(old) if old.bytes.len() != new.len() => g26_failed.push(format!("check 3: {file}: the earlier picture is {} x {}", old.width, old.height)),
                    Some(old) if old.bytes.chunks_exact(4).zip(new.chunks_exact(4)).all(|(a, b)| a[..3] == b[..3]) => unchanged.push(file.clone()),
                    Some(old) => {
                        changed_files += 1;
                        let earlier = earlier_scene(scene, &art.art, &layout, &words);
                        let shade = |colour: Rgba, digits: &mut Digits| {
                            draw_pictures(&backdrop_in(&earlier.pictures, colour), &art, digits);
                            top_down(&get_screen_data().bytes)
                        };
                        let black = shade([0, 0, 0, 255], &mut digits);
                        let white = shade([255, 255, 255, 255], &mut digits);
                        let backdrop: Vec<bool> = black.chunks_exact(4).zip(white.chunks_exact(4)).map(|(a, b)| a[..3] != b[..3]).collect();
                        let c = count_changes(&new, &old.bytes, &backdrop, &earlier);
                        writeln!(
                            summary,
                            "G26 check 3: {file}: {} pixels differ: background {}, hud_wasted {}, name tags {}, words of the preview {}, outside all four {}{}; pixels of y 0..439 where the background does not show {}; largest channel difference of the background from y 272 down {} (at most 1)",
                            c.changed,
                            c.groups[Group::Background as usize],
                            c.groups[Group::Wasted as usize],
                            c.groups[Group::Tags as usize],
                            c.groups[Group::Preview as usize],
                            c.groups[Group::Outside as usize],
                            c.first_outside.map_or(String::new(), |(x, y)| format!(" (the first at x {x}, y {y})")),
                            c.not_background,
                            c.low_diff
                        )
                        .unwrap();
                        if c.groups[Group::Outside as usize] > 0 || c.low_diff > 1 {
                            g26_failed.push(format!("check 3 {file}: outside {} (first {:?}), largest difference from y 272 down {}", c.groups[Group::Outside as usize], c.first_outside, c.low_diff));
                        }
                        // Once: a changed pixel put into the middle of a unit is counted as
                        // outside (on a copy; nothing of it is written).
                        if !self_checked && !layered && scene.control.preview().is_none() {
                            if let Some(Draw::Sprite(sp)) = pictures.find(What::Unit(Unit::Big)) {
                                if let Some(b) = art.art.clip(sp.clip).and_then(|d| opaque.on_screen(sp, d)) {
                                    let (x0, y0, x1, y1) = pixels_of(b, 0.0);
                                    let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
                                    let spot = (cy..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).find(|&(x, y)| group_of(&earlier, &backdrop, x, y) == Group::Outside && (y > cy || x >= cx));
                                    if let Some((x, y)) = spot {
                                        let mut planted = new.clone();
                                        let i = (y * SCREEN_W as usize + x) * 4;
                                        for k in 0..3 {
                                            planted[i + k] = if old.bytes[i + k] > 127 { 0 } else { 255 };
                                        }
                                        let p = count_changes(&planted, &old.bytes, &backdrop, &earlier);
                                        let caught = p.groups[Group::Outside as usize] == c.groups[Group::Outside as usize] + 1;
                                        writeln!(
                                            summary,
                                            "G26 check 3, the check can fail: {file}: a changed pixel put at x {x}, y {y} in the middle of BIG (its box x {:.1}, y {:.1}, {:.1} x {:.1}): outside {} -> {} ({}); not written",
                                            b.0,
                                            b.1,
                                            b.2,
                                            b.3,
                                            c.groups[Group::Outside as usize],
                                            p.groups[Group::Outside as usize],
                                            if caught { "counted as outside" } else { "NOT COUNTED" }
                                        )
                                        .unwrap();
                                        if !caught {
                                            g26_failed.push(format!("check 3: the pixel put into BIG in {file} was not counted as outside"));
                                        }
                                        self_checked = true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // G19 2.5: on the four result screens the pixels where the HUD would be are the same
            // as in a picture of the same moment with the HUD left out. A third picture with the
            // HUD drawn under the dark layer shows that the comparison sees the HUD.
            if RESULT_CASES.contains(&name.as_str()) {
                let areas: Vec<(f64, f64, f64, f64)> = hud_items(c, &words).iter().filter_map(|i| picture_bounds(&layout, &i.draw)).collect();
                let mut without = pictures.clone();
                without.items.retain(|i| !is_hud(i.what));
                let mut with = pictures.clone();
                let at = with.items.iter().position(|i| i.what == frontline_swap::board::view::What::WordBox("result_layer")).unwrap_or(0);
                for (k, item) in hud_items(c, &words).into_iter().enumerate() {
                    with.items.insert(at + k, item);
                }
                let shot = |p: &Pictures, digits: &mut Digits| {
                    draw_pictures(p, &art, digits);
                    top_down(&get_screen_data().bytes)
                };
                let a = top_down(&img.bytes);
                let b = shot(&without, &mut digits);
                let h = shot(&with, &mut digits);
                let (n, same_b) = compare_in(&a, &b, &areas);
                let (_, same_h) = compare_in(&a, &h, &areas);
                writeln!(
                    summary,
                    "G19 2.5 result screen: {file}: {n} pixels where the HUD would be ({} boxes); differ from the picture with the HUD left out: {}; differ from a picture with the HUD under the layer: {}",
                    areas.len(),
                    n - same_b,
                    n - same_h
                )
                .unwrap();
                if same_b != n || pictures.items.iter().any(|i| is_hud(i.what)) {
                    g19_failed.push(format!("2.5 {name}: the HUD shows through ({} pixels differ)", n - same_b));
                }
                result_cases += 1;

                // G22 2.2: the same for the words and numbers of the match and the SWAP button.
                let hidden = result_hidden_items(c, look, talk, &art.art, &layout, &words);
                let areas: Vec<(f64, f64, f64, f64)> = hidden.iter().filter_map(|i| picture_bounds(&layout, &i.draw)).collect();
                let mut without = pictures.clone();
                without.items.retain(|i| !hidden_on_result(i.what));
                let mut with = pictures.clone();
                for (k, item) in hidden.iter().cloned().enumerate() {
                    with.items.insert(at + k, item);
                }
                let b = shot(&without, &mut digits);
                let h = shot(&with, &mut digits);
                let (n, same_b) = compare_in(&a, &b, &areas);
                let (_, same_h) = compare_in(&a, &h, &areas);
                let shown: Vec<String> = pictures.items.iter().filter(|i| hidden_on_result(i.what)).map(|i| format!("{:?}", i.what)).collect();
                writeln!(
                    summary,
                    "G22 2.2 result screen: {file}: {n} pixels where the words and numbers of the match and the SWAP button would be ({} boxes: {}); differ from the picture with them left out: {}; differ from a picture with them under the layer: {}; of them drawn: {}",
                    areas.len(),
                    hidden.iter().map(|i| format!("{:?}", i.what)).collect::<Vec<_>>().join(","),
                    n - same_b,
                    n - same_h,
                    shown.len()
                )
                .unwrap();
                if areas.is_empty() || same_b != n || !shown.is_empty() {
                    g22_failed.push(format!("2.2 {name}: {} boxes, {} pixels differ, drawn {shown:?}", areas.len(), n - same_b));
                }
                g22_cases += 1;
            }
            // G24 2.2: the moment added to the G22 2.2 check. The match has just ended, less than
            // 36 ticks after a blocked big hit: the pixels where the ring would be are the same as
            // in a picture with the ring left out, and not all the same as in a picture with the
            // ring drawn under the dark layer.
            if name == RING_CASE {
                let ticks = ring_ticks(look);
                let rings = result_ring_items(c, look, talk, &art.art, &layout, &words);
                let areas: Vec<(f64, f64, f64, f64)> = rings.iter().filter_map(|i| picture_bounds(&layout, &i.draw)).collect();
                let at = pictures.items.iter().position(|i| i.what == frontline_swap::board::view::What::WordBox("result_layer"));
                let mut without = pictures.clone();
                without.items.retain(|i| !matches!(i.what, frontline_swap::board::view::What::BlockRing(_)));
                let mut with = pictures.clone();
                for (k, item) in rings.iter().cloned().enumerate() {
                    with.items.insert(at.unwrap_or(0) + k, item);
                }
                let a = top_down(&img.bytes);
                draw_pictures(&without, &art, &mut digits);
                let b = top_down(&get_screen_data().bytes);
                draw_pictures(&with, &art, &mut digits);
                let h = top_down(&get_screen_data().bytes);
                let (n, same_b) = compare_in(&a, &b, &areas);
                let (_, same_h) = compare_in(&a, &h, &areas);
                let drawn = pictures.items.iter().filter(|i| matches!(i.what, frontline_swap::board::view::What::BlockRing(_))).count();
                // The whole G22 2.2 comparison at this moment too, with the ring among the items.
                let hidden = result_hidden_items(c, look, talk, &art.art, &layout, &words);
                let all_areas: Vec<(f64, f64, f64, f64)> = hidden.iter().filter_map(|i| picture_bounds(&layout, &i.draw)).collect();
                let mut all_without = pictures.clone();
                all_without.items.retain(|i| !hidden_on_result(i.what));
                let mut all_with = pictures.clone();
                for (k, item) in hidden.iter().cloned().enumerate() {
                    all_with.items.insert(at.unwrap_or(0) + k, item);
                }
                draw_pictures(&all_without, &art, &mut digits);
                let all_b = top_down(&get_screen_data().bytes);
                draw_pictures(&all_with, &art, &mut digits);
                let all_h = top_down(&get_screen_data().bytes);
                let (all_n, all_same_b) = compare_in(&a, &all_b, &all_areas);
                let (_, all_same_h) = compare_in(&a, &all_h, &all_areas);
                let shown: Vec<String> = pictures.items.iter().filter(|i| hidden_on_result(i.what)).map(|i| format!("{:?}", i.what)).collect();
                writeln!(
                    summary,
                    "G22 2.2 result screen: {file}: {all_n} pixels where the words and numbers of the match, the SWAP button and the ring would be ({} boxes: {}); differ from the picture with them left out: {}; differ from a picture with them under the layer: {}; of them drawn: {}",
                    all_areas.len(),
                    hidden.iter().map(|i| format!("{:?}", i.what)).collect::<Vec<_>>().join(","),
                    all_n - all_same_b,
                    all_n - all_same_h,
                    shown.len()
                )
                .unwrap();
                if all_areas.is_empty() || all_same_b != all_n || !shown.is_empty() {
                    g22_failed.push(format!("2.2 {name}: {} boxes, {} pixels differ, drawn {shown:?}", all_areas.len(), all_n - all_same_b));
                }
                g22_cases += 1;
                writeln!(
                    summary,
                    "G24 2.2 result screen: {file}: {} ticks since the blocked big hit; {n} pixels where the ring would be ({} rings); differ from the picture with the ring left out: {}; differ from a picture with the ring under the layer: {}; rings drawn: {drawn}",
                    ticks.map_or("NO RING, -".to_string(), |t| t.to_string()),
                    areas.len(),
                    n - same_b,
                    n - same_h
                )
                .unwrap();
                let over = c.preview().is_none() && c.real().phase() == Phase::Over;
                if !over || at.is_none() || ticks.is_none_or(|t| t >= 36) || areas.is_empty() || same_b != n || same_h == n || drawn > 0 {
                    g24_failed.push(format!(
                        "2.2 {name}: over {over}, layer {}, ticks {ticks:?}, {} rings, {} pixels differ without, {} with the ring under the layer, drawn {drawn}",
                        at.is_some(),
                        areas.len(),
                        n - same_b,
                        n - same_h
                    ));
                }
                ring_cases += 1;
            }
            // The capture comes bottom row first (the GL order); `export_png` turns it over
            // once, so the file is the right way round.
            img.export_png(dir.join(&file).to_str().expect("path"));
            let (m, preview) = match c.preview() {
                Some(p) => (p.rules(), true),
                None => (c.real(), false),
            };
            writeln!(
                summary,
                "{file} {} phase={:?} clock={} front={} hp={}:{} down={}:{} crossing={} mm={} tick={} struck_ago={:?}:{:?} blocked_ago={:?}:{:?} hits={} pops={} wasted_ago={:?} over={} words={} items={} plain={} size={}x{} lowest alpha read={read_alpha} written={written_alpha} colours={colours} {}{}",
                if preview { "preview" } else { "real" },
                m.phase(),
                m.clock(),
                m.front().name(),
                m.hp(Unit::Big),
                m.hp(Unit::Small),
                m.down_time(Unit::Big),
                m.down_time(Unit::Small),
                m.crossing(),
                m.distance(),
                look.tick(),
                look.struck_ago(Unit::Big),
                look.struck_ago(Unit::Small),
                look.blocked_ago(Unit::Big),
                look.blocked_ago(Unit::Small),
                m.hits_in_view().iter().map(|h| format!("{:?}@{}", h.size, h.clock - m.clock())).collect::<Vec<_>>().join(","),
                talk.shown().iter().map(|(p, _)| p.key).collect::<Vec<_>>().join(","),
                talk.wasted_ago(),
                if m.phase() == Phase::Over { format!("{:.1}s", c.over_seconds()) } else { "-".to_string() },
                labels(pictures).iter().map(|l| l.key).collect::<Vec<_>>().join(","),
                pictures.items.len(),
                pictures.plain,
                img.width,
                img.height,
                if colours > 1 { "non-empty" } else { "EMPTY" },
                scene.page
            )
            .unwrap();
            next += 1;
        }
        next_frame().await;
    }
    let end = texture_probe();
    writeln!(
        summary,
        "texture check over all scenes: probe ids {mid} -> {end}, {next} screen captures ({}); digits drawn that were not baked: {}",
        if end == mid + next as u64 + 1 { "no other texture made" } else { "TEXTURE MADE" },
        digits.misses()
    )
    .unwrap();
    writeln!(
        summary,
        "pictures {next}/{}; empty {empty}; lowest alpha written over all PNGs {lowest_written}; seconds {:.1}",
        scenes.len(),
        get_time() - start
    )
    .unwrap();
    let sheets_at_end = texture_lines(&digits, "after the last scene", &mut summary);
    let sheets_same = sheets_at_end == sheets_after_loading;
    writeln!(
        summary,
        "glyph sheets after loading and after the last scene: count, sizes and layout value {}",
        if sheets_same { "the same" } else { "NOT THE SAME" }
    )
    .unwrap();
    art_texture_lines(&art, "after the last scene", &mut summary);
    // G26 2.1: the background alone (the plain colour and the layers, without units, words or
    // HUD) at five distances over one tile of the wall, each written as a PNG file.
    let distances = background_check_distances(&art.art);
    if distances.len() != 5 {
        g26_failed.push(format!("2.1 {} distances for the background alone", distances.len()));
    }
    for (k, &mm) in distances.iter().enumerate() {
        draw_pictures(&background_pictures(&art.art, mm), &art, &mut digits);
        let mut img = get_screen_data();
        check_capture_size(&img, "background alone");
        for px in img.bytes.chunks_exact_mut(4) {
            px[3] = 255;
        }
        let measure = BackgroundMeasure::of(&top_down(&img.bytes), SCREEN_W as usize);
        let file = format!("bg_{}_{mm}mm.png", k + 1);
        img.export_png(dir.join(&file).to_str().expect("path"));
        writeln!(summary, "G26 2.1 background alone: {file} at {mm} mm: {}", measure.line()).unwrap();
        if !measure.ok() {
            g26_failed.push(format!("2.1 background alone at {mm} mm: {}", measure.line()));
        }
    }
    match &lowest_share {
        Some((share, file, word, b)) => writeln!(
            summary,
            "G26 2.1 contrast, {:?}: {contrast_words} words and numbers above y 200 in {contrast_scenes} scenes; the lowest share of background pixels with a contrast of 3 to 1 or more {:.2}% (at least 95%) for {word} in {file}, box x {:.1}, y {:.1}, {:.1} x {:.1}",
            words.lang,
            share * 100.0,
            b.0,
            b.1,
            b.2,
            b.3
        )
        .unwrap(),
        None => g26_failed.push("2.1 contrast: no word measured".to_string()),
    }
    // The words that the sign overlaps, and the pictures where their keys are drawn clear of it.
    writeln!(
        summary,
        "G26 2.1 contrast, {:?}: {sign_overlaps} words or numbers overlap the sign box (its pixels left out), {} of them wholly under it",
        words.lang,
        wholly_under.len()
    )
    .unwrap();
    for (file, word) in &overlapped {
        let key = key_of(word);
        let wholly = wholly_under.iter().any(|(f, w)| f == file && w == word);
        match clear_of_sign.get(key) {
            Some(clear) => {
                let list: Vec<String> = clear.iter().map(|(f, w, v)| format!("{f} {w} {:.2}%", v * 100.0)).collect();
                writeln!(
                    summary,
                    "G26 2.1 contrast, key {key} ({word} in {file}{}): drawn clear of the sign in {}",
                    if wholly { ", wholly under the sign" } else { "" },
                    list.join("; ")
                )
                .unwrap();
            }
            None => writeln!(
                summary,
                "G26 2.1 contrast, key {key} ({word} in {file}{}): no picture draws this key clear of the sign",
                if wholly { ", wholly under the sign" } else { "" }
            )
            .unwrap(),
        }
    }
    if let Some(before) = &before {
        writeln!(
            summary,
            "G26 check 3 against the earlier folder {:?}: {changed_files} pictures changed; {} the same: {}",
            before.file_name().unwrap_or_default(),
            unchanged.len(),
            unchanged.join(" ")
        )
        .unwrap();
        if !self_checked {
            g26_failed.push("check 3: the pixel put into a unit was not tried".to_string());
        }
    }
    writeln!(summary, "{}", place::frame_line("at the end", asked)).unwrap();
    if result_cases != RESULT_CASES.len() {
        g19_failed.push(format!("2.5 {result_cases} of {} result screens compared", RESULT_CASES.len()));
    }
    writeln!(
        summary,
        "G19 checks of the picture program (2.2, 2.3, 2.4, 2.5, 2.8): {}",
        if g19_failed.is_empty() { "all within their limits".to_string() } else { format!("BELOW A LIMIT: {g19_failed:?}") }
    )
    .unwrap();
    // The four result cases and the moment of G24 2.2.
    if g22_cases != RESULT_CASES.len() + 1 {
        g22_failed.push(format!("2.2 {g22_cases} of {} result screens compared", RESULT_CASES.len() + 1));
    }
    writeln!(
        summary,
        "G22 checks of the picture program (2.1, 2.2): {}",
        if g22_failed.is_empty() { "all pass".to_string() } else { format!("FAILED: {g22_failed:?}") }
    )
    .unwrap();
    if ring_cases != 1 {
        g24_failed.push(format!("2.2 the moment {RING_CASE} compared {ring_cases} times"));
    }
    writeln!(
        summary,
        "G24 checks of the picture program (2.1, 2.2): {}",
        if g24_failed.is_empty() { "all pass".to_string() } else { format!("FAILED: {g24_failed:?}") }
    )
    .unwrap();
    writeln!(
        summary,
        "G26 checks of the picture program (2.1{}): {}",
        if before.is_some() { ", check 3" } else { "" },
        if g26_failed.is_empty() { "all pass".to_string() } else { format!("FAILED: {g26_failed:?}") }
    )
    .unwrap();
    // A failure ends with exit code 1 and no summary file.
    if next < scenes.len()
        || empty > 0
        || digits.misses() > 0
        || scenes.iter().any(|s| s.pictures.plain)
        || !sheets_same
        || !g19_failed.is_empty()
        || !g22_failed.is_empty()
        || !g24_failed.is_empty()
        || !g26_failed.is_empty()
    {
        eprint!("{summary}");
        eprintln!(
            "pictures {next}/{}, empty {empty}, glyphs not baked {}, sheets the same {sheets_same}, G19 checks below a limit {g19_failed:?}, G22 checks failed {g22_failed:?}, G24 checks failed {g24_failed:?}, G26 checks failed {g26_failed:?}",
            scenes.len(),
            digits.misses()
        );
        std::process::exit(1);
    }
    std::fs::write(dir.join("summary.txt"), &summary).expect("summary");
    print!("{summary}");
}
