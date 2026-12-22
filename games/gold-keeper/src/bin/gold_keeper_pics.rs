//! Picture check of the screens (G5 checks 3, 7 and 11). Runs to its end without a hand on
//! it: one window without sound opens for a short time, checks that drawing every word does
//! not grow or rebuild the glyph texture, draws the named scenes in the word set of this
//! build, writes one PNG per scene into the folder given as the first argument (outside the
//! repository), and closes by itself.
//!
//! `cargo run --release -p gold_keeper --bin gold_keeper_pics [--features korean] -- <out-folder> [<left> <top>] [<earlier-folder>]`
//! `cargo run --release -p gold_keeper --bin gold_keeper_pics [--features korean] -- <out-folder> <left> <top> <earlier-folder> <earlier-word-file>`
//!
//! The two optional numbers place the window: its left and top in points, counted from the
//! top left corner of the main screen with y downwards (negative numbers are allowed). On
//! macOS the window is moved before anything else happens, and the frame read back from the
//! window goes into `summary.txt`. Without the two numbers the window stays where it opens.
//!
//! The optional folder at the end holds earlier pictures: every picture written is compared
//! with the one of the same name there, and the program ends with exit code 1 when one is
//! above the limits (`compare_lines`).
//!
//! With the word file of the build that made the earlier pictures after the folder (the second
//! form), the comparison is exact instead (G29 check 8): every pixel that differs in any channel
//! is counted, inside the boxes of the six result lines of G29 2.2 (the box of the earlier words
//! and the box of the words of this build) or outside them. The program ends with exit code 1
//! when one pixel differs outside them (`line_compare_lines`). An earlier line gets the numbers
//! that the build of the earlier pictures gave it (`earlier_line`); the summary gives each of
//! the six lines earlier and now, and the program ends with exit code 1 when a placeholder is
//! left unfilled in one of them (`unfilled`).
//!
//! `... -- <out-folder> [<left> <top>] --earlier <earlier-folder>`
//!
//! G34 check 2 (j): with `--earlier` and the folder of the pictures of the commit before, every
//! picture written is compared with the one of the same name there in every channel
//! (`explain`): a pixel that differs at all is changed. A picture of the result screen is drawn
//! once more with the panels put back (G34 2.3); the changed pixels that this picture does not
//! give back as in the earlier PNG are unexplained. The program ends with exit code 1 when one
//! is. Without the option it works as before. Always, at every result screen, the pixels where
//! the panels would be are compared with a picture with them left out and with one with them
//! drawn (`panel_pixels`), and one pixel put into the middle of the scout is found
//! (`scout_check`).

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use gold_keeper::font::{Align, FontMetrics};
use gold_keeper::render::{
    distinct_colours, draw_frame, draw_games_button, flip_rows, lowest_alpha, set_opaque, set_virtual_screen, texture_probe, Art, Text,
};
use gold_keeper::rules::{Match, Phase};
use gold_keeper::screens::{
    best_text, fit_values, fix_text, frame, key_sizes, panel_texts, picture_scenes, result_items, Frame, TextItem, PANEL_KEYS, RESULT_BOX,
    RESULT_MAX_WIDTH, WHITE,
};
use gold_keeper::{fix_line, tenths, FixLine};
use gold_keeper::web::booth::{games_button, GamesButton, BUTTON};
use gold_keeper::view::{cell_dest, layout, SCREEN_H, SCREEN_W};
use gold_keeper::words::{Value, Words, ENGLISH, KEYS, KOREAN};
use macroquad::prelude::*;

/// The program gives up and closes after this many seconds.
const TIME_LIMIT: f64 = 50.0;

fn conf() -> Conf {
    // Before the window opens: a panic ends the program with exit code 1 and no summary,
    // never an abort.
    gold_keeper::render::exit_on_panic();
    Conf {
        window_title: "Gold Keeper pictures".to_string(),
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

/// The size of a glyph texture as the graphics card holds it.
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

/// Ends the program with exit code 1, without a summary, when a screen capture is not
/// 1280 x 720.
fn check_capture_size(img: &Image, what: &str, summary: &str) {
    if f64::from(img.width) != SCREEN_W || f64::from(img.height) != SCREEN_H {
        eprint!("{summary}");
        eprintln!("capture {what}: {} x {}, not {SCREEN_W} x {SCREEN_H}", img.width, img.height);
        std::process::exit(1);
    }
}

/// The two pictures of the direction check (not scenes).
const DIRECTION_FILES: [&str; 2] = ["00_direction_default_camera.png", "00_direction_virtual_screen.png"];

/// The direction check before the scenes: one white box at x 20, y 20, 60 x 30 px on black,
/// drawn once with the engine's default camera and once through `set_virtual_screen`, each
/// captured and saved as a PNG (not a scene), then read back from disk: the pixel at x 50,
/// y 35 must be white and the one at x 50, y 685 black in both. Ends the program with exit
/// code 1, without a summary, when not.
async fn direction_check(dir: &std::path::Path, summary: &mut String) {
    let box_white = Color::new(1.0, 1.0, 1.0, 1.0);
    let mut failed = Vec::new();
    for (file, virtual_screen) in [(DIRECTION_FILES[0], false), (DIRECTION_FILES[1], true)] {
        // A few frames first, so the window is on screen before the capture.
        for i in 0..=20 {
            if virtual_screen {
                set_virtual_screen();
            } else {
                set_default_camera();
            }
            clear_background(BLACK);
            draw_rectangle(20.0, 20.0, 60.0, 30.0, box_white);
            if i == 20 {
                let img = get_screen_data();
                check_capture_size(&img, file, summary);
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
        let (top, bottom) = (rgb(50, 35), rgb(50, 685));
        let ok = top == [255, 255, 255] && bottom == [0, 0, 0];
        if !ok {
            failed.push(file);
        }
        writeln!(
            summary,
            "direction {file}: {} x {} read back from disk; pixel (50, 35) {top:?} {}, pixel (50, 685) {bottom:?} {}",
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

/// The largest side of a glyph sheet.
const SHEET_LIMIT: u32 = if glyph_sheet::SHEET_WIDTH > glyph_sheet::MAX_SHEET_HEIGHT {
    glyph_sheet::SHEET_WIDTH
} else {
    glyph_sheet::MAX_SHEET_HEIGHT
};

/// One summary line per glyph sheet: its number, its size read from the graphics card (a
/// pixel of the sheet is drawn alone and flushed, and the texture bound last is its texture),
/// its steps and its count of glyphs; then a line with the largest side and one with the
/// layout value. Ends the program with exit code 1, without a summary, when a size cannot be
/// read, two sheets show the same texture, a size differs from the layout, or a side is above
/// 2048.
fn glyph_sheet_lines(text: &Text, when: &str, summary: &mut String) {
    let sheets = text.sheets();
    let layout = sheets.layout();
    let mut seen: Vec<u32> = Vec::new();
    let mut failed = Vec::new();
    let mut largest = 0;
    for (i, &(lw, lh)) in layout.sheets().iter().enumerate() {
        unsafe { get_internal_gl().flush() };
        sheets.draw_probe(i);
        unsafe { get_internal_gl().flush() };
        let steps: Vec<String> = layout.steps_of_sheet(i as u32).iter().map(|s| s.to_string()).collect();
        let size = match gpu::bound_texture() {
            Some((name, w, h)) => {
                if seen.contains(&name) {
                    failed.push(format!("sheet {i}: GL texture {name} again"));
                }
                seen.push(name);
                if (w, h) != (lw, lh) {
                    failed.push(format!("sheet {i}: {w} x {h} on the graphics card, {lw} x {lh} in the layout"));
                }
                if w > SHEET_LIMIT || h > SHEET_LIMIT {
                    failed.push(format!("sheet {i}: {w} x {h} is above {SHEET_LIMIT}"));
                }
                largest = largest.max(w).max(h);
                format!("{w} x {h} (GL texture {name}; layout {lw} x {lh})")
            }
            None => {
                failed.push(format!("sheet {i}: size not read"));
                "NOT READ".to_string()
            }
        };
        writeln!(
            summary,
            "glyph sheet {i} {when}: {size}; steps {}; {} glyphs",
            steps.join(" "),
            layout.glyphs_on_sheet(i as u32)
        )
        .unwrap();
    }
    writeln!(
        summary,
        "glyph sheets {when}: {} sheets, read from the graphics card; largest side {largest} (limit {SHEET_LIMIT}); {} glyphs in the layout",
        layout.sheets().len(),
        layout.glyphs().len()
    )
    .unwrap();
    writeln!(summary, "layout value {when}: {:016x}", layout.value()).unwrap();
    if !failed.is_empty() {
        eprint!("{summary}");
        eprintln!("glyph sheet check failed {when}: {failed:?}");
        std::process::exit(1);
    }
}

/// Limits of the comparison with earlier pictures: the largest difference of a colour
/// channel, and the count of pixels that differ by more than `PIXEL_LIMIT` in a channel.
const CHANNEL_LIMIT: u8 = 24;
const PIXEL_LIMIT: u8 = 4;
const PIXELS_ABOVE_LIMIT: usize = 200;

/// The folder of earlier pictures: the last argument when there is one after the output
/// folder (and after the window place, when that is given); with the window place, it may be
/// followed by the word file of the build that made them.
fn earlier_folder(args: &[String]) -> (Option<PathBuf>, Option<PathBuf>) {
    match args.len() {
        3 => (Some(PathBuf::from(&args[2])), None),
        5 => (Some(PathBuf::from(&args[4])), None),
        6 => (Some(PathBuf::from(&args[4])), Some(PathBuf::from(&args[5]))),
        _ => (None, None),
    }
}

/// The option of G34 check 2 (j), followed by the folder of the earlier pictures.
const EARLIER_OPTION: &str = "--earlier";

/// The arguments without `--earlier <folder>`, and that folder.
fn split_args(mut args: Vec<String>) -> (Vec<String>, Option<PathBuf>) {
    let exact = args.iter().position(|a| a == EARLIER_OPTION).map(|i| {
        let folder = args.get(i + 1).cloned().expect("a folder after --earlier");
        args.drain(i..i + 2);
        PathBuf::from(folder)
    });
    (args, exact)
}

/// A picture as captured: rows from the top, every alpha 255.
fn capture(art: &Art, text: &Text, fm: &FontMetrics, f: &Frame, button: Option<&GamesButton>) -> Vec<u8> {
    draw_frame(art, text, fm, f);
    if let Some(b) = button {
        draw_games_button(text, fm, b);
    }
    let mut img = get_screen_data();
    set_opaque(&mut img.bytes);
    flip_rows(&mut img.bytes, img.width as usize, img.height as usize);
    img.bytes
}

/// The boxes where the panels of G4 would be (`layout::panels`), in whole pixels.
fn panel_boxes() -> Vec<PixelBox> {
    layout::panels().into_iter().map(|(_, b)| pixel_box(b)).collect()
}

/// G34: an error unless every picture of `pictures` (a name and its bytes) has `width` x
/// `height` pixels of four bytes each.
fn full_size(pictures: &[(&str, &[u8])], width: u32, height: u32) -> Result<(), String> {
    let want = width as usize * height as usize * 4;
    match pictures.iter().find(|(_, p)| p.len() != want) {
        Some((name, p)) => Err(format!("the picture {name} has {} bytes, not {want} ({width} x {height} x 4)", p.len())),
        None => Ok(()),
    }
}

/// G34 2.3 (r): of two pictures of `width` x `height` (rows from the top), the pixels inside one
/// of `boxes`, and how many of them differ in any channel. An error when a picture has another
/// size or no pixel is compared.
fn panel_pixels(a: &[u8], b: &[u8], width: u32, height: u32, boxes: &[PixelBox]) -> Result<(usize, usize), String> {
    full_size(&[("now", a), ("other", b)], width, height)?;
    let mut compared = 0;
    let mut differ = 0;
    for (i, (pa, pb)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
        let (x, y) = ((i % width as usize) as i64, (i / width as usize) as i64);
        if boxes.iter().any(|b| x >= b.0 && x < b.2 && y >= b.1 && y < b.3) {
            compared += 1;
            if pa != pb {
                differ += 1;
            }
        }
    }
    if compared == 0 {
        return Err("no pixel compared where the panels would be".to_string());
    }
    Ok((compared, differ))
}

/// G34 check 2 (j) for one picture: the pixels that differ from the earlier picture in any
/// channel, and those of them that the picture with the earlier things put back does not give
/// back as in the earlier picture (all of them when nothing is put back), with the first of
/// them (x, y; rows from the top). Pixels where the put-back picture differs from the earlier
/// one count as unexplained too. An error when a picture is not `width` x `height`.
#[derive(Debug, PartialEq)]
struct Explained {
    changed: usize,
    unexplained: usize,
    first: Option<(usize, usize)>,
}

fn explain(now: &[u8], earlier: &[u8], put_back: Option<&[u8]>, width: u32, height: u32) -> Result<Explained, String> {
    full_size(&[("now", now), ("earlier", earlier)], width, height)?;
    if let Some(p) = put_back {
        full_size(&[("put back", p)], width, height)?;
    }
    let mut e = Explained { changed: 0, unexplained: 0, first: None };
    for (i, (a, b)) in now.chunks_exact(4).zip(earlier.chunks_exact(4)).enumerate() {
        let changed = a != b;
        let back = put_back.map_or(!changed, |p| &p[i * 4..i * 4 + 4] == b);
        if changed {
            e.changed += 1;
        }
        if (changed || put_back.is_some()) && !back {
            e.unexplained += 1;
            e.first.get_or_insert((i % width as usize, i / width as usize));
        }
    }
    Ok(e)
}

/// The exact comparison of G34 check 2 (j): every picture written against the one of the same
/// name in `earlier`, both read from disk; a picture of the result screen with the picture
/// drawn with the panels put back. One summary line per picture. Returns the count of pictures
/// with an unexplained pixel (a missing picture or another size counts).
fn explain_lines(dir: &std::path::Path, earlier: &std::path::Path, files: &[String], put_back: &HashMap<String, Vec<u8>>, summary: &mut String) -> usize {
    let mut failed = 0;
    let mut changed_files = Vec::new();
    for file in files {
        let read = |d: &std::path::Path| std::fs::read(d.join(file)).ok().and_then(|b| Image::from_file_with_format(&b, None).ok());
        let (Some(now), Some(before)) = (read(dir), read(earlier)) else {
            failed += 1;
            writeln!(summary, "exact {file}: NOT READ (now or earlier)").unwrap();
            continue;
        };
        if (now.width, now.height) != (before.width, before.height) {
            failed += 1;
            writeln!(summary, "exact {file}: OTHER SIZE").unwrap();
            continue;
        }
        let back = put_back.get(file).map(Vec::as_slice);
        let e = match explain(&now.bytes, &before.bytes, back, SCREEN_W as u32, SCREEN_H as u32) {
            Ok(e) => e,
            Err(why) => {
                failed += 1;
                writeln!(summary, "exact {file}: FAILED: {why}").unwrap();
                continue;
            }
        };
        if e.changed == 0 && e.unexplained == 0 {
            writeln!(summary, "exact {file}: the same in every pixel").unwrap();
            continue;
        }
        changed_files.push(file.clone());
        if e.unexplained > 0 {
            failed += 1;
        }
        writeln!(
            summary,
            "exact {file}: {} pixels changed; {} ({}); unexplained {}{}",
            e.changed,
            if back.is_some() { "drawn again with the panels put back" } else { "nothing put back" },
            if back.is_some() && e.unexplained == 0 { "the same as the earlier picture in every pixel" } else { "NOT the same as the earlier picture" },
            e.unexplained,
            e.first.map_or(String::new(), |(x, y)| format!(", the first at x {x}, y {y}"))
        )
        .unwrap();
    }
    writeln!(
        summary,
        "exact comparison with the earlier pictures: {} pictures, {} changed {changed_files:?}, {failed} with an unexplained pixel",
        files.len(),
        changed_files.len()
    )
    .unwrap();
    failed
}

/// The six result lines of G29 2.2, the only lines whose words changed.
const CHANGED_KEYS: [&str; 6] = ["fix_late", "fix_never", "fix_best", "best_first", "res_counts", "res_again"];

/// One of the six lines in the result scene of `m`, in the earlier words with the numbers the
/// build of the earlier pictures (part 33) gave it: `fix_late` the seconds after the warning,
/// `res_counts` and `res_again` the seed as well; the other three the numbers of this build.
fn earlier_line(key: &str, m: &Match, best_before: Option<u32>, words: &Words) -> String {
    let c = m.counts();
    let seed = Value::Whole(m.seed() as i64);
    match key {
        "fix_late" => match fix_line(m) {
            FixLine::ReachedAfterLateRecall { gold, ticks_after_warning, .. } => {
                let sortie = i64::from(m.worst_loss().map_or(0, |w| w.sortie));
                words.text(
                    "fix_late",
                    &[("sortie", Value::Whole(sortie)), ("gold", Value::Whole(gold.into())), ("secs", Value::Tenths(tenths(ticks_after_warning)))],
                )
            }
            other => panic!("fix_late drawn for {other:?}"),
        },
        "res_counts" => words.text(
            "res_counts",
            &[
                ("sorties", Value::Whole(c.sorties.into())),
                ("kept", Value::Whole(c.kept.into())),
                ("lost", Value::Whole(c.reached.into())),
                ("wasted", Value::Whole(c.wasted.into())),
                ("seed", seed),
            ],
        ),
        "res_again" => words.text("res_again", &[("seed", seed)]),
        "fix_never" | "fix_best" => fix_text(m, words).1,
        "best_first" => best_text(m.score(), best_before, words).1,
        other => panic!("{other} is not one of the six lines"),
    }
}

/// The size of a result line before the shrink to fit (`result_lines`).
fn result_size(key: &str) -> f64 {
    match key {
        "res_counts" => 18.0,
        "res_again" => 20.0,
        _ => 22.0,
    }
}

/// The six lines of one result scene: for each, the key, the earlier text, the text now, and
/// the box of each as drawn (the earlier one laid out as `result_items` lays out a line: shrunk
/// to fit, centred at x 640 on the same base line).
type SixLines = Vec<(&'static str, String, String, PixelBox, PixelBox)>;

fn six_lines(now: &[TextItem], m: &Match, best_before: Option<u32>, earlier: &Words, fm: &FontMetrics) -> SixLines {
    let mut out = Vec::new();
    for t in now.iter().filter(|t| CHANGED_KEYS.contains(&t.key)) {
        let text = earlier_line(t.key, m, best_before, earlier);
        let before = result_items(vec![(t.key, text.clone(), result_size(t.key), WHITE, t.baseline)], fm);
        out.push((t.key, text, t.text.clone(), pixel_box(before[0].bounds(fm)), pixel_box(t.bounds(fm))));
    }
    out
}

/// The lines of `lines` with a brace left in the earlier text or in the text now (a
/// placeholder left unfilled).
fn unfilled(file: &str, lines: &SixLines) -> Vec<String> {
    let brace = |s: &str| s.contains('{') || s.contains('}');
    let mut out = Vec::new();
    for (key, before, now, _, _) in lines {
        if brace(before) {
            out.push(format!("{file} {key} earlier: {before}"));
        }
        if brace(now) {
            out.push(format!("{file} {key} now: {now}"));
        }
    }
    out
}

/// A box in whole pixels, grown outwards to the pixels it touches: left, top, right, bottom
/// (right and bottom not included).
type PixelBox = (i64, i64, i64, i64);

fn pixel_box(b: (f64, f64, f64, f64)) -> PixelBox {
    (b.0.floor() as i64, b.1.floor() as i64, (b.0 + b.2).ceil() as i64, (b.1 + b.3).ceil() as i64)
}

/// The changed pixels of one picture: those inside one of the boxes, those per key, and
/// those outside every box with the first of them (x, y; rows from the top).
#[derive(Debug, PartialEq)]
struct ChangedPixels {
    inside: usize,
    per_key: Vec<(&'static str, usize)>,
    outside: usize,
    first_outside: Option<(i64, i64)>,
}

/// Count the pixels of two RGBA pictures of `width` pixels a row that differ in any channel,
/// inside and outside the boxes of the keys.
fn changed_pixels(now: &[u8], before: &[u8], width: u32, boxes: &[(&'static str, PixelBox)]) -> ChangedPixels {
    let inside_box = |b: &PixelBox, x: i64, y: i64| x >= b.0 && x < b.2 && y >= b.1 && y < b.3;
    let mut keys: Vec<&'static str> = Vec::new();
    for (k, _) in boxes {
        if !keys.contains(k) {
            keys.push(k);
        }
    }
    let mut c = ChangedPixels {
        inside: 0,
        per_key: keys.iter().map(|k| (*k, 0)).collect(),
        outside: 0,
        first_outside: None,
    };
    for (i, (a, b)) in now.chunks_exact(4).zip(before.chunks_exact(4)).enumerate() {
        if a == b {
            continue;
        }
        let (x, y) = ((i % width as usize) as i64, (i / width as usize) as i64);
        let mut hit = false;
        for (key, n) in c.per_key.iter_mut() {
            if boxes.iter().any(|(k, b)| k == key && inside_box(b, x, y)) {
                *n += 1;
                hit = true;
            }
        }
        if hit {
            c.inside += 1;
        } else {
            c.outside += 1;
            c.first_outside.get_or_insert((x, y));
        }
    }
    c
}

/// The exact comparison of G29 check 8: every picture written against the one of the same name
/// in `earlier`, both read from disk, with the boxes of the six changed lines in that scene
/// (with the earlier words and with the words of this build). One summary line per picture.
/// Returns the count of pictures with a changed pixel outside the boxes (a missing picture or
/// another size counts).
fn line_compare_lines(
    dir: &std::path::Path,
    earlier: &std::path::Path,
    files: &[(String, Vec<(&'static str, PixelBox)>)],
    summary: &mut String,
) -> usize {
    let mut bad = 0;
    let mut changed = 0;
    for (file, boxes) in files {
        let read = |d: &std::path::Path| {
            std::fs::read(d.join(file))
                .ok()
                .and_then(|b| Image::from_file_with_format(&b, None).ok())
        };
        let (Some(now), Some(before)) = (read(dir), read(earlier)) else {
            bad += 1;
            writeln!(summary, "lines {file}: NOT READ (now or earlier)").unwrap();
            continue;
        };
        if (now.width, now.height) != (before.width, before.height) {
            bad += 1;
            writeln!(summary, "lines {file}: OTHER SIZE").unwrap();
            continue;
        }
        let c = changed_pixels(&now.bytes, &before.bytes, u32::from(now.width), boxes);
        if c.inside + c.outside == 0 {
            writeln!(summary, "lines {file}: no pixel changed").unwrap();
            continue;
        }
        changed += 1;
        if c.outside > 0 {
            bad += 1;
        }
        let lines: Vec<String> = c.per_key.iter().filter(|(_, n)| *n > 0).map(|(k, n)| format!("{k} {n}")).collect();
        writeln!(
            summary,
            "lines {file}: {} changed pixels inside the boxes of the six lines ({}); {} outside{}",
            c.inside,
            lines.join(", "),
            c.outside,
            match c.first_outside {
                Some((x, y)) => format!(", the first at x {x} y {y} (OUTSIDE)"),
                None => String::new(),
            }
        )
        .unwrap();
    }
    writeln!(
        summary,
        "exact compare with the earlier pictures: {} pictures, {changed} changed, {bad} with a changed pixel outside the boxes of the six lines",
        files.len()
    )
    .unwrap();
    bad
}

/// Compare every picture written with the one of the same name in `earlier`, both read from
/// disk: one summary line per picture with the largest difference of a red, green or blue
/// channel and the count of pixels that differ by more than `PIXEL_LIMIT` in one of them.
/// Returns the count of pictures above the limits (a missing picture or another size counts).
fn compare_lines(dir: &std::path::Path, earlier: &std::path::Path, files: &[String], summary: &mut String) -> usize {
    let mut above = 0;
    for file in files {
        let read = |d: &std::path::Path| {
            std::fs::read(d.join(file))
                .ok()
                .and_then(|b| Image::from_file_with_format(&b, None).ok())
        };
        let (Some(now), Some(before)) = (read(dir), read(earlier)) else {
            above += 1;
            writeln!(summary, "compare {file}: NOT READ (now or earlier)").unwrap();
            continue;
        };
        if (now.width, now.height) != (before.width, before.height) {
            above += 1;
            writeln!(
                summary,
                "compare {file}: OTHER SIZE {} x {} against {} x {}",
                now.width, now.height, before.width, before.height
            )
            .unwrap();
            continue;
        }
        let mut largest = 0u8;
        let mut pixels = 0usize;
        for (a, b) in now.bytes.chunks_exact(4).zip(before.bytes.chunks_exact(4)) {
            let d = (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0);
            largest = largest.max(d);
            if d > PIXEL_LIMIT {
                pixels += 1;
            }
        }
        let ok = largest <= CHANNEL_LIMIT && pixels <= PIXELS_ABOVE_LIMIT;
        if !ok {
            above += 1;
        }
        writeln!(
            summary,
            "compare {file}: largest channel difference {largest}, pixels above {PIXEL_LIMIT}: {pixels} ({})",
            if ok { "within the limits" } else { "ABOVE THE LIMITS" }
        )
        .unwrap();
    }
    writeln!(
        summary,
        "compare with the earlier pictures: {} pictures, {above} above the limits (largest channel difference at most {CHANNEL_LIMIT}, at most {PIXELS_ABOVE_LIMIT} pixels above {PIXEL_LIMIT})",
        files.len()
    )
    .unwrap();
    above
}

/// Every key of both word files at every size the game draws it (placeholders filled with
/// the values of the fit check), the result lines at their shrunk sizes, and the numbers.
fn every_word(fm: &FontMetrics) -> Vec<TextItem> {
    let mut values = fit_values();
    // Placeholders of keys that later steps draw: filled with digits, as the glyph check of
    // section 3 fills every placeholder.
    values.extend([
        ("name", Value::Text("0123456789")),
        ("rank", Value::Whole(99)),
        ("score", Value::Whole(9999)),
    ]);
    let mut items = Vec::new();
    for file in [ENGLISH, KOREAN] {
        let w = Words::parse(file).expect("word file parses");
        let mut y = 40.0;
        for key in KEYS {
            let text = w.text(key, &values);
            let mut sizes: Vec<f64> = key_sizes(key).to_vec();
            if sizes.is_empty() {
                // Not drawn in this step; drawn here once anyway.
                sizes.push(24.0);
            }
            for size in sizes {
                items.push(TextItem {
                    key,
                    text: text.clone(),
                    size: gold_keeper::font::fit_size(fm, &text, size, RESULT_MAX_WIDTH),
                    colour: WHITE,
                    x: 20.0,
                    baseline: y,
                    align: Align::Left,
                });
                y = if y > 680.0 { 40.0 } else { y + 16.0 };
            }
        }
        let lines = vec![
            ("res_title", w.text("res_title", &[]), 26.0, WHITE, 150.0),
            ("score", "9999".to_string(), 144.0, WHITE, 262.0),
            ("fix_never", w.text("fix_never", &values), 22.0, WHITE, 304.0),
        ];
        items.extend(result_items(lines, fm));
    }
    // Numbers: score (and its grown size), time, carried gold as it shrinks in flight.
    for (text, size) in [
        ("0123456789", 56.0),
        ("0123456789", 69.44),
        ("0:45", 22.0),
        ("0:09", 34.0),
        ("+9999", 60.0),
        ("+9999", 45.0),
        ("+9999", 30.0),
    ] {
        items.push(TextItem {
            key: "number",
            text: text.to_string(),
            size,
            colour: WHITE,
            x: 600.0,
            baseline: 300.0,
            align: Align::Left,
        });
    }
    items
}

fn inside(b: (f64, f64, f64, f64)) -> bool {
    b.0 >= 0.0 && b.1 >= 0.0 && b.0 + b.2 <= SCREEN_W && b.1 + b.3 <= SCREEN_H
}

/// Whether two boxes share an area (touching edges do not count).
fn overlap(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// The result lines with the longest values of the G5 fit check, shrunk to fit as drawn.
fn fit_result_lines(words: &Words, fm: &FontMetrics) -> Vec<TextItem> {
    let values = fit_values();
    let mut lines = vec![
        ("res_title", words.text("res_title", &[]), 26.0, gold_keeper::screens::RES_TITLE_BASELINE),
        ("score", "9999".to_string(), 144.0, 262.0),
    ];
    for key in ["fix_expired", "fix_late", "fix_never", "fix_wasted", "fix_zero", "fix_best"] {
        lines.push((key, words.text(key, &values), 22.0, 304.0));
    }
    for key in ["best_first", "best_new", "best_same", "best_below"] {
        lines.push((key, words.text(key, &values), 22.0, 334.0));
    }
    lines.push(("res_counts", words.text("res_counts", &values), 18.0, 362.0));
    for key in ["res_again", "res_enter_name"] {
        lines.push((key, words.text(key, &values), 20.0, 394.0));
    }
    result_items(lines.into_iter().map(|(k, t, s, y)| (k, t, s, WHITE, y)).collect(), fm)
}

#[macroquad::main(conf)]
async fn main() {
    // The window place comes first, before the pictures of the game are loaded.
    let (args, exact_earlier) = split_args(std::env::args().collect());
    let asked = place::asked_place(&args, 2);
    let moved = match asked {
        Some((left, top)) => place::move_to(left, top),
        None => false,
    };
    let frame_after_move = place::frame_line("after the move", asked);
    let dir = PathBuf::from(args.get(1).filter(|d| !d.is_empty()).expect("give the output folder"));
    std::fs::create_dir_all(&dir).expect("output folder");

    let mut summary = String::new();
    let language = if cfg!(feature = "korean") { "Korean" } else { "English" };
    writeln!(summary, "word set: {language}").unwrap();
    match asked {
        Some(_) if moved => writeln!(summary, "window place asked: moved").unwrap(),
        Some(_) => writeln!(summary, "window place asked: NOT moved (no window found)").unwrap(),
        None => writeln!(summary, "window place: not asked").unwrap(),
    }
    writeln!(summary, "{frame_after_move}").unwrap();

    // Check 3: the font is loaded and every step baked; then every key of both files at
    // every size; the glyph texture must not grow or be rebuilt.
    let fm = FontMetrics::built_in();
    let first = texture_probe();
    let loading = get_time();
    let text = Text::load();
    let loading = get_time() - loading;
    let before = texture_probe();
    // One texture per glyph sheet, made once while loading.
    writeln!(
        summary,
        "font loading: {:.2} s; {} textures made for {} glyph sheets of {} steps",
        loading,
        before - first - 1,
        text.sheets().layout().sheets().len(),
        gold_keeper::render::bake_plan().len()
    )
    .unwrap();
    glyph_sheet_lines(&text, "after loading", &mut summary);
    let words_all = every_word(&fm);
    clear_background(BLACK);
    gold_keeper::render::set_virtual_screen();
    for t in &words_all {
        text.draw(&fm, t);
    }
    next_frame().await;
    let after = texture_probe();
    writeln!(
        summary,
        "texture check: {} glyphs baked; {} texts drawn; probe ids {before} -> {after} ({}); glyphs drawn that were not baked: {} {:?}",
        text.baked(),
        words_all.len(),
        if after == before + 1 { "no texture made between them" } else { "TEXTURE MADE" },
        text.misses(),
        text.missed()
    )
    .unwrap();

    let words = Words::active();
    // The words of the build that made the earlier pictures, for the exact comparison.
    let (earlier, earlier_words_file) = earlier_folder(&args);
    let earlier_words = earlier_words_file.map(|p| {
        let file = std::fs::read_to_string(&p).expect("the earlier word file");
        Words::parse(&file).expect("the earlier word file parses")
    });
    let art = Art::load();
    let mut scenes = picture_scenes(&art.stage);
    // G11 check 7: the preview, the start box and a result screen again, with the GAMES button.
    let shown_on = |g: &gold_keeper::screens::Game| matches!(g.real().phase(), Phase::Ready | Phase::Over);
    let mut games = Vec::new();
    for (label, preview, phase) in [("games_preview", true, Phase::Ready), ("games_start_box", false, Phase::Ready), ("games_result", false, Phase::Over)] {
        if let Some((_, g)) = scenes.iter().find(|(_, g)| g.real().phase() == phase && (phase == Phase::Over || g.preview().is_some() == preview)) {
            games.push((label.to_string(), g.clone()));
        }
    }
    writeln!(summary, "GAMES button scenes: {} of 3", games.len()).unwrap();
    scenes.extend(games);
    let button = games_button(&words);
    let mut covered = Vec::new();
    let mut result_left = f64::MAX;
    for (name, g) in scenes.iter().filter(|(_, g)| shown_on(g)) {
        let f = frame(g, &art.stage, &words, &fm);
        for t in f.all_texts() {
            let b = t.bounds(&fm);
            if overlap(b, BUTTON) {
                covered.push(format!("{name} {} {:?}", t.key, b));
            }
        }
        if g.real().phase() == Phase::Over {
            for t in &f.texts {
                result_left = result_left.min(t.bounds(&fm).0);
            }
        }
    }
    for t in fit_result_lines(&words, &fm) {
        let b = t.bounds(&fm);
        result_left = result_left.min(b.0);
        if overlap(b, BUTTON) {
            covered.push(format!("fit values {} {:?}", t.key, b));
        }
    }
    writeln!(
        summary,
        "GAMES button {BUTTON:?}: texts whose box it covers in the preview, start box and result scenes and the result lines with the fit values: {}",
        covered.len()
    )
    .unwrap();
    for c in &covered {
        writeln!(summary, "TEXT UNDER THE GAMES BUTTON: {c}").unwrap();
    }
    writeln!(
        summary,
        "known touch: the result box starts at x {} and lies {} px under the button (to x {}); the leftmost result line starts at x {:.1}",
        RESULT_BOX.0,
        BUTTON.0 + BUTTON.2 - RESULT_BOX.0,
        BUTTON.0 + BUTTON.2,
        result_left
    )
    .unwrap();
    let mut boxes_inside = true;
    for (name, g) in &scenes {
        let f = frame(g, &art.stage, &words, &fm);
        for t in f.all_texts() {
            let b = t.bounds(&fm);
            if !inside(b) {
                boxes_inside = false;
                writeln!(summary, "TEXT OUTSIDE 1280x720: {name} {} {:?}", t.key, b).unwrap();
            }
        }
    }
    writeln!(summary, "text boxes inside 1280x720 in every scene: {boxes_inside}").unwrap();

    direction_check(&dir, &mut summary).await;
    // Every PNG written, for the comparison with earlier pictures.
    let mut written: Vec<String> = DIRECTION_FILES.iter().map(|f| f.to_string()).collect();
    // With each of them, the boxes of the six changed lines in its scene (none in the direction
    // pictures).
    let mut line_boxes: Vec<(String, Vec<(&'static str, PixelBox)>)> =
        DIRECTION_FILES.iter().map(|f| (f.to_string(), Vec::new())).collect();
    // Lines of the six with a placeholder left unfilled, earlier or now.
    let mut unfilled_lines: Vec<String> = Vec::new();

    // The art and the scenes are ready; from here on only screen captures make textures
    // (one each).
    let mid = texture_probe();
    let start = get_time();
    let mut warm = 0;
    let mut next = 0;
    let mut empty = 0;
    let mut lowest_written = 255u8;
    // G34: the captures made besides one per scene; the pictures drawn with the panels put back;
    // the result screens at which the panel check fails; the scene for the scout check.
    let mut extra = 0u64;
    let mut put_back: HashMap<String, Vec<u8>> = HashMap::new();
    let mut panel_failed = 0;
    let boxes = panel_boxes();
    let mut scout_scene: Option<(String, Vec<u8>, (usize, usize))> = None;
    while next < scenes.len() && get_time() - start < TIME_LIMIT {
        let (name, g) = &scenes[next];
        let f = frame(g, &art.stage, &words, &fm);
        draw_frame(&art, &text, &fm, &f);
        if name.starts_with("games_") {
            draw_games_button(&text, &fm, &button);
        }
        // A few frames first, so the window is on screen before the first capture.
        if warm < 20 {
            warm += 1;
        } else {
            // The capture comes bottom row first (the GL order); `export_png` turns it over
            // once, so the file is the right way round.
            let mut img = get_screen_data();
            check_capture_size(&img, name, &summary);
            // G6 section 10.4: every alpha 255, red, green and blue as read.
            let read_alpha = lowest_alpha(&img.bytes);
            set_opaque(&mut img.bytes);
            let written_alpha = lowest_alpha(&img.bytes);
            lowest_written = lowest_written.min(written_alpha);
            let colours = distinct_colours(&img, 100_000);
            if colours <= 1 {
                empty += 1;
            }
            let file = format!("{:02}_{name}.png", next + 1);
            img.export_png(dir.join(&file).to_str().expect("path"));
            written.push(file.clone());
            let (w, h) = (u32::from(img.width), u32::from(img.height));
            let mut now = img.bytes.clone();
            flip_rows(&mut now, w as usize, h as usize);
            if g.real().phase() == Phase::Over {
                // G34 2.3 (r): the same moment with the panels left out and with them drawn.
                let button_here = name.starts_with("games_").then_some(&button);
                let mut left_out = f.clone();
                left_out.panels = false;
                left_out.panel_texts.retain(|t| !PANEL_KEYS.contains(&t.key));
                let mut drawn = f.clone();
                drawn.panels = true;
                drawn.panel_texts = panel_texts(&f.view, f.show_time, &art.stage, &words, &fm).0;
                let without = capture(&art, &text, &fm, &left_out, button_here);
                let with = capture(&art, &text, &fm, &drawn, button_here);
                extra += 2;
                // The screen is 1280 x 720 (`check_capture_size`); every picture must be that.
                let (sw, sh) = (SCREEN_W as u32, SCREEN_H as u32);
                match (panel_pixels(&now, &without, sw, sh, &boxes), panel_pixels(&now, &with, sw, sh, &boxes)) {
                    (Ok((compared, differ_without)), Ok((compared_with, differ_with))) => {
                        let ok = differ_without == 0 && differ_with > 0 && compared == compared_with;
                        if !ok {
                            panel_failed += 1;
                        }
                        writeln!(
                            summary,
                            "panels {file}: {compared} pixels where the panels would be; differ from the picture with them left out: {differ_without}; from the picture with them drawn: {differ_with} ({})",
                            if ok { "ok" } else { "FAILED" }
                        )
                        .unwrap();
                    }
                    (a, b) => {
                        panel_failed += 1;
                        writeln!(summary, "panels {file}: FAILED: {:?} {:?}", a.err(), b.err()).unwrap();
                    }
                }
                put_back.insert(file.clone(), with);
            } else if scout_scene.is_none() {
                if let Some(s) = &f.view.scout {
                    let (x, y, cw, ch) = cell_dest(&art.stage.rig, s, f.view.cam, f.view.zoom);
                    let at = ((x + cw / 2.0) as usize, (y + ch / 2.0) as usize);
                    if at.0 < w as usize && at.1 < h as usize {
                        scout_scene = Some((file.clone(), now.clone(), at));
                    }
                }
            }
            if let Some(old) = &earlier_words {
                // The six lines of a result scene, as drawn before and now, with their boxes.
                let lines = if g.real().phase() == Phase::Over {
                    six_lines(&f.texts, g.real(), g.best_before(), old, &fm)
                } else {
                    Vec::new()
                };
                let mut boxes = Vec::new();
                for (key, before, now, b_before, b_now) in &lines {
                    boxes.push((*key, *b_before));
                    boxes.push((*key, *b_now));
                    writeln!(summary, "six lines {file} {key}: earlier \"{before}\"; now \"{now}\"").unwrap();
                }
                unfilled_lines.extend(unfilled(&file, &lines));
                line_boxes.push((file.clone(), boxes));
            }
            let words_line: Vec<&str> = f.texts.iter().map(|t| t.key).collect();
            writeln!(
                summary,
                "{file} phase={:?} clock={} size={}x{} lowest alpha read={read_alpha} written={written_alpha} colours={} {} words={words_line:?}",
                g.real().phase(),
                g.real().clock(),
                img.width,
                img.height,
                colours,
                if colours > 1 { "non-empty" } else { "EMPTY" }
            )
            .unwrap();
            next += 1;
        }
        next_frame().await;
    }
    let end = texture_probe();
    let expected = mid + next as u64 + extra + 1;
    writeln!(
        summary,
        "texture check over all scenes: probe ids {mid} -> {end}, {next} screen captures and {extra} more for the panel check ({}); glyphs drawn that were not baked: {} {:?}",
        if end == expected { "no other texture made" } else { "TEXTURE MADE" },
        text.misses(),
        text.missed()
    )
    .unwrap();
    writeln!(
        summary,
        "pictures {}/{}; empty {empty}; lowest alpha written over all PNGs {lowest_written}; seconds {:.1}",
        next,
        scenes.len(),
        get_time() - start
    )
    .unwrap();
    glyph_sheet_lines(&text, "after all scenes", &mut summary);
    writeln!(summary, "{}", place::frame_line("at the end", asked)).unwrap();
    let above = match earlier {
        Some(earlier) if earlier_words.is_some() => line_compare_lines(&dir, &earlier, &line_boxes, &mut summary),
        Some(earlier) => compare_lines(&dir, &earlier, &written, &mut summary),
        None => {
            writeln!(summary, "compare with earlier pictures: not asked").unwrap();
            0
        }
    };
    writeln!(summary, "panel check of G34 2.3: {} result screens, {panel_failed} failed", put_back.len()).unwrap();
    // G34 check 2 (j): the check can fail: one pixel put into the middle of the scout is found.
    let scout_found = match &scout_scene {
        Some((file, now, (x, y))) => {
            let mut planted = now.clone();
            let i = (y * SCREEN_W as usize + x) * 4;
            for c in 0..3 {
                planted[i + c] = 255 - planted[i + c];
            }
            match explain(&planted, now, None, SCREEN_W as u32, SCREEN_H as u32) {
                Ok(e) => {
                    let found = e.changed == 1 && e.unexplained == 1 && e.first == Some((*x, *y));
                    writeln!(
                        summary,
                        "scout check: one pixel put into the middle of the scout in {file} at x {x}, y {y}: {} changed, {} unexplained, first at {:?} ({})",
                        e.changed,
                        e.unexplained,
                        e.first,
                        if found { "found" } else { "NOT FOUND" }
                    )
                    .unwrap();
                    found
                }
                Err(why) => {
                    writeln!(summary, "scout check: FAILED: {why}").unwrap();
                    false
                }
            }
        }
        None => {
            writeln!(summary, "scout check: NO SCENE WITH THE SCOUT").unwrap();
            false
        }
    };
    let unexplained = match &exact_earlier {
        Some(folder) => explain_lines(&dir, folder, &written, &put_back, &mut summary),
        None => {
            writeln!(summary, "exact comparison of G34 check 2: not asked").unwrap();
            0
        }
    };
    if earlier_words.is_some() {
        writeln!(summary, "six lines with a placeholder left unfilled, earlier or now: {}", unfilled_lines.len()).unwrap();
        for u in &unfilled_lines {
            writeln!(summary, "UNFILLED: {u}").unwrap();
        }
    }
    std::fs::write(dir.join("summary.txt"), &summary).expect("summary");
    print!("{summary}");
    if !unfilled_lines.is_empty() {
        eprintln!("{} of the six lines with a placeholder left unfilled", unfilled_lines.len());
        std::process::exit(1);
    }
    if above > 0 {
        eprintln!("{above} pictures above the limits of the comparison");
        std::process::exit(1);
    }
    if !covered.is_empty() {
        eprintln!("{} texts under the GAMES button", covered.len());
        std::process::exit(1);
    }
    if panel_failed > 0 || put_back.is_empty() || !scout_found || unexplained > 0 {
        eprintln!("G34: panel check failed at {panel_failed} result screens; scout check found: {scout_found}; {unexplained} pictures with an unexplained pixel");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G34 check 2 (j): of two 4 x 2 pictures that differ in two pixels, nothing put back
    /// leaves both unexplained; a put-back picture equal to the earlier one explains both; a
    /// put-back picture that differs from the earlier one in one more pixel leaves that pixel.
    #[test]
    fn exact_compare_explains_only_what_is_put_back() {
        let earlier = vec![10u8; 4 * 4 * 2];
        let mut now = earlier.clone();
        now[4 * 1] = 11;
        now[4 * 6 + 2] = 0;
        assert_eq!(explain(&now, &earlier, None, 4, 2), Ok(Explained { changed: 2, unexplained: 2, first: Some((1, 0)) }));
        assert_eq!(explain(&now, &earlier, Some(&earlier), 4, 2), Ok(Explained { changed: 2, unexplained: 0, first: None }));
        let mut back = earlier.clone();
        back[4 * 7 + 3] = 9;
        assert_eq!(explain(&now, &earlier, Some(&back), 4, 2), Ok(Explained { changed: 2, unexplained: 1, first: Some((3, 1)) }));
        assert_eq!(explain(&earlier, &earlier, None, 4, 2), Ok(Explained { changed: 0, unexplained: 0, first: None }));
    }

    /// G34 (correction at the middle stop): `explain` fails when any picture it takes is empty,
    /// short or longer, each in turn: the one now, the earlier one and the one put back.
    #[test]
    fn exact_compare_fails_on_an_empty_or_short_picture() {
        let full = vec![10u8; 4 * 4 * 2];
        for bad in [Vec::new(), vec![10u8; 4 * 4 * 2 - 4], vec![10u8; 4 * 4 * 2 - 1], vec![10u8; 4 * 4 * 2 + 4]] {
            assert!(explain(&bad, &full, None, 4, 2).is_err(), "now of {} bytes", bad.len());
            assert!(explain(&full, &bad, None, 4, 2).is_err(), "earlier of {} bytes", bad.len());
            assert!(explain(&full, &full, Some(&bad), 4, 2).is_err(), "put back of {} bytes", bad.len());
            assert!(explain(&bad, &bad, Some(&bad), 4, 2).is_err(), "all of {} bytes", bad.len());
        }
    }

    /// G34 (correction at the middle stop): `panel_pixels` fails when either picture is empty,
    /// short or longer, and when no pixel lies in the boxes; with full pictures it counts.
    #[test]
    fn panel_comparison_fails_on_an_empty_or_short_picture_or_no_pixel() {
        let full = vec![10u8; 4 * 4 * 2];
        let mut other = full.clone();
        other[4 * 5] = 0;
        let boxes = [(0, 0, 4, 2)];
        assert_eq!(panel_pixels(&full, &other, 4, 2, &boxes), Ok((8, 1)));
        for bad in [Vec::new(), vec![10u8; 4 * 4 * 2 - 4], vec![10u8; 4 * 4 * 2 + 4]] {
            assert!(panel_pixels(&bad, &full, 4, 2, &boxes).is_err(), "now of {} bytes", bad.len());
            assert!(panel_pixels(&full, &bad, 4, 2, &boxes).is_err(), "other of {} bytes", bad.len());
        }
        assert!(panel_pixels(&full, &other, 4, 2, &[]).is_err(), "no box");
        assert!(panel_pixels(&full, &other, 4, 2, &[(10, 10, 20, 20)]).is_err(), "a box off the picture");
    }

    /// `--earlier <folder>` is taken out of the arguments, so the other forms read as before.
    #[test]
    fn the_earlier_option_leaves_the_other_arguments() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let (rest, folder) = split_args(args(&["p", "out", "-1280", "600", "--earlier", "old"]));
        assert_eq!((rest, folder), (args(&["p", "out", "-1280", "600"]), Some(PathBuf::from("old"))));
        assert_eq!(earlier_folder(&args(&["p", "out", "-1280", "600"])), (None, None));
        let (rest, folder) = split_args(args(&["p", "out", "old"]));
        assert_eq!((rest.len(), folder), (3, None));
    }

    /// G29 check 8 can fail: of two 10 x 8 pictures that differ in one pixel inside a line box
    /// and one pixel outside it, the first counts inside and the second outside.
    #[test]
    fn exact_compare_counts_a_pixel_outside_the_boxes() {
        let (w, h) = (10u32, 8u32);
        let before = vec![0u8; (w * h * 4) as usize];
        let set = |img: &mut Vec<u8>, x: u32, y: u32| img[((y * w + x) * 4) as usize] = 255;
        // The box of a line drawn from x 2.3 to 5.5 and y 1.5 to 3.2: pixels 2..6 and 1..4.
        let boxes = [("fix_late", pixel_box((2.3, 1.5, 3.2, 1.7)))];
        assert_eq!(boxes[0].1, (2, 1, 6, 4));
        assert_eq!(
            changed_pixels(&before, &before, w, &boxes),
            ChangedPixels { inside: 0, per_key: vec![("fix_late", 0)], outside: 0, first_outside: None }
        );
        let mut now = before.clone();
        set(&mut now, 5, 3);
        assert_eq!(
            changed_pixels(&now, &before, w, &boxes),
            ChangedPixels { inside: 1, per_key: vec![("fix_late", 1)], outside: 0, first_outside: None }
        );
        set(&mut now, 6, 3);
        let c = changed_pixels(&now, &before, w, &boxes);
        assert_eq!(
            c,
            ChangedPixels { inside: 1, per_key: vec![("fix_late", 1)], outside: 1, first_outside: Some((6, 3)) }
        );
        // Only the alpha differs: still a changed pixel.
        let mut alpha = before.clone();
        alpha[((7 * w + 9) * 4 + 3) as usize] = 1;
        assert_eq!(changed_pixels(&alpha, &before, w, &boxes).first_outside, Some((9, 7)));
        println!("check8 demo: a pixel at (5, 3) in the box counts inside, one at (6, 3) next to it counts outside: {c:?}");
    }

    /// Three earlier English lines (part 33), as the word file of that build had them.
    const EARLIER_EN: &str = "key\ttext\n\
        fix_late\tBiggest loss: sortie {sortie}, {gold} gold. You pressed BANK {secs}s after the warning.\n\
        res_counts\tsorties {sorties}  kept {kept}  lost {lost}  wasted presses {wasted}   seed {seed}\n\
        res_again\tSPACE or tap: same seed ({seed}) again\n";

    /// The earlier lines get the numbers of the earlier build: on the match of
    /// 15_result_late, the seconds after the warning and the seed.
    #[test]
    fn earlier_lines_get_the_numbers_of_the_earlier_build() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../materials/gold-keeper/art");
        let stage = gold_keeper::view::Stage::new(gold_keeper::sheet::Rig::load(&dir).unwrap());
        let scenes = picture_scenes(&stage);
        let (_, g) = scenes.iter().find(|(n, _)| n == "result_late").expect("the scene result_late");
        let m = g.real();
        let w = Words::parse(EARLIER_EN).unwrap();
        let lines: Vec<String> =
            ["fix_late", "res_counts", "res_again"].iter().map(|k| earlier_line(k, m, g.best_before(), &w)).collect();
        assert_eq!(
            lines,
            [
                "Biggest loss: sortie 1, 63 gold. You pressed BANK 2.2s after the warning.",
                "sorties 6  kept 4  lost 1  wasted presses 0   seed 1207",
                "SPACE or tap: same seed (1207) again",
            ]
        );
        println!("earlier lines of 15_result_late: {lines:?}");
    }

    /// A placeholder left unfilled in an earlier line or in a line now is found, so the
    /// program ends with exit code 1.
    #[test]
    fn a_placeholder_left_unfilled_makes_the_check_fail() {
        let w = Words::parse(EARLIER_EN).unwrap();
        let b = (0, 0, 1, 1);
        let filled = w.text("res_again", &[("seed", Value::Whole(1207))]);
        let left = w.text("res_again", &[]);
        assert_eq!(left, "SPACE or tap: same seed ({seed}) again");
        let good: SixLines = vec![("res_again", filled.clone(), "SPACE or tap: same match again".into(), b, b)];
        assert!(unfilled("15_result_late.png", &good).is_empty());
        let bad_before: SixLines = vec![("res_again", left.clone(), "SPACE or tap: same match again".into(), b, b)];
        assert_eq!(
            unfilled("15_result_late.png", &bad_before),
            ["15_result_late.png res_again earlier: SPACE or tap: same seed ({seed}) again"]
        );
        let bad_now: SixLines = vec![("fix_late", "a".into(), "Hunter {secs}s away".into(), b, b)];
        assert_eq!(unfilled("15_result_late.png", &bad_now).len(), 1);
        println!("unfilled demo: {:?}", unfilled("15_result_late.png", &bad_before));
    }
}
