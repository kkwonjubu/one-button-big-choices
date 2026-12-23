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
//! And those of docs/spec/G34_preview_rings_and_clean_result_screens.md: at the four result
//! screens and the moment of G24 2.2 the pixels where the bars would be (2.2, G38 F4); after the
//! earlier scenes the new pictures of 2.4 (`down_scenes`, not compared). With `--earlier
//! <folder>` (check 2) each earlier picture is compared with the PNG file of the same name in
//! that folder in every channel, and the changed pixels are explained by the way of `exact`; a
//! pixel put into the middle of BIG is found by it once in every run. With `--rings` it only
//! measures the rings of the preview over one loop (2.1), and with `--loop` also writes the 111
//! steps of that loop as `loop_<step>.png` (for the team; not compared).
//!
//! And those of docs/spec/G35_frontline_swap_result_lines.md: the gaps of 2.2 on every result
//! screen (`result_gaps`), and after every earlier scene the new pictures of check 7 (the four
//! cases at their longest, not compared). With `--g35-before <folder>` (check 6) each earlier
//! picture is compared with the PNG file of the same name in that folder in every channel: a
//! picture without the result screen must be the same, one with it may differ only in the boxes
//! of the old lines (`G35_OLD_BOXES`) and of the new ones; a pixel put next to such a box is
//! found by it once in every run.
//!
//! And those of docs/spec/G37_frontline_swap_next_hit_words.md: after every earlier scene the
//! pictures of its check 7 (`g37_scenes`).
//!
//! And those of docs/spec/G38_frontline_swap_health_bars.md: after every earlier scene the new
//! pictures of check 7 (`g38_scenes`, not compared). With `--g38-before <folder>` (check 6) each
//! earlier picture the game draws now is compared with the PNG file of the same name in that
//! folder (drawn by the game before G38) in every channel: it may differ only in the old places
//! of the columns, the blocks, their numbers, `will_fall` and `unit_down`, and in the new places
//! of the bars, the tags, `will_fall` and `unit_down` (`g38_boxes`); a pixel put next to such a
//! place, and one changed by 2 levels in a word that stays, are found by it once in every run.
//!
//! `cargo run --release -p frontline_swap --bin frontline_swap_pics -- <out-folder> [<left> <top>] [--before <folder>] [--earlier <folder>] [--g35-before <folder>] [--g38-before <folder>]`
//! `cargo run --release -p frontline_swap --bin frontline_swap_pics -- <out-folder> [<left> <top>] --rings [--loop]`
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
    band_line_gaps, button_box, button_word_boxes, check_scenes, down_label, down_scenes, games_scenes, grown, hidden_on_result, hud_items, is_bar,
    is_hud, is_tag, labels, match_items, name_line_space, page_scenes, page_screen, result_bar_items, result_hidden_items, result_ring_items,
    ring_moment, ring_ticks, screen, screen_with_all_tags, g35_scenes, longest_cases, result_gaps, with_fix_lines, LAST_LINE_ABOVE, LAST_LINE_BELOW, MINE_LINE_BELOW,
    sign_gaps, sign_of, smallest, start_band_gaps, tag_plates_overlap, touching_result_lines, under_games_button, unit_cover_gaps, wasted_gaps,
    word_scenes, Gap, Talk, BLACK as BOX_BLACK, RING_BOX_GROW, RING_MOMENT_NAME, RING_MOMENT_SEEDS, SIGN_YELLOW, WASTED_ORANGE,
    YELLOW as WORD_YELLOW,
};
use frontline_swap::control::booth::{BUTTON, WORD_SIZE};
use frontline_swap::board::view::{
    art_dir, background_check_distances, background_pictures, height_shares, hunter_height, load_art, outside_pictures, picture_bounds,
    preview_loop, BackgroundMeasure, Draw, Layer, Look, Opaque, Picture, Pictures, ViewScene, What, UNIT_SCALE,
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

/// G34 check 2 (j): the radius 70 and growth 20 of the rings of the preview at the commit before
/// G34 (G8 5.5), for the picture with the earlier rings put back.
const EARLIER_RING_FROM: f64 = 70.0;
const EARLIER_RING_GROWS: f64 = 20.0;

/// G34 check 2 (j): the scene with the earlier things put back, at their place in the drawing
/// order: the rings of the preview at their earlier radius, and on the result screen the two
/// bars, with G38 in the place of the columns, under the layer (the screen of the match
/// filtered by the rule before G34 2.2).
/// `None` when the scene has nothing to put back.
fn put_back(s: &Scene, art: &frontline_swap::board::view::Art, layout: &glyph_sheet::Layout, words: &Words) -> Option<Pictures> {
    let mut p = s.pictures.clone();
    let mut changed = false;
    if let Some(pr) = s.control.preview() {
        let k = pr.steps() % frontline_swap::board::PREVIEW_LOOP_STEPS;
        let now = frontline_swap::board::preview_rings(pr.steps());
        let earlier = [0u64, 30].map(|offset| EARLIER_RING_FROM + EARLIER_RING_GROWS * (((k + offset) % 60) as f64 / 60.0));
        let mut n = 0;
        for i in p.items.iter_mut() {
            if let (What::G8(BoardPart::Ring), Draw::Shape(Shape::Ring { r, .. })) = (i.what, &mut i.draw) {
                assert!(n < 2 && *r == now[n].0, "{}: the rings of the preview are those of preview_rings", s.name);
                *r = earlier[n];
                n += 1;
                changed = true;
            }
        }
    }
    if let Some(layer) = p.items.iter().position(|i| i.what == What::WordBox("result_layer")) {
        let m = match_items(&s.control, &s.look, &s.talk, art, layout, words);
        let kept = |hidden: &dyn Fn(What) -> bool| m.items.iter().filter(|i| !is_hud(i.what) && !hidden(i.what)).cloned().collect::<Vec<Picture>>();
        // What lies under the layer now is the screen of the match by the rule of G34 2.2; the
        // rule before it left the columns in, but not the numbers above them. Since G38 F1 the
        // bars stand in the place of the columns: their parts but the HP.
        if p.items[..layer] == kept(&hidden_on_result)[..] {
            p.items.splice(..layer, kept(&|w| hidden_on_result(w) && !(is_bar(w) && !matches!(w, What::G8(BoardPart::Hp(_))))));
            changed = true;
        }
    }
    changed.then_some(p)
}

/// G34 check 2 (j) for one picture: the pixels (rows from the top) that differ from the earlier
/// picture in any channel, those of them that the way of (j) does not explain, and the first
/// of those.
#[derive(Debug, Default, PartialEq)]
struct Exact {
    changed: usize,
    unexplained: usize,
    first: Option<(usize, usize)>,
}

impl Exact {
    fn miss(&mut self, x: usize, y: usize) {
        self.unexplained += 1;
        self.first.get_or_insert((x, y));
    }
}

/// G34: an error unless every picture of `pictures` (a name and its bytes) has the full size of
/// the screen, 960 x 540 pixels of four bytes each.
fn full_size(pictures: &[(&str, &[u8])]) -> Result<(), String> {
    let want = SCREEN_W as usize * SCREEN_H as usize * 4;
    match pictures.iter().find(|(_, p)| p.len() != want) {
        Some((name, p)) => Err(format!("the picture {name} has {} bytes, not {want} ({SCREEN_W} x {SCREEN_H} x 4)", p.len())),
        None => Ok(()),
    }
}

/// The places (x, y; rows from the top) where two pictures differ in any channel.
fn differ_at(a: &[u8], b: &[u8]) -> Vec<(usize, usize)> {
    let w = SCREEN_W as usize;
    a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate().filter(|(_, (p, q))| p != q).map(|(i, _)| (i % w, i / w)).collect()
}

/// G34 check 2 (j): `now` against `earlier`. Without the words of SMALL: every changed pixel is
/// explained when the picture with the earlier things put back (`back`) is the same as the
/// earlier picture in every pixel; a pixel where they differ is unexplained. With the words of
/// SMALL (`words`: their box now; `without_now` and `without_back`: the picture now and the one
/// put back, each without those words): `now` may differ from `without_now` only inside the box
/// of the words, and the earlier picture from `without_back` only in a box of the same size at
/// the same height (wherever it lies from left to right).
/// An error when that is not the case for every picture it takes.
fn exact(now: &[u8], earlier: &[u8], back: &[u8], words: Option<((usize, usize, usize, usize), &[u8], &[u8])>) -> Result<Exact, String> {
    full_size(&[("now", now), ("earlier", earlier), ("put back", back)])?;
    if let Some((_, without_now, without_back)) = words {
        full_size(&[("now without the words", without_now), ("put back without the words", without_back)])?;
    }
    let mut e = Exact { changed: differ_at(now, earlier).len(), ..Exact::default() };
    match words {
        None => {
            for (x, y) in differ_at(back, earlier) {
                e.miss(x, y);
            }
        }
        Some(((x0, y0, x1, y1), without_now, without_back)) => {
            for (x, y) in differ_at(now, without_now) {
                if !(x0..x1).contains(&x) || !(y0..y1).contains(&y) {
                    e.miss(x, y);
                }
            }
            let old = differ_at(earlier, without_back);
            let (lo, hi) = old.iter().fold((usize::MAX, 0), |(lo, hi), &(x, _)| (lo.min(x), hi.max(x + 1)));
            let too_wide = !old.is_empty() && hi - lo > x1 - x0;
            for (x, y) in old {
                if too_wide || !(y0..y1).contains(&y) {
                    e.miss(x, y);
                }
            }
        }
    }
    Ok(e)
}

/// G35 check 6 (i): the boxes (x, y, w, h) of the lines that this step changes, as the code at
/// 9fa5817, the commit before G35, drew them in each picture of the result screen that this
/// program makes: measured with that code before anything was changed, by a test file that ran
/// once and was then removed (it is in no commit). The name of the picture without `.png`, the
/// language, the key of the line (`res_counts` only here, for its old box).
const G35_OLD_BOXES: [(&str, Lang, &str, f64, f64, f64, f64); 132] = [
    ("13_over", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("13_over", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("13_over", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("18_result_crossing", Lang::English, "fall_line", 156.96800231933594, 316.0, 646.9119873046875, 26.0),
    ("18_result_crossing", Lang::English, "next_line", 207.84799194335938, 344.0, 545.1519775390625, 26.0),
    ("18_result_crossing", Lang::English, "res_counts", 198.6300048828125, 377.15789794921875, 561.8663330078125, 22.105255126953125),
    ("18_result_crossing", Lang::English, "res_again", 275.6186828613281, 439.6000061035156, 409.1080017089844, 29.866668701171875),
    ("19_result_other", Lang::English, "fall_line", 102.93199920654297, 316.0, 754.9840087890625, 25.0),
    ("19_result_other", Lang::English, "next_line", 234.51199340820313, 344.0, 491.8239440917969, 26.0),
    ("19_result_other", Lang::English, "res_counts", 221.4300079345703, 377.15789794921875, 516.266357421875, 22.105255126953125),
    ("19_result_other", Lang::English, "res_again", 275.6186828613281, 439.6000061035156, 409.1080017089844, 29.866668701171875),
    ("20_result_nobody", Lang::English, "fall_line", 95.03599548339844, 316.0, 770.7760620117188, 26.0),
    ("20_result_nobody", Lang::English, "next_line", 163.41200256347656, 344.0, 634.02392578125, 26.0),
    ("20_result_nobody", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("20_result_nobody", Lang::English, "res_again", 275.6186828613281, 439.6000061035156, 409.1080017089844, 29.866668701171875),
    ("21_result_none", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("21_result_none", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("21_result_none", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("21_result_none", Lang::English, "res_again", 275.6186828613281, 439.6000061035156, 409.1080017089844, 29.866668701171875),
    ("22_result_0_other_rows", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("22_result_0_other_rows", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("22_result_0_other_rows", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("22_result_0_other_rows", Lang::English, "res_enter_name", 314.8046875, 441.4666748046875, 331.3426513671875, 27.066650390625),
    ("23_keypad_empty", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("23_keypad_empty", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("23_keypad_empty", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("23_keypad_empty", Lang::English, "res_enter_name", 314.8046875, 441.4666748046875, 331.3426513671875, 27.066650390625),
    ("24_keypad_refused_ok", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("24_keypad_refused_ok", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("24_keypad_refused_ok", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("24_keypad_refused_ok", Lang::English, "res_enter_name", 314.8046875, 441.4666748046875, 331.3426513671875, 27.066650390625),
    ("25_keypad_8_letters_w", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("25_keypad_8_letters_w", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("25_keypad_8_letters_w", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("25_keypad_8_letters_w", Lang::English, "res_enter_name", 314.8046875, 441.4666748046875, 331.3426513671875, 27.066650390625),
    ("26_result_with_name", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("26_result_with_name", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("26_result_with_name", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("26_result_with_name", Lang::English, "res_again", 275.6186828613281, 439.6000061035156, 409.1080017089844, 29.866668701171875),
    ("28_result_1_other_row_rank_1", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("28_result_1_other_row_rank_1", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("28_result_1_other_row_rank_1", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("28_result_1_other_row_rank_1", Lang::English, "res_enter_name", 314.8046875, 441.4666748046875, 331.3426513671875, 27.066650390625),
    ("29_result_3_other_rows_rank_1", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("29_result_3_other_rows_rank_1", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("29_result_3_other_rows_rank_1", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("29_result_3_other_rows_rank_1", Lang::English, "res_enter_name", 314.8046875, 441.4666748046875, 331.3426513671875, 27.066650390625),
    ("30_result_3_other_rows_rank_4", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("30_result_3_other_rows_rank_4", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("30_result_3_other_rows_rank_4", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("30_result_3_other_rows_rank_4", Lang::English, "res_enter_name", 314.8046875, 441.4666748046875, 331.3426513671875, 27.066650390625),
    ("32_games_result_first", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("32_games_result_first", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("32_games_result_first", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("32_games_result_first", Lang::English, "res_enter_name", 314.8046875, 441.4666748046875, 331.3426513671875, 27.066650390625),
    ("33_games_result_with_name", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("33_games_result_with_name", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("33_games_result_with_name", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("33_games_result_with_name", Lang::English, "res_again", 275.6186828613281, 439.6000061035156, 409.1080017089844, 29.866668701171875),
    ("35_games_result_3_other_rows_rank_4", Lang::English, "fall_line", 277.47198486328125, 316.0, 405.90399169921875, 26.0),
    ("35_games_result_3_other_rows_rank_4", Lang::English, "next_line", 268.8800048828125, 344.0, 423.0880126953125, 26.0),
    ("35_games_result_3_other_rows_rank_4", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("35_games_result_3_other_rows_rank_4", Lang::English, "res_enter_name", 314.8046875, 441.4666748046875, 331.3426513671875, 27.066650390625),
    ("38_over_ring_moment", Lang::English, "fall_line", 95.03599548339844, 316.0, 770.7760620117188, 26.0),
    ("38_over_ring_moment", Lang::English, "next_line", 163.41200256347656, 344.0, 634.02392578125, 26.0),
    ("38_over_ring_moment", Lang::English, "res_counts", 215.73001098632813, 377.15789794921875, 527.6663818359375, 22.105255126953125),
    ("13_over", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("13_over", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("13_over", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("18_result_crossing", Lang::Korean, "fall_line", 205.19908142089844, 329.69232177734375, 548.9111938476563, 25.84613037109375),
    ("18_result_crossing", Lang::Korean, "next_line", 295.5941467285156, 357.69232177734375, 369.0441589355469, 23.076934814453125),
    ("18_result_crossing", Lang::Korean, "res_counts", 323.3500061035156, 388.5, 313.1499938964844, 20.0),
    ("18_result_crossing", Lang::Korean, "res_again", 352.8369445800781, 438.30767822265625, 255.48922729492188, 26.923095703125),
    ("19_result_other", Lang::Korean, "fall_line", 158.81907653808594, 329.69232177734375, 641.6713256835938, 25.846160888671875),
    ("19_result_other", Lang::Korean, "next_line", 286.0541687011719, 357.69232177734375, 388.1241760253906, 23.076934814453125),
    ("19_result_other", Lang::Korean, "res_counts", 346.1499938964844, 388.5, 267.5499572753906, 20.0),
    ("19_result_other", Lang::Korean, "res_again", 352.8369445800781, 438.30767822265625, 255.48922729492188, 26.923095703125),
    ("20_result_nobody", Lang::Korean, "fall_line", 147.77908325195313, 329.69232177734375, 663.75146484375, 25.846160888671875),
    ("20_result_nobody", Lang::Korean, "next_line", 270.81414794921875, 357.69232177734375, 418.60418701171875, 23.076934814453125),
    ("20_result_nobody", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("20_result_nobody", Lang::Korean, "res_again", 352.8369445800781, 438.30767822265625, 255.48922729492188, 26.923095703125),
    ("21_result_none", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("21_result_none", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("21_result_none", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("21_result_none", Lang::Korean, "res_again", 352.8369445800781, 438.30767822265625, 255.48922729492188, 26.923095703125),
    ("22_result_0_other_rows", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("22_result_0_other_rows", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("22_result_0_other_rows", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("22_result_0_other_rows", Lang::Korean, "res_enter_name", 384.616943359375, 438.30767822265625, 188.69842529296875, 26.923095703125),
    ("23_keypad_empty", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("23_keypad_empty", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("23_keypad_empty", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("23_keypad_empty", Lang::Korean, "res_enter_name", 384.616943359375, 438.30767822265625, 188.69842529296875, 26.923095703125),
    ("24_keypad_refused_ok", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("24_keypad_refused_ok", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("24_keypad_refused_ok", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("24_keypad_refused_ok", Lang::Korean, "res_enter_name", 384.616943359375, 438.30767822265625, 188.69842529296875, 26.923095703125),
    ("25_keypad_8_letters_w", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("25_keypad_8_letters_w", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("25_keypad_8_letters_w", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("25_keypad_8_letters_w", Lang::Korean, "res_enter_name", 384.616943359375, 438.30767822265625, 188.69842529296875, 26.923095703125),
    ("26_result_with_name", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("26_result_with_name", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("26_result_with_name", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("26_result_with_name", Lang::Korean, "res_again", 352.8369445800781, 438.30767822265625, 255.48922729492188, 26.923095703125),
    ("28_result_1_other_row_rank_1", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("28_result_1_other_row_rank_1", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("28_result_1_other_row_rank_1", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("28_result_1_other_row_rank_1", Lang::Korean, "res_enter_name", 384.616943359375, 438.30767822265625, 188.69842529296875, 26.923095703125),
    ("29_result_3_other_rows_rank_1", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("29_result_3_other_rows_rank_1", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("29_result_3_other_rows_rank_1", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("29_result_3_other_rows_rank_1", Lang::Korean, "res_enter_name", 384.616943359375, 438.30767822265625, 188.69842529296875, 26.923095703125),
    ("30_result_3_other_rows_rank_4", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("30_result_3_other_rows_rank_4", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("30_result_3_other_rows_rank_4", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("30_result_3_other_rows_rank_4", Lang::Korean, "res_enter_name", 384.616943359375, 438.30767822265625, 188.69842529296875, 26.923095703125),
    ("32_games_result_first", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("32_games_result_first", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("32_games_result_first", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("32_games_result_first", Lang::Korean, "res_enter_name", 384.616943359375, 438.30767822265625, 188.69842529296875, 26.923095703125),
    ("33_games_result_with_name", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("33_games_result_with_name", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("33_games_result_with_name", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("33_games_result_with_name", Lang::Korean, "res_again", 352.8369445800781, 438.30767822265625, 255.48922729492188, 26.923095703125),
    ("35_games_result_3_other_rows_rank_4", Lang::Korean, "fall_line", 327.79107666015625, 329.69232177734375, 303.72735595703125, 23.076934814453125),
    ("35_games_result_3_other_rows_rank_4", Lang::Korean, "next_line", 338.878173828125, 357.69232177734375, 282.4761962890625, 25.84613037109375),
    ("35_games_result_3_other_rows_rank_4", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
    ("35_games_result_3_other_rows_rank_4", Lang::Korean, "res_enter_name", 384.616943359375, 438.30767822265625, 188.69842529296875, 26.923095703125),
    ("38_over_ring_moment", Lang::Korean, "fall_line", 147.77908325195313, 329.69232177734375, 663.75146484375, 25.846160888671875),
    ("38_over_ring_moment", Lang::Korean, "next_line", 270.81414794921875, 357.69232177734375, 418.60418701171875, 23.076934814453125),
    ("38_over_ring_moment", Lang::Korean, "res_counts", 340.4499816894531, 388.5, 278.9499816894531, 20.0),
];

/// G35 (i): a box of a line may be widened by this much on each side, for the smooth edges of
/// its letters (to whole pixels).
const G35_EDGE: f64 = 1.0;

/// G35 (i): the keys of the lines whose boxes count as they are drawn now.
const G35_NEW_KEYS: [&str; 5] = ["fall_line", "fall_rest", "next_line", "res_again", "res_enter_name"];

/// The old boxes of `G35_OLD_BOXES` of one picture in one language.
fn g35_old_boxes(stem: &str, lang: Lang) -> Vec<Area> {
    G35_OLD_BOXES.iter().filter(|r| r.0 == stem && r.1 == lang).map(|r| (r.3, r.4, r.5, r.6)).collect()
}

/// What the comparison of G35 (i) found in one picture: the pixels that differ in any channel,
/// those of them outside every box, the first of those with its red, green and blue before and
/// now, the largest difference of a channel among them, and how many of them lie in the box of a
/// word or number that the picture draws (the kind of (h)), with the names of those boxes.
#[derive(Debug, Default, PartialEq)]
struct G35Changes {
    changed: usize,
    outside: usize,
    first: Option<(usize, usize, [u8; 3], [u8; 3])>,
    most: u8,
    in_words: usize,
    words: Vec<String>,
}

/// G35 (i): `now` against `old` (rows from the top), each box widened by `G35_EDGE`. `words` are
/// the boxes of the words and numbers the picture draws, by name, as they are (not widened).
fn g35_changes(now: &[u8], old: &[u8], boxes: &[Area], words: &[(String, Area)]) -> Result<G35Changes, String> {
    full_size(&[("now", now), ("earlier", old)])?;
    let inside = |bs: &[Area], x: usize, y: usize| {
        bs.iter().any(|&b| {
            let (x0, y0, x1, y1) = pixels_of(b, G35_EDGE);
            x >= x0 && x < x1 && y >= y0 && y < y1
        })
    };
    let mut c = G35Changes::default();
    for (x, y) in differ_at(now, old) {
        c.changed += 1;
        if inside(boxes, x, y) {
            continue;
        }
        c.outside += 1;
        let i = (y * SCREEN_W as usize + x) * 4;
        let (before, after) = ([old[i], old[i + 1], old[i + 2]], [now[i], now[i + 1], now[i + 2]]);
        c.most = c.most.max((0..3).map(|k| before[k].abs_diff(after[k])).max().unwrap_or(0));
        let named: Vec<&String> = words
            .iter()
            .filter(|(_, b)| {
                let (x0, y0, x1, y1) = pixels_of(*b, 0.0);
                x >= x0 && x < x1 && y >= y0 && y < y1
            })
            .map(|(n, _)| n)
            .collect();
        if !named.is_empty() {
            c.in_words += 1;
        }
        for n in named {
            if !c.words.contains(n) {
                c.words.push(n.clone());
            }
        }
        c.first.get_or_insert((x, y, before, after));
    }
    Ok(c)
}

/// G38 check 6 (k): the values with which the code before G38 drew the things that G38 changes,
/// for their old places (G8 5.1 to 5.3, G9 section 5, G10a section 5, G34 2.4 and G37, as the
/// commit before G38 has them): the columns and the blocks at 0.15 px a tenth, a column 30 px
/// wide ending 10 px left of the block of its unit with its white edge of 2 px, its number 6 px
/// above it at 30 px for a unit that stands in a match and 18 px otherwise; a block 26 px wide,
/// its number 6 px above it with its pen 1 px right of its left edge (in a match at 30 px and at
/// most 37 px left of the right edge of the screen, else at 22 px) on a plate 3 px wider and 2 px
/// higher on each side; the plate of `will_fall` 40 px high, 6 px above the top of the column of
/// the unit in front at the front place, from the left edge of its block there, 6 px wider than
/// the letters on each side; `unit_down` at 22 px on the base line 28 px above the top of the
/// column, its pen by `g38_old_down_pen_x`.
const G38_OLD_SCALE: f64 = 0.15;
const G38_OLD_COLUMN_W: f64 = 30.0;
const G38_OLD_COLUMN_EDGE: f64 = 2.0;
const G38_OLD_HP: f64 = 18.0;
const G38_OLD_MATCH: f64 = 30.0;
const G38_OLD_DAMAGE: f64 = 22.0;
const G38_OLD_BLOCK_W: f64 = 26.0;
const G38_OLD_DAMAGE_ROOM: f64 = 37.0;
const G38_OLD_FALL_H: f64 = 40.0;
const G38_OLD_FALL_ABOVE: f64 = 6.0;
const G38_OLD_FALL_SIDE: f64 = 6.0;
const G38_OLD_DOWN: f64 = 22.0;
const G38_OLD_DOWN_MARGIN: f64 = 6.0;

/// G38 check 6 (k): `now` (rows from the top, of the screen) against the earlier picture `old` as
/// read from its file. The comparison of G35 (`g35_changes`: both pictures of the full size of
/// the screen in bytes, every pixel compared in every channel), after the width and the height
/// of `old` as read were found to be those of the screen, 960 x 540: the number of bytes alone
/// would let a picture of 540 x 960 pass.
fn g38_changes(now: &[u8], old: &Image, boxes: &[Area], words: &[(String, Area)]) -> Result<G35Changes, String> {
    if (f64::from(old.width), f64::from(old.height)) != (SCREEN_W, SCREEN_H) {
        return Err(format!("the earlier picture is {} x {}, not {SCREEN_W} x {SCREEN_H}", old.width, old.height));
    }
    g35_changes(now, &old.bytes, boxes, words)
}

/// G38 check 6 (k): of the pixels that differ outside every place (each widened by `G35_EDGE`),
/// those that lie in the box of a word or number of `words` and differ by at most 1 level of 255
/// in every channel: what letters moved on their sheet give. Counted for the report only; the
/// comparison counts them as outside like every other.
fn g38_one_level(now: &[u8], old: &[u8], boxes: &[Area], words: &[(String, Area)]) -> usize {
    let inside = |b: Area, pad: f64, x: usize, y: usize| {
        let (x0, y0, x1, y1) = pixels_of(b, pad);
        x >= x0 && x < x1 && y >= y0 && y < y1
    };
    differ_at(now, old)
        .into_iter()
        .filter(|&(x, y)| {
            let i = (y * SCREEN_W as usize + x) * 4;
            !boxes.iter().any(|&b| inside(b, G35_EDGE, x, y)) && words.iter().any(|(_, b)| inside(*b, 0.0, x, y)) && (0..4).all(|k| now[i + k].abs_diff(old[i + k]) <= 1)
        })
        .count()
}

/// G38 check 6 (k): the glyph sheets that measure the old numbers: the digits at the steps that
/// 18, 22 and 30 px are drawn from, as the plan before G38 made them (the plan of the game no
/// longer holds the first two).
fn g38_old_letters() -> glyph_sheet::Layout {
    let mut steps: Vec<u16> = [G38_OLD_HP, G38_OLD_DAMAGE, G38_OLD_MATCH].iter().map(|&s| frontline_swap::board::step_for(s)).collect();
    steps.sort_unstable();
    steps.dedup();
    let plan: Vec<(u16, Vec<char>)> = steps.into_iter().map(|s| (s, "0123456789".chars().collect())).collect();
    glyph_sheet::build(frontline_swap::board::FONT_BYTES, &plan).unwrap_or_else(|e| panic!("the sheets of the old numbers: {e}")).layout
}

/// G38 check 6 (k): the old column of a unit (x, y, w, h), without its edge.
fn g38_old_column(m: &frontline_swap::Match, places: frontline_swap::control::Places, unit: Unit) -> Area {
    use frontline_swap::board::{block_size, down_size, GROUND_Y};
    let (w, _) = if m.stands(unit) { block_size(unit) } else { down_size(unit) };
    let full = f64::from(unit.full_hp()) * G38_OLD_SCALE;
    (places.x(unit) - w / 2.0 - 10.0 - G38_OLD_COLUMN_W, GROUND_Y - full, G38_OLD_COLUMN_W, full)
}

/// G38 check 6 (k): the old words of `unit_down` of a unit with `secs` seconds left, their pen at
/// `x`.
fn g38_old_down_words(w: &Words, unit: Unit, secs: u32, x: f64) -> Label {
    let top = frontline_swap::board::GROUND_Y - f64::from(unit.full_hp()) * G38_OLD_SCALE;
    Label::left("unit_down", w.text("unit_down", &[("secs", Value::Whole(i64::from(secs)))]), G38_OLD_DOWN, x, top - 28.0, frontline_swap::board::RED)
}

/// G38 check 6 (k): the old pen x of `unit_down` (G34 2.4): for BIG the unit's x less half the
/// width of its block lying down and 26 px; for SMALL on the side of its column away from that of
/// BIG, at least 6 px from it where there is room, reckoned with the widest words of all the
/// seconds a fall can show.
fn g38_old_down_pen_x(m: &frontline_swap::Match, places: frontline_swap::control::Places, layout: &glyph_sheet::Layout, w: &Words, unit: Unit) -> f64 {
    let g10a = places.x(unit) - frontline_swap::board::down_size(unit).0 / 2.0 - 26.0;
    if unit == Unit::Big {
        return g10a;
    }
    let widest = (1..=frontline_swap::DOWN_STEPS.div_ceil(60)).filter_map(|secs| g38_old_down_words(w, unit, secs, g10a).glyph_box(layout)).max_by(|a, b| a.2.total_cmp(&b.2));
    let Some((gx, _, gw, _)) = widest else {
        return g10a;
    };
    let (s, b) = (g38_old_column(m, places, Unit::Small), g38_old_column(m, places, Unit::Big));
    let (s0, s1, b0, b1) = (s.0, s.0 + s.2, b.0, b.0 + b.2);
    let left = if b0 <= s0 { gx.max(b1 + G38_OLD_DOWN_MARGIN.min(s1 - b1)) } else { (s1 - (gx - s0)).min(b0 - G38_OLD_DOWN_MARGIN.min(b0 - s0)) - gw };
    g10a + (left - gx)
}

/// G38 check 6 (k): the places of the things that G38 changes in the pictures of a scene, as the
/// code before G38 drew them (old: the columns with their edges and numbers, the blocks of the
/// hits with their numbers on their plates, `will_fall` and `unit_down`, from the values above)
/// and as they are drawn now (new: the bars, the tags, `will_fall` with its point and
/// `unit_down`, from the pictures of the scene), each by its name. A screen with the result
/// layer draws none of them, before G38 or after it (G22 2.2, G34 2.2): it gives no place, so
/// all its pixels must stay the same. Everything else that a scene draws stays as it was and
/// gives no place either. An error names a thing whose place cannot be measured or that lacks a
/// letter.
fn g38_boxes(s: &Scene, layout: &glyph_sheet::Layout, old_letters: &glyph_sheet::Layout, words: &Words) -> Result<(Vec<(String, Area)>, Vec<(String, Area)>), String> {
    use frontline_swap::board::{block_size, bounds, hit_left, hp_text, mark_kind, text_quads, MarkKind, GROUND_Y, LIGHT_GREY, WHITE};
    let p = &s.pictures;
    let (mut old, mut new) = (Vec::new(), Vec::new());
    if p.items.iter().any(|i| matches!(i.what, What::WordBox("result_layer" | "name_layer"))) {
        return Ok((old, new));
    }
    let text_box = |l: &glyph_sheet::Layout, shape: &Shape, what: &str| -> Result<Area, String> {
        let (_, _, missing) = text_quads(l, shape).ok_or(format!("{what}: not a text"))?;
        if !missing.is_empty() {
            return Err(format!("{what}: the letters {missing:?} are not on the sheets"));
        }
        bounds(l, shape).ok_or(format!("{what}: no box"))
    };
    let label_box = |l: &Label, what: &str| -> Result<Area, String> {
        let (_, missing) = l.quads(layout);
        if !missing.is_empty() {
            return Err(format!("{what}: the letters {missing:?} are not on the sheets"));
        }
        l.glyph_box(layout).ok_or(format!("{what}: no box"))
    };
    let v = View::of(&s.control);
    let m = v.m;
    let in_match = v.preview_steps.is_none() && m.phase() == Phase::Walking;
    // Old: the columns, with their edges, and their numbers.
    for unit in [Unit::Big, Unit::Small] {
        let (cx, cy, cw, ch) = g38_old_column(m, v.places, unit);
        let edge = Shape::Edge { x: cx, y: cy, w: cw, h: ch, thickness: G38_OLD_COLUMN_EDGE, colour: WHITE };
        let column = bounds(layout, &edge).map_or((cx, cy, cw, ch), |e| union((cx, cy, cw, ch), e));
        old.push((format!("old column {}", unit.name()), column));
        let size = if in_match && m.stands(unit) { G38_OLD_MATCH } else { G38_OLD_HP };
        let number = Shape::Text { text: hp_text(m.hp(unit)), size, x: cx + cw / 2.0, baseline: cy - 6.0, centred: true, colour: LIGHT_GREY };
        old.push((format!("old number of the column {}", unit.name()), text_box(old_letters, &number, "old number of a column")?));
    }
    // Old: the blocks of the hits in view and their numbers on their plates.
    for (i, hit) in m.hits_in_view().iter().enumerate() {
        let left = hit_left(m.front(), hit.clock - m.clock());
        let h = f64::from(hit.size.damage()) * G38_OLD_SCALE;
        old.push((format!("old block of hit {i}"), (left, GROUND_Y - h, G38_OLD_BLOCK_W, h)));
        let (size, x) = if in_match { (G38_OLD_MATCH, (left + 1.0).min(SCREEN_W - G38_OLD_DAMAGE_ROOM)) } else { (G38_OLD_DAMAGE, left + 1.0) };
        let number = Shape::Text { text: (hit.size.damage() / 10).to_string(), size, x, baseline: GROUND_Y - h - 6.0, centred: false, colour: WHITE };
        let b = text_box(old_letters, &number, "old number of a hit")?;
        old.push((format!("old number of hit {i} with its plate"), (b.0 - 3.0, b.1 - 2.0, b.2 + 6.0, b.3 + 4.0)));
    }
    // Old: `will_fall`, at the same steps as now (G38 F3 keeps them).
    let front = m.front();
    let falls = in_match && m.stands(front) && m.hits_in_view().first().is_some_and(|h| mark_kind(m.hp(front), h.size.damage()) == MarkKind::Falls);
    if falls {
        let size = if words.lang == Lang::Korean { 40.0 } else { 38.0 };
        let letters = label_box(&Label::left("will_fall", words.text("will_fall", &[]), size, 0.0, 0.0, WHITE), "old will_fall")?;
        let x = frontline_swap::control::FRONT_X - block_size(front).0 / 2.0;
        let y = GROUND_Y - f64::from(front.full_hp()) * G38_OLD_SCALE - G38_OLD_FALL_ABOVE - G38_OLD_FALL_H;
        old.push(("old plate of will_fall".to_string(), (x, y, letters.2 + 2.0 * G38_OLD_FALL_SIDE, G38_OLD_FALL_H)));
    }
    // Old: `unit_down` of each unit that is down.
    for unit in [Unit::Big, Unit::Small] {
        let left = m.down_time(unit);
        if left > 0 {
            let l = g38_old_down_words(words, unit, left.div_ceil(60), g38_old_down_pen_x(m, v.places, layout, words, unit));
            old.push((format!("old unit_down {}", unit.name()), label_box(&l, "old unit_down")?));
        }
    }
    // New: as the pictures draw them.
    for (u, b) in frontline_swap::board::screen::bar_boxes(p, layout) {
        new.push((format!("bar {}", u.name()), b));
    }
    for i in 0..m.hits_in_view().len() {
        let parts: Vec<Area> = p.items.iter().filter(|it| matches!(it.what, What::G8(BoardPart::Hit(k) | BoardPart::Damage(k)) if k == i)).filter_map(|it| picture_bounds(layout, &it.draw)).collect();
        let tag = parts.into_iter().reduce(union).ok_or(format!("tag of hit {i}: not drawn"))?;
        new.push((format!("tag of hit {i}"), tag));
    }
    for item in &p.items {
        let name = match item.what {
            What::Word("will_fall") => "will_fall",
            What::WordBox("will_fall") => "plate of will_fall",
            What::WordBox("will_fall_point") => "point of will_fall",
            What::Word("unit_down") => "unit_down",
            _ => continue,
        };
        new.push((name.to_string(), picture_bounds(layout, &item.draw).ok_or(format!("{name}: no box"))?));
    }
    if falls != p.find(What::WordBox("will_fall")).is_some() {
        return Err(format!("will_fall: drawn {}, at the steps of G8 {falls}", p.find(What::WordBox("will_fall")).is_some()));
    }
    Ok((old, new))
}

/// The smallest box that holds both.
fn union(a: Area, b: Area) -> Area {
    frontline_swap::board::screen::union(a, b)
}

/// G38 check 7: the new pictures that no earlier scene shows, after every earlier scene and not
/// compared with earlier ones: the default match played by Planner 1, 2 and 3 steps after its
/// first swap that puts SMALL in front and after its first swap that puts BIG in front (a swap:
/// the unit in front changes while both stand); and each unit down, set up by hand at match clock
/// 600 (that unit in front with 1 tenth, a big hit at once, played frame by frame with nobody
/// pressing until it has been down for 30 frames, so that it lies on the ground). The other
/// moments of the check are shown by earlier pictures (`g37_scenes`, the preview at 35, 71 and
/// 100, the start bands).
fn g38_scenes() -> Vec<ViewScene> {
    use frontline_swap::{Autoplayer, HandSetUp, Hit, Match};
    let mut out = Vec::new();
    let mut c = Control::new(DEFAULT_SEED);
    let (mut look, mut talk) = (Look::new(), Talk::new());
    // For SMALL and for BIG in front: the clock of the first swap that puts it there.
    let mut swapped: [Option<u32>; 2] = [None, None];
    let mut was: Option<(u32, Unit, bool)> = None;
    while out.len() < 6 && c.real().phase() != Phase::Over {
        frontline_swap::board::autoplay_frame(&mut c, Autoplayer::Planner);
        look.frame(1.0 / 60.0, &c);
        talk.frame(&look, &c);
        let m = c.real();
        if c.preview().is_some() || m.phase() != Phase::Walking {
            continue;
        }
        let (clock, front, both) = (m.clock(), m.front(), m.both_stand());
        if let Some((_, before, stood)) = was {
            let k = usize::from(front == Unit::Big);
            if before != front && stood && both && swapped[k].is_none() {
                swapped[k] = Some(clock);
            }
        }
        was = Some((clock, front, both));
        for (k, side) in [(0, "small"), (1, "big")] {
            if let Some(at) = swapped[k] {
                let after = clock - at;
                if (1..=3).contains(&after) && !out.iter().any(|s: &ViewScene| s.name == format!("g38_planner_swap_to_{side}_step_{after}")) {
                    out.push(ViewScene { name: format!("g38_planner_swap_to_{side}_step_{after}"), control: c.clone(), look: look.clone(), talk: talk.clone() });
                }
            }
        }
    }
    assert_eq!(out.len(), 6, "the default match with Planner swaps to each side: {:?}", out.iter().map(|s| &s.name).collect::<Vec<_>>());
    out.sort_by_key(|s| (s.name.contains("_big_"), s.name.clone()));
    for unit in [Unit::Big, Unit::Small] {
        let mut hp = [Unit::Big.full_hp(), Unit::Small.full_hp()];
        hp[usize::from(unit == Unit::Small)] = 1;
        let m = Match::by_hand(HandSetUp { seed: DEFAULT_SEED, clock: 600, front: unit, hp, hits: vec![Hit { clock: 600, size: HitSize::Big }] });
        // Played frame by frame, nobody pressing, so that the look follows the fall: half a
        // second after the step the unit went down, it lies on the ground.
        let mut c = Control::with_match(m, false);
        let (mut look, mut talk) = (Look::new(), Talk::new());
        let mut down_frames = 0;
        while down_frames < 30 && c.real().phase() == Phase::Walking {
            frontline_swap::board::autoplay_frame(&mut c, Autoplayer::Idle);
            look.frame(1.0 / 60.0, &c);
            talk.frame(&look, &c);
            if !c.real().stands(unit) {
                down_frames += 1;
            }
        }
        assert_eq!(down_frames, 30, "{unit:?} is down for 30 frames");
        out.push(ViewScene { name: format!("g38_{}_down", unit.name().to_lowercase()), control: c, look, talk });
    }
    out
}

/// G37 check 7: the new pictures, after every earlier scene and not compared with earlier ones:
/// the default match played by Planner at match clock 505 and 1432; the default match in which
/// nobody presses after the start (Idle) at 880 and 899; the match of seed 2 with Idle at 885;
/// and the hardest case of check 2 with the sign and `will_fall` (BIG in front with 38 and SMALL
/// behind at full health at match clock 600, a big hit 30 steps away, the sign 12 ticks after a
/// big hit that BIG blocked).
fn g37_scenes() -> Vec<ViewScene> {
    use frontline_swap::{Autoplayer, HandSetUp, Hit, Match};
    let mut out = Vec::new();
    let plays: [(u64, Autoplayer, &[u32]); 3] = [(DEFAULT_SEED, Autoplayer::Planner, &[505, 1432]), (DEFAULT_SEED, Autoplayer::Idle, &[880, 899]), (2, Autoplayer::Idle, &[885])];
    for (seed, player, clocks) in plays {
        let mut c = Control::new(seed);
        let (mut look, mut talk) = (Look::new(), Talk::new());
        let mut left = clocks.to_vec();
        while !left.is_empty() && c.real().phase() != Phase::Over {
            frontline_swap::board::autoplay_frame(&mut c, player);
            look.frame(1.0 / 60.0, &c);
            talk.frame(&look, &c);
            let clock = c.real().clock();
            if c.preview().is_none() && c.real().phase() == Phase::Walking && left.first() == Some(&clock) {
                left.remove(0);
                let seed_part = if seed == DEFAULT_SEED { String::new() } else { format!("seed_{seed}_") };
                out.push(ViewScene { name: format!("g37_{seed_part}{}_clock_{clock}", player.name().to_lowercase()), control: c.clone(), look: look.clone(), talk: talk.clone() });
            }
        }
        assert!(left.is_empty(), "seed {seed} {}: the match reaches clocks {left:?} in Walking", player.name());
    }
    let m = Match::by_hand(HandSetUp { seed: DEFAULT_SEED, clock: 600, front: Unit::Big, hp: [380, Unit::Small.full_hp()], hits: vec![Hit { clock: 630, size: HitSize::Big }] });
    out.push(ViewScene {
        name: "g37_sign_and_will_fall_at_38".to_string(),
        control: Control::with_match(m, false),
        look: Look::given(1000, [Some(988), None], [Some(988), None]),
        talk: Talk::given(1000, &[], false),
    });
    out
}

/// The options of the program after the output folder: `--before <folder>` (G26 check 3),
/// `--earlier <folder>` (G34 check 2), `--g35-before <folder>` (G35 check 6), `--g38-before
/// <folder>` (G38 check 6), `--rings` and `--loop` (G34 2.1). What is left are the two numbers of
/// the window place.
struct Options {
    before: Option<PathBuf>,
    earlier: Option<PathBuf>,
    g35_before: Option<PathBuf>,
    g38_before: Option<PathBuf>,
    rings: bool,
    loop_pngs: bool,
    place_args: Vec<String>,
}

fn options(args: &[String]) -> Options {
    let mut o = Options { before: None, earlier: None, g35_before: None, g38_before: None, rings: false, loop_pngs: false, place_args: Vec::new() };
    let mut k = 0;
    while k < args.len() {
        match args[k].as_str() {
            name @ ("--before" | "--earlier" | "--g35-before" | "--g38-before") => {
                let folder = PathBuf::from(args.get(k + 1).filter(|d| !d.is_empty()).unwrap_or_else(|| panic!("give the folder after {name}")));
                match name {
                    "--before" => o.before = Some(folder),
                    "--earlier" => o.earlier = Some(folder),
                    "--g38-before" => o.g38_before = Some(folder),
                    _ => o.g35_before = Some(folder),
                }
                k += 2;
                continue;
            }
            "--rings" => o.rings = true,
            "--loop" => o.loop_pngs = true,
            _ => o.place_args.push(args[k].clone()),
        }
        k += 1;
    }
    o
}

/// G34 2.1: a pixel whose colour differs by this much or more in one channel from the picture
/// with the rings left out counts as a pixel of a ring that can be seen.
const SEEN_DIFF: u8 = 40;

/// G34 2.1: the lowest count of such pixels outside the button's box over one loop at the
/// commit before G34, f7966f3, measured by `--rings` with the earlier rings (radius 70 to 90):
/// English, Korean. Both at `preview_step_021`.
const RINGS_LOWEST_BEFORE: Option<[usize; 2]> = Some([835, 835]);

/// G34 2.1, the rings of the preview in the picture program: every step of one loop
/// (`preview_loop`) as the game draws it, and once more with the two rings left out. Inside the
/// boxes of `btn_swap`, `btn_hint` and the two arrows, each grown by `RING_BOX_GROW` px, no pixel
/// may differ; outside the box of the button, the pixels that differ by `SEEN_DIFF` or more in
/// one channel are counted, and the lowest count over the loop may not be lower than at the
/// commit before G34. With `loop_pngs` (G34 (k)) each step is also written as
/// `loop_<step>.png`. Returns the failures.
async fn rings_run(dir: &Path, loop_pngs: bool, art: &ArtTextures, digits: &mut Digits, layout: &glyph_sheet::Layout, words: &Words, summary: &mut String) -> Vec<String> {
    let steps = preview_loop();
    let mut failed = Vec::new();
    let w = SCREEN_W as usize;
    let shown = |s: &ViewScene| screen(&s.control, &s.look, &s.talk, &art.art, layout, words);
    // A few frames first, so the window is on screen before the first capture.
    let first = shown(&steps[0]);
    for _ in 0..20 {
        draw_pictures(&first, art, digits);
        next_frame().await;
    }
    let boxes = button_word_boxes(&first, layout);
    let button = button_box(&first).expect("the preview draws the button");
    for (name, b) in &boxes {
        let g = grown(*b, RING_BOX_GROW);
        writeln!(summary, "G34 2.1 box of {name}: x {:.1}, y {:.1}, {:.1} x {:.1}; grown by {RING_BOX_GROW}: x {:.1}..{:.1}, y {:.1}..{:.1}", b.0, b.1, b.2, b.3, g.0, g.0 + g.2, g.1, g.1 + g.3).unwrap();
    }
    writeln!(summary, "G34 2.1 box of the button: x {}..{}, y {}..{}", button.0, button.0 + button.2, button.1, button.1 + button.3).unwrap();
    let start = get_time();
    let (mut lowest, mut most_inside, mut empty, mut written): (Option<(usize, String)>, (usize, String), usize, usize) = (None, (0, String::new()), 0, 0);
    for (k, s) in steps.iter().enumerate() {
        let with = shown(s);
        let mut without = with.clone();
        without.items.retain(|i| i.what != What::G8(BoardPart::Ring));
        draw_pictures(&with, art, digits);
        let mut img = get_screen_data();
        check_capture_size(&img, &s.name);
        for px in img.bytes.chunks_exact_mut(4) {
            px[3] = 255;
        }
        if distinct_colours(&img.bytes, 100_000) <= 1 {
            empty += 1;
        }
        let a = top_down(&img.bytes);
        draw_pictures(&without, art, digits);
        let b = top_down(&get_screen_data().bytes);
        let grown_px: Vec<(usize, usize, usize, usize)> = button_word_boxes(&with, layout).iter().map(|(_, b)| pixels_of(*b, RING_BOX_GROW)).collect();
        let (bx0, by0, bx1, by1) = pixels_of(button_box(&with).expect("the preview draws the button"), 0.0);
        let (mut inside, mut first_inside, mut seen) = (0usize, None, 0usize);
        for y in 0..SCREEN_H as usize {
            for x in 0..w {
                let i = (y * w + x) * 4;
                if a[i..i + 3] == b[i..i + 3] {
                    continue;
                }
                if grown_px.iter().any(|&(x0, y0, x1, y1)| x >= x0 && x < x1 && y >= y0 && y < y1) {
                    inside += 1;
                    first_inside.get_or_insert((x, y));
                }
                let in_button = x >= bx0 && x < bx1 && y >= by0 && y < by1;
                if !in_button && (0..3).any(|c| a[i + c].abs_diff(b[i + c]) >= SEEN_DIFF) {
                    seen += 1;
                }
            }
        }
        let rings: Vec<String> = with
            .items
            .iter()
            .filter_map(|i| match (&i.what, &i.draw) {
                (What::G8(BoardPart::Ring), Draw::Shape(Shape::Ring { r, thickness, colour, .. })) => Some(format!("r {r:.2} thickness {thickness} opacity {}", colour[3])),
                _ => None,
            })
            .collect();
        writeln!(
            summary,
            "G34 2.1 {}: rings {}; pixels that differ inside the grown boxes {inside}{}; outside the button's box, pixels that differ by {SEEN_DIFF} or more {seen}",
            s.name,
            rings.join(", "),
            first_inside.map_or(String::new(), |(x, y)| format!(" (the first at x {x}, y {y})"))
        )
        .unwrap();
        if inside > most_inside.0 || most_inside.1.is_empty() {
            most_inside = (inside, s.name.clone());
        }
        if lowest.as_ref().is_none_or(|(l, _)| seen < *l) {
            lowest = Some((seen, s.name.clone()));
        }
        if inside > 0 {
            failed.push(format!("2.1 {}: {inside} pixels differ inside the grown boxes", s.name));
        }
        if loop_pngs {
            img.export_png(dir.join(format!("loop_{k:03}.png")).to_str().expect("path"));
            written += 1;
        }
        next_frame().await;
    }
    let (low, low_step) = lowest.expect("the loop has steps");
    writeln!(
        summary,
        "G34 2.1 rings, {:?}: {} steps of one loop in {:.1} s; empty pictures {empty}; the most pixels that differ inside the grown boxes {} ({}); the lowest count outside the button's box {low} at {low_step}",
        words.lang,
        steps.len(),
        get_time() - start,
        most_inside.0,
        most_inside.1
    )
    .unwrap();
    let k = if words.lang == Lang::Korean { 1 } else { 0 };
    match RINGS_LOWEST_BEFORE {
        Some(before) => {
            writeln!(summary, "G34 2.1 rings, {:?}: the lowest count at f7966f3 {}; now {low} ({})", words.lang, before[k], if low >= before[k] { "not lower" } else { "LOWER" }).unwrap();
            if low < before[k] {
                failed.push(format!("2.1 the lowest count {low} at {low_step} is below {} of f7966f3", before[k]));
            }
        }
        None => writeln!(summary, "G34 2.1 rings: no count of the commit before G34 in the program yet").unwrap(),
    }
    if loop_pngs {
        writeln!(summary, "G34 (k): {written} pictures loop_000.png to loop_{:03}.png of one loop of the preview", written.saturating_sub(1)).unwrap();
    }
    if empty > 0 || written != if loop_pngs { steps.len() } else { 0 } || digits.misses() > 0 {
        failed.push(format!("2.1 empty pictures {empty}, written {written}, glyphs not baked {}", digits.misses()));
    }
    failed
}

#[macroquad::main(conf)]
async fn main() {
    // The window place comes first; the options of `Options` are not part of it.
    let args: Vec<String> = std::env::args().collect();
    let opts = options(&args);
    let place_args = opts.place_args.clone();
    let asked = place::asked_place(&place_args, 2);
    let moved = asked.is_some_and(|(left, top)| place::move_to(left, top));
    let frame_after_move = place::frame_line("after the move", asked);
    let dir = PathBuf::from(std::env::args().nth(1).filter(|d| !d.is_empty()).expect("give the output folder"));
    std::fs::create_dir_all(&dir).expect("output folder");
    // G26 check 3: the folder of the pictures of the commit before G26, if given.
    let before: Option<PathBuf> = opts.before.clone();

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
            "G19 2.8 height with G38 F1: {} at s_u {UNIT_SCALE}: lowest non-transparent height of its walk and stand frames {:.1} px ({:?} frame {}), at least {} px",
            s.unit.name(),
            s.lowest,
            s.clip,
            s.frame,
            s.least
        )
        .unwrap();
        if s.lowest < s.least {
            g19_failed.push(format!("2.8 height of {} {:.1} px", s.unit.name(), s.lowest));
        }
    }
    let big_cell = art.art.clip(frontline_swap::board::view::Clip::BigStand).map_or(0.0, |d| d.cell.1);
    writeln!(summary, "G19 2.8: the big hunter {} px, the BIG cell height x s_u {:.1} px", hunter_height(HitSize::Big), big_cell * UNIT_SCALE).unwrap();
    if hunter_height(HitSize::Big) <= big_cell * UNIT_SCALE {
        g19_failed.push("2.8 the big hunter is not taller than BIG as drawn".to_string());
    }
    art_texture_lines(&art, "after loading", &mut summary);

    // The scenes of G10a and of G10b (the keypad, the name line and the BEST 3 box, from pages
    // whose scores are kept in memory), and the checks that every panel, bar, number, name
    // tag and text lies inside, that no two lines of a result screen touch and that no two
    // parts of the keypad, the name line or the BEST 3 box overlap.
    let layout = digits.sheets().layout().clone();
    // G34 2.1: with `--rings`, only the rings of the preview over one loop (with `--loop` also
    // its pictures); the other scenes and checks belong to a run without it. The summary is
    // written also when a limit fails, then the exit code is 1.
    if opts.rings {
        let failed = rings_run(&dir, opts.loop_pngs, &art, &mut digits, &layout, &words, &mut summary).await;
        writeln!(summary, "{}", place::frame_line("at the end", asked)).unwrap();
        writeln!(summary, "G34 2.1 checks of the picture program: {}", if failed.is_empty() { "all pass".to_string() } else { format!("FAILED: {failed:?}") }).unwrap();
        std::fs::write(dir.join("summary.txt"), &summary).expect("summary");
        print!("{summary}");
        if !failed.is_empty() {
            std::process::exit(1);
        }
        return;
    }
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
    // G34 2.4: the new pictures of the words over SMALL while it is down, after every earlier
    // scene, so the names of the earlier pictures stay; they are not compared with earlier ones.
    let first_new = scenes.len();
    for s in down_scenes(DEFAULT_SEED) {
        let pictures = screen(&s.control, &s.look, &s.talk, &art.art, &layout, &words);
        scenes.push(Scene { name: s.name, control: s.control, look: s.look, talk: s.talk, pictures, parts: Vec::new(), page: String::new() });
    }
    writeln!(summary, "G34 2.4 new pictures: {} scenes from number {}: {}", scenes.len() - first_new, first_new + 1, scenes[first_new..].iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(" ")).unwrap();
    // G35 (j): the new pictures of check 7, after every earlier scene, so the names of the
    // earlier pictures stay; not compared with earlier ones. The result screen of a match in rank
    // 12 under the name of eight W (so with board_mine and res_again), drawn as the game draws it,
    // with the lines of each of the four cases at their longest in place of its own.
    let first_g35 = scenes.len();
    let rank_12 = g35_scenes(DEFAULT_SEED).into_iter().find(|s| s.name == "g35_rank_12_after_ok_90").expect("the scene of rank 12");
    let (base, base_parts) = page_screen(&rank_12.page, &rank_12.look, &rank_12.talk, &art.art, &layout, &words);
    for (case, fix) in longest_cases(&words, &layout) {
        let pictures = with_fix_lines(&base, &fix, &words, &layout);
        // The parts of the overlap check with the lines of this case.
        let mut parts: Vec<Part> = base_parts.iter().filter(|p| !G35_NEW_KEYS[..3].contains(&p.name.as_str())).cloned().collect();
        for item in &pictures.items {
            if let (What::Word(k), Draw::Label(l)) = (item.what, &item.draw) {
                if G35_NEW_KEYS[..3].contains(&k) {
                    parts.extend(l.glyph_box(&layout).map(|area| Part { name: k.to_string(), area, inner: Vec::new() }));
                }
            }
        }
        let page = format!(" G35 (j): the case {case} at its longest; this match in rank 12 as WWWWWWWW");
        scenes.push(Scene { name: format!("result_longest_{case}"), control: rank_12.page.control().clone(), look: rank_12.look.clone(), talk: rank_12.talk.clone(), pictures, parts, page });
    }
    writeln!(summary, "G35 (j) new pictures: {} scenes from number {}: {}", scenes.len() - first_g35, first_g35 + 1, scenes[first_g35..].iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(" ")).unwrap();
    // G37 check 7: the new pictures, after every earlier scene, so the names of the earlier
    // pictures stay; not compared with earlier ones.
    let first_g37 = scenes.len();
    for s in g37_scenes() {
        let pictures = screen(&s.control, &s.look, &s.talk, &art.art, &layout, &words);
        scenes.push(Scene { name: s.name, control: s.control, look: s.look, talk: s.talk, pictures, parts: Vec::new(), page: String::new() });
    }
    writeln!(summary, "G37 check 7 new pictures: {} scenes from number {}: {}", scenes.len() - first_g37, first_g37 + 1, scenes[first_g37..].iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(" ")).unwrap();
    for s in &scenes[first_g37..] {
        let m = s.control.real();
        let shows = |key: &str| labels(&s.pictures).iter().any(|l| l.key == key);
        writeln!(
            summary,
            "G37 check 7 {}: clock {}, {} in front, hp {}:{}, hits in view {}, will_fall {}, sign {}, unit_down {}",
            s.name,
            m.clock(),
            m.front().name(),
            m.hp(Unit::Big),
            m.hp(Unit::Small),
            m.hits_in_view().iter().map(|h| format!("{:?} in {} steps", h.size, h.clock - m.clock())).collect::<Vec<_>>().join(", "),
            if shows("will_fall") { "shows" } else { "does not show" },
            if shows("sign_took") { "shows" } else { "does not show" },
            if shows("unit_down") { "shows" } else { "does not show" }
        )
        .unwrap();
    }
    // G38 check 7: the new pictures, after every earlier scene (the G37 ones included), so the
    // names of the earlier pictures stay; not compared with earlier ones.
    let first_g38 = scenes.len();
    for s in g38_scenes() {
        let pictures = screen(&s.control, &s.look, &s.talk, &art.art, &layout, &words);
        scenes.push(Scene { name: s.name, control: s.control, look: s.look, talk: s.talk, pictures, parts: Vec::new(), page: String::new() });
    }
    writeln!(summary, "G38 check 7 new pictures: {} scenes from number {}: {}", scenes.len() - first_g38, first_g38 + 1, scenes[first_g38..].iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(" ")).unwrap();
    for s in &scenes[first_g38..] {
        let m = s.control.real();
        let v = View::of(&s.control);
        let shows = |key: &str| labels(&s.pictures).iter().any(|l| l.key == key);
        writeln!(
            summary,
            "G38 check 7 {}: clock {}, {} in front, places BIG {:.2} SMALL {:.2}, hp {}:{}, hits in view {}, will_fall {}, sign {}, unit_down {}",
            s.name,
            m.clock(),
            m.front().name(),
            v.places.x(Unit::Big),
            v.places.x(Unit::Small),
            m.hp(Unit::Big),
            m.hp(Unit::Small),
            m.hits_in_view().iter().map(|h| format!("{:?} in {} steps", h.size, h.clock - m.clock())).collect::<Vec<_>>().join(", "),
            if shows("will_fall") { "shows" } else { "does not show" },
            if shows("sign_took") { "shows" } else { "does not show" },
            if shows("unit_down") { "shows" } else { "does not show" }
        )
        .unwrap();
    }
    // G38 check 6 (k): the sheets that measure the old numbers.
    let g38_old = g38_old_letters();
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
    // the box keeps 6 px from every bar (G38 F4, in place of every column and number; both in
    // the G19 2.2 gaps), and the words lie inside the 1 px edge without touching it; below a
    // limit the program ends with a failure.
    let mut g24_failed: Vec<String> = Vec::new();
    let mut name_scenes = Vec::new();
    for s in &scenes {
        let Some(space) = name_line_space(&s.pictures, &layout) else { continue };
        let gaps = start_band_gaps(&s.pictures, &layout);
        let band: Vec<&Gap> = gaps.iter().filter(|g| g.b == "name line box").collect();
        let bars: Vec<&Gap> = gaps.iter().filter(|g| g.a == "name line box").collect();
        let least = |v: &[&Gap]| v.iter().map(|g| g.gap).fold(f64::INFINITY, f64::min);
        writeln!(
            summary,
            "G24 2.1 name line: {}: band line to box at least {:.1} px (at least 4, {} lines); box to a bar at least {:.1} px (at least 6, {} bars); space between the words and the inner side of the edge: left {:.1}, top {:.1}, right {:.1}, bottom {:.1} (above 0)",
            s.name,
            least(&band),
            band.len(),
            least(&bars),
            bars.len(),
            space[0],
            space[1],
            space[2],
            space[3]
        )
        .unwrap();
        if band.len() != 3 || bars.len() != 2 {
            g24_failed.push(format!("2.1 {}: {} band lines and {} bars measured", s.name, band.len(), bars.len()));
        }
        for g in band.iter().chain(bars.iter()) {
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
    // G35 2.2: the gaps of every scene of the result screen (`result_gaps`), with the smallest
    // between two lines, the least space under `board_mine` and the least spaces over and under
    // the last line. The gaps with a limit of their own are told apart by their names
    // (`MINE_LINE_BELOW` and `LAST_LINE_BELOW` are both 16 px).
    let mut g35_failed: Vec<String> = Vec::new();
    let mut g35_least: Option<(String, Gap)> = None;
    let (mut g35_gaps, mut g35_result_scenes, mut g35_above, mut g35_below) = (0, 0, f64::MAX, f64::MAX);
    let mut g35_mine: Option<(String, f64)> = None;
    for s in &scenes {
        if !s.pictures.items.iter().any(|i| i.what == What::WordBox("result_layer")) {
            continue;
        }
        g35_result_scenes += 1;
        for g in result_gaps(&s.pictures, &layout) {
            g35_gaps += 1;
            if !g.ok() {
                g35_failed.push(format!("2.2 {} {}", s.name, g.line()));
            }
            if g.a == "board_mine (lowest letters)" {
                if g35_mine.as_ref().is_none_or(|(_, m)| g.gap < *m) {
                    g35_mine = Some((s.name.clone(), g.gap));
                }
            } else if g.a == "next_line (lowest letters)" {
                g35_above = g35_above.min(g.gap);
            } else if g.b == "the bottom of the screen" {
                g35_below = g35_below.min(g.gap);
            } else if g35_least.as_ref().is_none_or(|(_, l)| g.gap < l.gap) {
                g35_least = Some((s.name.clone(), g));
            }
        }
    }
    writeln!(
        summary,
        "G35 2.2 gaps of the result screens: {g35_gaps} gaps in {g35_result_scenes} scenes; the smallest between two lines {}; under board_mine at least {} ({MINE_LINE_BELOW}); over the last line at least {g35_above:.1} px ({LAST_LINE_ABOVE}), under it at least {g35_below:.1} px ({LAST_LINE_BELOW}); below a limit: {}",
        g35_least.as_ref().map_or("none".to_string(), |(n, g)| format!("in {n}: {}", g.line())),
        g35_mine.as_ref().map_or("no scene with board_mine".to_string(), |(n, m)| format!("{m:.1} px in {n}")),
        g35_failed.len()
    )
    .unwrap();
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
    writeln!(summary, "panels, bars, numbers, name tags and texts inside 960x540 in every scene: {all_inside}").unwrap();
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
        eprintln!("a bar, number, name tag, panel or text lies outside 960x540, two result lines touch, two parts overlap, or a text lies under the GAMES button");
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
    // G34 2.2 (i) and check 2 (j).
    let mut g34_failed: Vec<String> = Vec::new();
    let mut bar_cases = 0;
    let mut exact_same: Vec<String> = Vec::new();
    let mut exact_changed: Vec<String> = Vec::new();
    let mut unit_checked = false;
    // G35 check 6 (i).
    let mut g35_same: Vec<String> = Vec::new();
    let mut g35_changed: Vec<String> = Vec::new();
    let mut g35_planted = false;
    // G38 check 6 (k).
    let mut g38_failed: Vec<String> = Vec::new();
    let mut g38_same: Vec<String> = Vec::new();
    let mut g38_changed: Vec<String> = Vec::new();
    let mut g38_planted = false;
    let mut g38_staying = false;
    // The pixels outside every place that differ by 1 level of 255 in the box of a word or number
    // that does not change (letters moved on their sheet), by picture.
    let mut g38_by_one: Vec<(String, usize)> = Vec::new();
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
            // G34 2.2 (i) with G38 F4: at the four result cases and the moment of G24 2.2, the
            // pixels where the bars would be are the same as in a picture with them left out,
            // and not all the same as in a picture with them drawn under the layer.
            if RESULT_CASES.contains(&name.as_str()) || name == RING_CASE {
                let bars = result_bar_items(c, look, talk, &art.art, &layout, &words);
                let count = bars.iter().filter(|i| matches!(i.what, What::G8(BoardPart::Bar(_)))).count();
                let areas: Vec<(f64, f64, f64, f64)> = bars.iter().filter_map(|i| picture_bounds(&layout, &i.draw)).collect();
                let layer = pictures.items.iter().position(|i| i.what == What::WordBox("result_layer")).unwrap_or(0);
                let mut without = pictures.clone();
                without.items.retain(|i| !is_bar(i.what));
                let mut with = pictures.clone();
                for (k, item) in bars.iter().cloned().enumerate() {
                    with.items.insert(layer + k, item);
                }
                let a = top_down(&img.bytes);
                draw_pictures(&without, &art, &mut digits);
                let b = top_down(&get_screen_data().bytes);
                draw_pictures(&with, &art, &mut digits);
                let h = top_down(&get_screen_data().bytes);
                // Each of the three pictures must have the full size, and some pixel must be
                // compared; else the case fails.
                match full_size(&[("now", &a), ("without the bars", &b), ("with the bars", &h)]) {
                    Err(why) => {
                        g34_failed.push(format!("2.2 {name}: {why}"));
                        writeln!(summary, "G34 2.2 result screen: {file}: FAILED: {why}").unwrap();
                    }
                    Ok(()) => {
                        let (n, same_b) = compare_in(&a, &b, &areas);
                        let (_, same_h) = compare_in(&a, &h, &areas);
                        let drawn = pictures.items.iter().filter(|i| is_bar(i.what)).count();
                        writeln!(
                            summary,
                            "G34 2.2 result screen: {file}: a screen of the match would draw {count} bars ({} parts); {n} pixels where they would be; differ from the picture with them left out: {}; differ from a picture with them under the layer: {}; parts drawn: {drawn}",
                            bars.len(),
                            n - same_b,
                            n - same_h
                        )
                        .unwrap();
                        if n == 0 || count == 0 || same_b != n || same_h == n || drawn > 0 {
                            g34_failed.push(format!("2.2 {name}: {count} bars, {n} pixels, {} differ without, {} with them under the layer, drawn {drawn}", n - same_b, n - same_h));
                        }
                    }
                }
                bar_cases += 1;
            }
            // G34 check 2 (j): the picture against the earlier one of the same name, exactly.
            if let (Some(folder), true) = (&opts.earlier, next < first_new) {
                let now = top_down(&img.bytes);
                let old = std::fs::read(folder.join(&file)).ok().and_then(|b| Image::from_file_with_format(&b, Some(ImageFormat::Png)).ok());
                match old {
                    None => g34_failed.push(format!("check 2: {file} not found in the earlier folder")),
                    Some(old) if full_size(&[("now", &now), ("earlier", &old.bytes)]).is_err() => g34_failed.push(format!(
                        "check 2: {file}: the earlier picture is {} x {} ({} bytes), the one now {} bytes; not the full size of the screen",
                        old.width,
                        old.height,
                        old.bytes.len(),
                        now.len()
                    )),
                    Some(old) if old.bytes == now => exact_same.push(file.clone()),
                    Some(old) => {
                        let back = put_back(scene, &art.art, &layout, &words);
                        let small = down_label(&View::of(c), &layout, &words, Unit::Small).filter(|l| pictures.items.iter().any(|i| i.draw == Draw::Label(l.clone())));
                        let shot = |p: &Pictures, digits: &mut Digits| {
                            draw_pictures(p, &art, digits);
                            let mut i = get_screen_data();
                            for px in i.bytes.chunks_exact_mut(4) {
                                px[3] = 255;
                            }
                            top_down(&i.bytes)
                        };
                        let back_p = back.clone().unwrap_or_else(|| pictures.clone());
                        let (checked, way) = match &small {
                            None => {
                                let rb = shot(&back_p, &mut digits);
                                (exact(&now, &old.bytes, &rb, None), if back.is_some() { "drawn again with the earlier rings or bars put back" } else { "nothing to put back" })
                            }
                            Some(l) => {
                                let gone = |p: &Pictures| {
                                    let mut q = p.clone();
                                    q.items.retain(|i| i.draw != Draw::Label(l.clone()));
                                    q
                                };
                                let wn = shot(&gone(pictures), &mut digits);
                                let wb = shot(&gone(&back_p), &mut digits);
                                let b = l.glyph_box(&layout).expect("the box of the words of SMALL");
                                (exact(&now, &old.bytes, &wb, Some((pixels_of(b, 1.0), &wn, &wb))), "the words of SMALL taken out of the picture now and of the earlier one")
                            }
                        };
                        match checked {
                            Ok(e) => {
                                writeln!(
                                    summary,
                                    "G34 check 2: {file}: {} pixels changed; {way}; unexplained {}{}",
                                    e.changed,
                                    e.unexplained,
                                    e.first.map_or(String::new(), |(x, y)| format!(", the first at x {x}, y {y}"))
                                )
                                .unwrap();
                                if e.unexplained > 0 {
                                    g34_failed.push(format!("check 2 {file}: {} unexplained, the first at {:?}", e.unexplained, e.first));
                                }
                            }
                            Err(why) => {
                                writeln!(summary, "G34 check 2: {file}: FAILED: {why}").unwrap();
                                g34_failed.push(format!("check 2 {file}: {why}"));
                            }
                        }
                        exact_changed.push(file.clone());
                    }
                }
            }
            // G35 check 6 (i): the picture against the one of the same name in the folder of the
            // commit before G35. A picture without the dark layer of the result screen is the same
            // in every pixel; one with it differs only in the boxes of the old lines (as the code
            // before G35 drew them, `G35_OLD_BOXES`) and of the lines of `G35_NEW_KEYS` as drawn
            // now, each widened by `G35_EDGE`. Under the keypad the new picture draws none of these
            // lines, so there only the old boxes count.
            if let (Some(folder), true) = (&opts.g35_before, next < first_g35) {
                let now = top_down(&img.bytes);
                let stem = file.trim_end_matches(".png");
                let result = pictures.items.iter().any(|i| i.what == What::WordBox("result_layer"));
                let old_boxes = if result { g35_old_boxes(stem, words.lang) } else { Vec::new() };
                let new_boxes: Vec<Area> = if result {
                    pictures
                        .items
                        .iter()
                        .filter_map(|i| match (i.what, &i.draw) {
                            (What::Word(k), Draw::Label(l)) if G35_NEW_KEYS.contains(&k) => l.glyph_box(&layout),
                            _ => None,
                        })
                        .collect()
                } else {
                    Vec::new()
                };
                let boxes: Vec<Area> = old_boxes.iter().chain(new_boxes.iter()).copied().collect();
                let word_boxes: Vec<(String, Area)> = pictures
                    .items
                    .iter()
                    .filter(|i| matches!(i.draw, Draw::Label(_) | Draw::Shape(Shape::Text { .. })))
                    .filter_map(|i| picture_bounds(&layout, &i.draw).map(|b| (format!("{:?} at x {:.1}, y {:.1}, {:.1} x {:.1}", i.what, b.0, b.1, b.2, b.3), b)))
                    .collect();
                let old = std::fs::read(folder.join(&file)).ok().and_then(|b| Image::from_file_with_format(&b, Some(ImageFormat::Png)).ok());
                match old.map(|o| g35_changes(&now, &o.bytes, &boxes, &word_boxes).map(|c| (c, o))) {
                    None => g35_failed.push(format!("check 6: {file} not found in the earlier folder")),
                    Some(Err(why)) => {
                        writeln!(summary, "G35 check 6: {file}: FAILED: {why}").unwrap();
                        g35_failed.push(format!("check 6 {file}: {why}"));
                    }
                    Some(Ok((c, _))) if c.changed == 0 => g35_same.push(file.clone()),
                    Some(Ok((c, old))) => {
                        writeln!(
                            summary,
                            "G35 check 6: {file}: {}; boxes {} old and {} new; {} pixels changed, {} outside the boxes{}",
                            if result { "result screen" } else { "NOT a result screen" },
                            old_boxes.len(),
                            new_boxes.len(),
                            c.changed,
                            c.outside,
                            c.first.map_or(String::new(), |(x, y, b, a)| format!(
                                " (the first at x {x}, y {y}: before {b:?}, now {a:?}; the largest difference of a channel outside {}; {} of them in the box of a word or number: {})",
                                c.most,
                                c.in_words,
                                c.words.join("; ")
                            ))
                        )
                        .unwrap();
                        if c.outside > 0 {
                            g35_failed.push(format!("check 6 {file}: {} pixels outside the boxes, the first {:?}", c.outside, c.first));
                        }
                        g35_changed.push(file.clone());
                        // Once: the check can fail. A copy with one more changed pixel put next to a
                        // new box, just outside it, gives one more pixel outside (nothing of it is
                        // written).
                        if !g35_planted {
                            if let Some(b) = new_boxes.first() {
                                let (x0, y0, _, y1) = pixels_of(*b, G35_EDGE);
                                if x0 > 0 {
                                    let (x, y) = (x0 - 1, (y0 + y1) / 2);
                                    let mut planted = now.clone();
                                    let i = (y * SCREEN_W as usize + x) * 4;
                                    for k in 0..3 {
                                        planted[i + k] = 255 - old.bytes[i + k];
                                    }
                                    let p = g35_changes(&planted, &old.bytes, &boxes, &word_boxes).unwrap_or_default();
                                    let found = p.outside == c.outside + 1;
                                    writeln!(
                                        summary,
                                        "G35 check 6, the check can fail: {file}: one changed pixel put at x {x}, y {y}, next to the box of a new line (x {:.1}, y {:.1}, {:.1} x {:.1}, widened by {G35_EDGE} px), outside it: {} outside before, {} with it ({}); not written",
                                        b.0,
                                        b.1,
                                        b.2,
                                        b.3,
                                        c.outside,
                                        p.outside,
                                        if found { "found" } else { "NOT FOUND" }
                                    )
                                    .unwrap();
                                    if !found {
                                        g35_failed.push(format!("check 6: the pixel put next to a box in {file} was not found"));
                                    }
                                    g35_planted = true;
                                }
                            }
                        }
                    }
                }
            }
            // G38 check 6 (k): the picture the game drew now against the one of the same name in
            // the folder of the pictures the game drew before G38. Every pixel that differs in any
            // channel lies in an old or a new place of the things of G38 (`g38_boxes`), each
            // widened by `G35_EDGE` (1 px) for smooth edges; the comparison is that of G35 with the
            // sides of the earlier picture checked (`g38_changes`). A pixel outside them is a
            // failure, also one in the box of a word that does not change; those that differ by 1
            // level of 255 there are counted for each picture as a finding.
            if let (Some(folder), true) = (&opts.g38_before, next < first_g38) {
                let now = top_down(&img.bytes);
                let old = std::fs::read(folder.join(&file)).ok().and_then(|b| Image::from_file_with_format(&b, Some(ImageFormat::Png)).ok());
                let measured = g38_boxes(scene, &layout, &g38_old, &words);
                let word_boxes: Vec<(String, Area)> = pictures
                    .items
                    .iter()
                    .filter(|i| matches!(i.draw, Draw::Label(_) | Draw::Shape(Shape::Text { .. })))
                    .filter_map(|i| picture_bounds(&layout, &i.draw).map(|b| (format!("{:?} at x {:.1}, y {:.1}, {:.1} x {:.1}", i.what, b.0, b.1, b.2, b.3), b)))
                    .collect();
                match (old, measured) {
                    (None, _) => g38_failed.push(format!("check 6: {file} not found or not read in the earlier folder")),
                    (_, Err(why)) => {
                        writeln!(summary, "G38 check 6: {file}: FAILED: {why}").unwrap();
                        g38_failed.push(format!("check 6 {file}: {why}"));
                    }
                    (Some(old), Ok((old_boxes, new_boxes))) => {
                        let boxes: Vec<Area> = old_boxes.iter().chain(new_boxes.iter()).map(|(_, b)| *b).collect();
                        match g38_changes(&now, &old, &boxes, &word_boxes) {
                            Err(why) => {
                                writeln!(summary, "G38 check 6: {file}: FAILED: {why}").unwrap();
                                g38_failed.push(format!("check 6 {file}: {why}"));
                            }
                            Ok(c) => {
                                if c.changed == 0 {
                                    g38_same.push(file.clone());
                                } else {
                                    let one = g38_one_level(&now, &old.bytes, &boxes, &word_boxes);
                                    let list = |v: &[(String, Area)]| v.iter().map(|(n, b)| format!("{n} x {:.1}, y {:.1}, {:.1} x {:.1}", b.0, b.1, b.2, b.3)).collect::<Vec<_>>().join("; ");
                                    writeln!(
                                        summary,
                                        "G38 check 6: {file}: {} pixels changed, {} outside the places, {one} of those by 1 level in the box of a word or number{}; old places: {}; new places: {}",
                                        c.changed,
                                        c.outside,
                                        c.first.map_or(String::new(), |(x, y, b, a)| format!(
                                            " (the first at x {x}, y {y}: before {b:?}, now {a:?}; the largest difference of a channel outside {}; {} of them in the box of a word or number: {})",
                                            c.most,
                                            c.in_words,
                                            c.words.join("; ")
                                        )),
                                        list(&old_boxes),
                                        list(&new_boxes)
                                    )
                                    .unwrap();
                                    if one > 0 {
                                        g38_by_one.push((file.clone(), one));
                                    }
                                    if c.outside > 0 {
                                        g38_failed.push(format!("check 6 {file}: {} pixels outside the places ({one} of them by 1 level in the box of a word or number; the largest difference {}), the first {:?}", c.outside, c.most, c.first));
                                    }
                                    g38_changed.push(file.clone());
                                }
                                // Once: one pixel changed by 2 levels inside a word that stays
                                // (a pixel of its box outside every place, the same in both
                                // pictures) is found.
                                if !g38_staying {
                                    let widened_in = |x: usize, y: usize| {
                                        boxes.iter().any(|&o| {
                                            let (a0, b0, a1, b1) = pixels_of(o, G35_EDGE);
                                            x >= a0 && x < a1 && y >= b0 && y < b1
                                        })
                                    };
                                    let same_at = |x: usize, y: usize| {
                                        let i = (y * SCREEN_W as usize + x) * 4;
                                        now.get(i..i + 4) == old.bytes.get(i..i + 4)
                                    };
                                    let staying = word_boxes.iter().find_map(|(n, b)| {
                                        let (x0, y0, x1, y1) = pixels_of(*b, 0.0);
                                        let (x, y) = ((x0 + x1) / 2, (y0 + y1) / 2);
                                        (x1 > x0 && y1 > y0 && !widened_in(x, y) && same_at(x, y)).then_some((n, x, y))
                                    });
                                    if let Some((n, x, y)) = staying {
                                        let mut changed = now.clone();
                                        let i = (y * SCREEN_W as usize + x) * 4;
                                        changed[i] = if changed[i] >= 2 { changed[i] - 2 } else { changed[i] + 2 };
                                        let with_it = g38_changes(&changed, &old, &boxes, &word_boxes).map_or(0, |p| p.outside);
                                        let found = with_it == c.outside + 1;
                                        writeln!(
                                            summary,
                                            "G38 check 6, a thing that stays: {file}: the red of one pixel at x {x}, y {y} inside the box of {n}, outside every place and the same in both pictures, changed by 2 levels ({} to {}): {} outside before, {} with it ({}); not written",
                                            now[i],
                                            changed[i],
                                            c.outside,
                                            with_it,
                                            if found { "found" } else { "NOT FOUND" }
                                        )
                                        .unwrap();
                                        if !found {
                                            g38_failed.push(format!("check 6: the pixel changed by 2 levels in {n} in {file} was not found"));
                                        }
                                        g38_staying = true;
                                    }
                                }
                                // Once: the check can fail. A copy with one more changed pixel put
                                // just left of a new place, outside it, gives one more pixel outside.
                                if !g38_planted {
                                    if let Some((n, b)) = new_boxes.first() {
                                        let (x0, y0, _, y1) = pixels_of(*b, G35_EDGE);
                                        let (x, y) = (x0.saturating_sub(1), (y0 + y1) / 2);
                                        let inside_any = boxes.iter().any(|&o| {
                                            let (a0, b0, a1, b1) = pixels_of(o, G35_EDGE);
                                            x >= a0 && x < a1 && y >= b0 && y < b1
                                        });
                                        if x0 > 0 && !inside_any {
                                            let mut planted = now.clone();
                                            let i = (y * SCREEN_W as usize + x) * 4;
                                            for k in 0..3 {
                                                planted[i + k] = 255 - old.bytes[i + k];
                                            }
                                            let with_it = g38_changes(&planted, &old, &boxes, &word_boxes).map_or(0, |p| p.outside);
                                            let found = with_it == c.outside + 1;
                                            writeln!(
                                                summary,
                                                "G38 check 6, the check can fail: {file}: one changed pixel put at x {x}, y {y}, next to the place of {n} (x {:.1}, y {:.1}, {:.1} x {:.1}, widened by {G35_EDGE} px), outside every place: {} outside before, {} with it ({}); not written",
                                                b.0,
                                                b.1,
                                                b.2,
                                                b.3,
                                                c.outside,
                                                with_it,
                                                if found { "found" } else { "NOT FOUND" }
                                            )
                                            .unwrap();
                                            if !found {
                                                g38_failed.push(format!("check 6: the pixel put next to a place in {file} was not found"));
                                            }
                                            g38_planted = true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // G34 check 2 (j), once: a pixel put into the middle of BIG is found by the same
            // comparison (on a copy; nothing of it is written).
            if !unit_checked && c.preview().is_none() && c.real().phase() != Phase::Over && !pictures.items.iter().any(|i| matches!(i.what, What::WordBox("result_layer" | "name_layer"))) {
                if let Some(Draw::Sprite(sp)) = pictures.find(What::Unit(Unit::Big)) {
                    if let Some(b) = art.art.clip(sp.clip).and_then(|d| opaque.on_screen(sp, d)) {
                        let (x0, y0, x1, y1) = pixels_of(b, 0.0);
                        let (x, y) = ((x0 + x1) / 2, (y0 + y1) / 2);
                        let now = top_down(&img.bytes);
                        let mut planted = now.clone();
                        let i = (y * SCREEN_W as usize + x) * 4;
                        for k in 0..3 {
                            planted[i + k] = 255 - planted[i + k];
                        }
                        // As a change of the drawing would, the pixel lies in the picture now and in
                        // the one drawn again; the picture as captured stands for the earlier one.
                        // A picture of another size gives no count, so the pixel is not found.
                        let e = exact(&planted, &now, &planted, None).unwrap_or_else(|why| {
                            writeln!(summary, "G34 check 2, the check can fail: {file}: FAILED: {why}").unwrap();
                            Exact::default()
                        });
                        let found = e.changed == 1 && e.unexplained == 1 && e.first == Some((x, y));
                        writeln!(
                            summary,
                            "G34 check 2, the check can fail: {file}: one pixel put at x {x}, y {y} in the middle of BIG (its box x {:.1}, y {:.1}, {:.1} x {:.1}): {} changed, {} unexplained ({}); not written",
                            b.0,
                            b.1,
                            b.2,
                            b.3,
                            e.changed,
                            e.unexplained,
                            if found { "found" } else { "NOT FOUND" }
                        )
                        .unwrap();
                        if !found {
                            g34_failed.push(format!("check 2: the pixel put into BIG in {file} was not found"));
                        }
                        unit_checked = true;
                    }
                }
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
    // G34 check 2 (j): the pictures of the direction check and of the background alone, exactly;
    // nothing is put back in them.
    if let Some(folder) = &opts.earlier {
        let others: Vec<String> =
            DIRECTION_FILES.iter().map(|f| f.to_string()).chain(distances.iter().enumerate().map(|(k, mm)| format!("bg_{}_{mm}mm.png", k + 1))).collect();
        for file in others {
            let read = |d: &Path| std::fs::read(d.join(&file)).ok().and_then(|b| Image::from_file_with_format(&b, Some(ImageFormat::Png)).ok());
            match (read(&dir), read(folder)) {
                (Some(now), Some(old)) if full_size(&[("now", &now.bytes), ("earlier", &old.bytes)]).is_err() => {
                    g34_failed.push(format!("check 2: {file}: {} and {} bytes, not the full size of the screen", now.bytes.len(), old.bytes.len()))
                }
                (Some(now), Some(old)) if now.bytes == old.bytes => exact_same.push(file),
                (Some(now), Some(old)) => {
                    match exact(&now.bytes, &old.bytes, &now.bytes, None) {
                        Ok(e) => {
                            writeln!(summary, "G34 check 2: {file}: {} pixels changed; nothing to put back; unexplained {}, the first at {:?}", e.changed, e.unexplained, e.first).unwrap();
                            g34_failed.push(format!("check 2 {file}: {} unexplained", e.unexplained));
                        }
                        Err(why) => g34_failed.push(format!("check 2 {file}: {why}")),
                    }
                    exact_changed.push(file);
                }
                _ => g34_failed.push(format!("check 2: {file} not read now or earlier")),
            }
        }
        writeln!(
            summary,
            "G34 check 2 against the earlier folder {:?}: {} pictures changed: {}; {} the same in every pixel: {}",
            folder.file_name().unwrap_or_default(),
            exact_changed.len(),
            exact_changed.join(" "),
            exact_same.len(),
            exact_same.join(" ")
        )
        .unwrap();
    }
    if bar_cases != RESULT_CASES.len() + 1 {
        g34_failed.push(format!("2.2 {bar_cases} of {} result screens compared", RESULT_CASES.len() + 1));
    }
    if !unit_checked {
        g34_failed.push("check 2: the pixel put into a unit was not tried".to_string());
    }
    writeln!(
        summary,
        "G34 checks of the picture program (2.2, check 2{}): {}",
        if opts.earlier.is_some() { " against the earlier folder" } else { " without the earlier folder" },
        if g34_failed.is_empty() { "all pass".to_string() } else { format!("FAILED: {g34_failed:?}") }
    )
    .unwrap();
    if let Some(folder) = &opts.g35_before {
        if !g35_planted {
            g35_failed.push("check 6: the pixel next to a box was not tried".to_string());
        }
        writeln!(
            summary,
            "G35 check 6 against the earlier folder {:?}: {} pictures changed: {}; {} the same in every pixel",
            folder.file_name().unwrap_or_default(),
            g35_changed.len(),
            g35_changed.join(" "),
            g35_same.len()
        )
        .unwrap();
    }
    if let Some(folder) = &opts.g38_before {
        if !g38_planted {
            g38_failed.push("check 6: the pixel next to a place was not tried".to_string());
        }
        if !g38_staying {
            g38_failed.push("check 6: the pixel changed by 2 levels in a thing that stays was not tried".to_string());
        }
        writeln!(
            summary,
            "G38 check 6 against the earlier folder {:?}: {} of {} earlier pictures changed: {}; {} the same in every pixel: {}",
            folder.file_name().unwrap_or_default(),
            g38_changed.len(),
            first_g38,
            g38_changed.join(" "),
            g38_same.len(),
            g38_same.join(" ")
        )
        .unwrap();
        writeln!(
            summary,
            "G38 check 6, pixels outside every place by 1 level in the box of a word or number (letters moved on their sheet), by picture: {}",
            if g38_by_one.is_empty() { "none".to_string() } else { g38_by_one.iter().map(|(f, n)| format!("{f} {n}")).collect::<Vec<_>>().join(", ") }
        )
        .unwrap();
        if g38_changed.len() + g38_same.len() != first_g38 {
            g38_failed.push(format!("check 6: {} of {first_g38} earlier pictures compared", g38_changed.len() + g38_same.len()));
        }
        writeln!(summary, "G38 checks of the picture program (check 6 against the earlier folder): {}", if g38_failed.is_empty() { "all pass".to_string() } else { format!("FAILED: {g38_failed:?}") }).unwrap();
    }
    writeln!(
        summary,
        "G35 checks of the picture program (2.2{}; letters asked for that were not made while loading: {}): {}",
        if opts.g35_before.is_some() { ", check 6 against the earlier folder" } else { "" },
        digits.misses(),
        if g35_failed.is_empty() { "all pass".to_string() } else { format!("FAILED: {g35_failed:?}") }
    )
    .unwrap();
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
        || !g34_failed.is_empty()
        || !g35_failed.is_empty()
        || !g38_failed.is_empty()
    {
        eprint!("{summary}");
        eprintln!(
            "pictures {next}/{}, empty {empty}, glyphs not baked {}, sheets the same {sheets_same}, G19 checks below a limit {g19_failed:?}, G22 checks failed {g22_failed:?}, G24 checks failed {g24_failed:?}, G26 checks failed {g26_failed:?}, G34 checks failed {g34_failed:?}, G35 checks failed {g35_failed:?}, G38 checks failed {g38_failed:?}",
            scenes.len(),
            digits.misses()
        );
        std::process::exit(1);
    }
    std::fs::write(dir.join("summary.txt"), &summary).expect("summary");
    print!("{summary}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blank() -> Vec<u8> {
        vec![0u8; SCREEN_W as usize * SCREEN_H as usize * 4]
    }

    fn set(p: &mut [u8], x: usize, y: usize) {
        p[(y * SCREEN_W as usize + x) * 4] = 200;
    }

    /// G34 check 2 (j) can fail: a changed pixel that the picture put back does not give back is
    /// unexplained; with the words of SMALL, a pixel outside their box now, a pixel of the
    /// earlier words at another height, and earlier words wider than the box are unexplained.
    #[test]
    fn exact_comparison_finds_what_the_way_does_not_explain() {
        let earlier = blank();
        let mut now = blank();
        set(&mut now, 10, 10);
        assert_eq!(exact(&now, &earlier, &earlier, None), Ok(Exact { changed: 1, unexplained: 0, first: None }));
        assert_eq!(exact(&now, &earlier, &now, None), Ok(Exact { changed: 1, unexplained: 1, first: Some((10, 10)) }));

        // The words now at x 100..110, y 50..60; the earlier words at x 20..28 at that height.
        let without = blank();
        let mut words_now = blank();
        set(&mut words_now, 105, 55);
        let mut words_before = blank();
        set(&mut words_before, 20, 52);
        set(&mut words_before, 27, 58);
        let b = (100, 50, 110, 60);
        let words = |now: &[u8], before: &[u8]| exact(now, before, &without, Some((b, &without, &without))).expect("full size");
        assert_eq!(words(&words_now, &words_before).unexplained, 0);
        let mut stray = words_now.clone();
        set(&mut stray, 300, 300);
        assert_eq!(words(&stray, &words_before).first, Some((300, 300)));
        let mut low = words_before.clone();
        set(&mut low, 22, 70);
        assert_eq!(words(&words_now, &low).first, Some((22, 70)));
        let mut wide = words_before.clone();
        set(&mut wide, 40, 55);
        assert_eq!(words(&words_now, &wide).unexplained, 3);
    }

    /// Pictures that are not of the full size: empty, one pixel short, one byte short, one pixel
    /// too long.
    fn wrong_sizes() -> Vec<Vec<u8>> {
        let n = SCREEN_W as usize * SCREEN_H as usize * 4;
        vec![Vec::new(), vec![0u8; n - 4], vec![0u8; n - 1], vec![0u8; n + 4]]
    }

    /// G34 (correction at the middle stop): `exact` without the words of SMALL fails when the
    /// picture now, the earlier one or the one put back is empty, short or longer, each in turn
    /// and all at once.
    #[test]
    fn exact_comparison_fails_on_an_empty_or_short_picture() {
        let full = blank();
        for bad in wrong_sizes() {
            let n = bad.len();
            assert!(exact(&bad, &full, &full, None).is_err(), "now of {n} bytes");
            assert!(exact(&full, &bad, &full, None).is_err(), "earlier of {n} bytes");
            assert!(exact(&full, &full, &bad, None).is_err(), "put back of {n} bytes");
            assert!(exact(&bad, &bad, &bad, None).is_err(), "all of {n} bytes");
        }
    }

    /// G34 (correction at the middle stop): `exact` with the words of SMALL fails when any of
    /// its five pictures is empty, short or longer: now, earlier, put back, now without the
    /// words, put back without the words.
    #[test]
    fn exact_comparison_with_the_words_fails_on_an_empty_or_short_picture() {
        let full = blank();
        let b = (100, 50, 110, 60);
        assert!(exact(&full, &full, &full, Some((b, &full, &full))).is_ok());
        for bad in wrong_sizes() {
            let n = bad.len();
            assert!(exact(&bad, &full, &full, Some((b, &full, &full))).is_err(), "now of {n} bytes");
            assert!(exact(&full, &bad, &full, Some((b, &full, &full))).is_err(), "earlier of {n} bytes");
            assert!(exact(&full, &full, &bad, Some((b, &full, &full))).is_err(), "put back of {n} bytes");
            assert!(exact(&full, &full, &full, Some((b, &bad, &full))).is_err(), "now without the words of {n} bytes");
            assert!(exact(&full, &full, &full, Some((b, &full, &bad))).is_err(), "put back without the words of {n} bytes");
            assert!(exact(&bad, &bad, &bad, Some((b, &bad, &bad))).is_err(), "all of {n} bytes");
        }
    }

    /// G35 check 6 (i) can fail: a changed pixel in a box, or in the 1 px around it, is allowed;
    /// one more pixel next to that, outside it, is found and named; a short picture is an error.
    #[test]
    fn g35_comparison_finds_a_pixel_next_to_a_box() {
        let old = blank();
        let b = (100.0, 200.0, 50.0, 20.0);
        let put = |p: &mut Vec<u8>, x: usize, y: usize| p[(y * SCREEN_W as usize + x) * 4] = 9;
        let mut now = old.clone();
        put(&mut now, 120, 210);
        put(&mut now, 99, 210);
        let c = g35_changes(&now, &old, &[b], &[]).unwrap();
        assert_eq!((c.changed, c.outside), (2, 0));
        put(&mut now, 98, 210);
        let c = g35_changes(&now, &old, &[b], &[("far".to_string(), (90.0, 205.0, 5.0, 10.0))]).unwrap();
        assert_eq!((c.changed, c.outside, c.first, c.most, c.in_words), (3, 1, Some((98, 210, [0, 0, 0], [9, 0, 0])), 9, 0));
        assert!(c.words.is_empty());
        // The same pixel in the box of a word is still outside, and that word is named.
        let c = g35_changes(&now, &old, &[b], &[("far".to_string(), (90.0, 205.0, 5.0, 10.0)), ("near".to_string(), (97.0, 205.0, 2.0, 10.0))]).unwrap();
        assert_eq!((c.outside, c.in_words, c.words), (1, 1, vec!["near".to_string()]));
        assert!(g35_changes(&now[4..], &old, &[b], &[]).is_err());
    }

    /// G37 check 7: the scenes are made without a window, in this order, at the moments the spec
    /// names, in a match. (Their old and new boxes of G37 check 6 went with that comparison; G38
    /// check 6 measures its places in them in `g38_new_scenes_and_the_places_of_every_scene`.)
    #[test]
    fn g37_new_scenes_at_their_moments() {
        let art = load_art(&art_dir()).art;
        let layout = frontline_swap::board::words::word_glyph_sheets().layout;
        let made = g37_scenes();
        let names: Vec<&str> = made.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            names,
            ["g37_planner_clock_505", "g37_planner_clock_1432", "g37_idle_clock_880", "g37_idle_clock_899", "g37_seed_2_idle_clock_885", "g37_sign_and_will_fall_at_38"]
        );
        let clocks: Vec<u32> = made.iter().map(|s| s.control.real().clock()).collect();
        assert_eq!(clocks, [505, 1432, 880, 899, 885, 600]);
        for lang in [Lang::English, Lang::Korean] {
            let words = Words::of(lang);
            for s in &made {
                let m = s.control.real();
                assert!(s.control.preview().is_none() && m.phase() == Phase::Walking, "{}: in a match", s.name);
            }
            // The moments the spec names: SMALL in front with the big hunter close, BIG in front
            // with will_fall, and the sign with will_fall.
            let at = |name: &str| made.iter().find(|s| s.name == name).expect("made");
            for name in ["g37_idle_clock_880", "g37_idle_clock_899"] {
                assert_eq!(at(name).control.real().front(), Unit::Small, "{name}");
            }
            for name in ["g37_seed_2_idle_clock_885", "g37_sign_and_will_fall_at_38"] {
                let s = at(name);
                let pictures = screen(&s.control, &s.look, &s.talk, &art, &layout, &words);
                assert_eq!(s.control.real().front(), Unit::Big, "{name}");
                assert!(labels(&pictures).iter().any(|l| l.key == "will_fall"), "{lang:?} {name}: will_fall shows");
            }
            let s = at("g37_sign_and_will_fall_at_38");
            assert!(labels(&screen(&s.control, &s.look, &s.talk, &art, &layout, &words)).iter().any(|l| l.key == "sign_took"), "{lang:?}: the sign shows");
        }
    }

    /// A scene of the program made from a scene of the view, drawn in a word set.
    fn scene_of(s: &ViewScene, art: &frontline_swap::board::view::Art, layout: &glyph_sheet::Layout, words: &Words) -> Scene {
        let pictures = screen(&s.control, &s.look, &s.talk, art, layout, words);
        Scene { name: s.name.clone(), control: s.control.clone(), look: s.look.clone(), talk: s.talk.clone(), pictures, parts: Vec::new(), page: String::new() }
    }

    /// G38 check 7: the new scenes are made without a window, in this order, at the moments the
    /// spec names; and G38 check 6 (k) can measure its old and new places in each of them and in
    /// every scene of G37 check 7 and of one loop of the preview, in both word sets: both old
    /// columns with their numbers, an old block with its number for each hit in view and a tag
    /// for each, both bars, and the old and the new `will_fall` and `unit_down` at the same steps.
    #[test]
    fn g38_new_scenes_and_the_places_of_every_scene() {
        let art = load_art(&art_dir()).art;
        let layout = frontline_swap::board::words::word_glyph_sheets().layout;
        let old_letters = g38_old_letters();
        let made = g38_scenes();
        let names: Vec<&str> = made.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "g38_planner_swap_to_small_step_1",
                "g38_planner_swap_to_small_step_2",
                "g38_planner_swap_to_small_step_3",
                "g38_planner_swap_to_big_step_1",
                "g38_planner_swap_to_big_step_2",
                "g38_planner_swap_to_big_step_3",
                "g38_big_down",
                "g38_small_down"
            ]
        );
        for (k, side) in [Unit::Small, Unit::Big].into_iter().enumerate() {
            let at: Vec<&ViewScene> = made[3 * k..3 * k + 3].iter().collect();
            let clocks: Vec<u32> = at.iter().map(|s| s.control.real().clock()).collect();
            assert!(clocks.windows(2).all(|w| w[1] == w[0] + 1), "{side:?}: steps 1, 2 and 3 after the swap: {clocks:?}");
            for s in &at {
                let v = View::of(&s.control);
                assert!(s.control.preview().is_none() && v.m.phase() == Phase::Walking && v.m.front() == side && v.m.both_stand(), "{}", s.name);
                let rest = frontline_swap::control::Places::at_rest(side);
                assert!([Unit::Big, Unit::Small].iter().any(|&u| (v.places.x(u) - rest.x(u)).abs() > 0.01), "{}: the units still change places", s.name);
            }
        }
        for (s, unit) in made[6..].iter().zip([Unit::Big, Unit::Small]) {
            assert!(!s.control.real().stands(unit) && s.control.real().down_time(unit) > 0, "{}: {unit:?} is down", s.name);
        }
        let mut seen = [0usize; 3];
        for lang in [Lang::English, Lang::Korean] {
            let words = Words::of(lang);
            let all: Vec<ViewScene> = made.iter().cloned().chain(g37_scenes()).chain(frontline_swap::board::view::preview_loop()).collect();
            for s in &all {
                let scene = scene_of(s, &art, &layout, &words);
                let (old, new) = g38_boxes(&scene, &layout, &old_letters, &words).unwrap_or_else(|why| panic!("{lang:?} {}: {why}", s.name));
                // The match on the screen: in the preview, that of the preview.
                let m = View::of(&s.control).m;
                let count = |v: &[(String, Area)], start: &str| v.iter().filter(|(n, _)| n.starts_with(start)).count();
                let shows = |key: &str| labels(&scene.pictures).iter().filter(|l| l.key == key).count();
                assert_eq!((count(&old, "old column "), count(&old, "old number of the column "), count(&new, "bar ")), (2, 2, 2), "{lang:?} {}", s.name);
                let hits = m.hits_in_view().len();
                assert_eq!((count(&old, "old block of hit"), count(&old, "old number of hit"), count(&new, "tag of hit")), (hits, hits, hits), "{lang:?} {}", s.name);
                let falls = shows("will_fall");
                assert_eq!((count(&old, "old plate of will_fall"), count(&new, "will_fall"), count(&new, "plate of will_fall"), count(&new, "point of will_fall")), (falls, falls, falls, falls), "{lang:?} {}", s.name);
                let down = shows("unit_down");
                assert_eq!((count(&old, "old unit_down"), count(&new, "unit_down")), (down, down), "{lang:?} {}", s.name);
                seen[0] += hits;
                seen[1] += falls;
                seen[2] += down;
            }
        }
        assert!(seen.iter().all(|&n| n > 0), "hits, will_fall and unit_down measured: {seen:?}");
    }

    /// G38 check 6 (k): an earlier picture with the number of bytes of the screen but other sides
    /// (540 x 960) is refused before anything is compared; one of 960 x 540 is compared. Blank
    /// pictures are compared here, not pictures the game drew.
    #[test]
    fn g38_comparison_refuses_an_earlier_picture_of_other_sides() {
        let now = blank();
        let turned = Image { bytes: blank(), width: SCREEN_H as u16, height: SCREEN_W as u16 };
        assert_eq!(turned.bytes.len(), now.len());
        let refused = g38_changes(&now, &turned, &[], &[]).map(|c| c.changed);
        assert_eq!(refused, Err("the earlier picture is 540 x 960, not 960 x 540".to_string()));
        let right = Image { bytes: blank(), width: SCREEN_W as u16, height: SCREEN_H as u16 };
        assert_eq!(g38_changes(&now, &right, &[], &[]).map(|c| (c.changed, c.outside)), Ok((0, 0)));
        let short = Image { bytes: blank()[4..].to_vec(), width: SCREEN_W as u16, height: SCREEN_H as u16 };
        assert!(g38_changes(&now, &short, &[], &[]).is_err(), "a picture cut short is refused");
    }

    /// G38 check 6 (k): with the places that `g38_boxes` measures in a scene the game draws (the
    /// sign and will_fall scene of G37 check 7, English), two blank pictures are compared (not
    /// pictures the game drew): a changed pixel inside a place, or in the 1 px around it, is
    /// allowed; one pixel just left of that, outside every place, is found.
    #[test]
    fn g38_comparison_finds_a_pixel_next_to_a_place() {
        let art = load_art(&art_dir()).art;
        let layout = frontline_swap::board::words::word_glyph_sheets().layout;
        let words = Words::of(Lang::English);
        let s = g37_scenes().into_iter().find(|s| s.name == "g37_sign_and_will_fall_at_38").expect("the scene");
        let (old_boxes, new_boxes) = g38_boxes(&scene_of(&s, &art, &layout, &words), &layout, &g38_old_letters(), &words).expect("measured");
        let boxes: Vec<Area> = old_boxes.iter().chain(new_boxes.iter()).map(|(_, b)| *b).collect();
        let (name, place) = new_boxes.iter().find(|(n, _)| n == "plate of will_fall").expect("the plate of will_fall").clone();
        let (x0, y0, _, y1) = pixels_of(place, G35_EDGE);
        let y = (y0 + y1) / 2;
        let old = Image { bytes: blank(), width: SCREEN_W as u16, height: SCREEN_H as u16 };
        let mut now = blank();
        now[(y * SCREEN_W as usize + x0) * 4] = 9;
        let c = g38_changes(&now, &old, &boxes, &[]).expect("compared");
        assert_eq!((c.changed, c.outside), (1, 0), "a pixel in the 1 px around {name}");
        let x = x0 - 1;
        assert!(!boxes.iter().any(|&b| {
            let (a0, b0, a1, b1) = pixels_of(b, G35_EDGE);
            x >= a0 && x < a1 && y >= b0 && y < b1
        }));
        now[(y * SCREEN_W as usize + x) * 4] = 9;
        let c = g38_changes(&now, &old, &boxes, &[]).expect("compared");
        assert_eq!((c.changed, c.outside, c.first), (2, 1, Some((x, y, [0, 0, 0], [9, 0, 0]))), "the pixel left of {name}");
    }

    /// G38 check 6 (k): a thing that G38 leaves as it was gives no place, so a pixel in it that
    /// changed by 2 levels is found. The box of the distance of the HUD is taken from a scene the
    /// game draws (the default match with Planner at clock 505, English) and found outside every
    /// place of that scene; two blank pictures are compared, one of them with that pixel changed.
    /// The pixels by 1 level of 255 in such a box are counted apart (`g38_one_level`).
    #[test]
    fn g38_comparison_finds_a_changed_pixel_in_a_thing_that_stays() {
        let art = load_art(&art_dir()).art;
        let layout = frontline_swap::board::words::word_glyph_sheets().layout;
        let words = Words::of(Lang::English);
        let s = g37_scenes().into_iter().find(|s| s.name == "g37_planner_clock_505").expect("the scene");
        let scene = scene_of(&s, &art, &layout, &words);
        let (old_boxes, new_boxes) = g38_boxes(&scene, &layout, &g38_old_letters(), &words).expect("measured");
        let boxes: Vec<Area> = old_boxes.iter().chain(new_boxes.iter()).map(|(_, b)| *b).collect();
        let distance = scene.pictures.items.iter().find(|i| i.what == What::Word("hud_distance")).and_then(|i| picture_bounds(&layout, &i.draw)).expect("the distance");
        let (x0, y0, x1, y1) = pixels_of(distance, 0.0);
        let (x, y) = ((x0 + x1) / 2, (y0 + y1) / 2);
        assert!(!boxes.iter().any(|&b| {
            let (a0, b0, a1, b1) = pixels_of(b, G35_EDGE);
            x >= a0 && x < a1 && y >= b0 && y < b1
        }), "the distance lies outside every place");
        let old = Image { bytes: blank(), width: SCREEN_W as u16, height: SCREEN_H as u16 };
        let mut now = blank();
        now[(y * SCREEN_W as usize + x) * 4] = 2;
        let words_drawn = [("distance".to_string(), distance)];
        let c = g38_changes(&now, &old, &boxes, &words_drawn).expect("compared");
        assert_eq!((c.changed, c.outside, c.most, c.in_words, c.first.map(|f| (f.0, f.1))), (1, 1, 2, 1, Some((x, y))));
        assert_eq!(g38_one_level(&now, &old.bytes, &boxes, &words_drawn), 0, "2 levels are not 1");
        now[(y * SCREEN_W as usize + x) * 4] = 1;
        assert_eq!(g38_one_level(&now, &old.bytes, &boxes, &words_drawn), 1, "1 level is counted apart");
        assert_eq!(g38_changes(&now, &old, &boxes, &words_drawn).map(|c| c.outside), Ok(1), "and is still outside");
    }
}
