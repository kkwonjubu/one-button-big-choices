//! Picture check of the screens (G5 checks 3, 7 and 11). Runs to its end without a hand on
//! it: one window without sound opens for a short time, checks that drawing every word does
//! not grow or rebuild the glyph texture, draws the named scenes in the word set of this
//! build, writes one PNG per scene into the folder given as the first argument (outside the
//! repository), and closes by itself.
//!
//! `cargo run --release -p gold_keeper --bin gold_keeper_pics [--features korean] -- <out-folder> [<left> <top>] [<earlier-folder>]`
//!
//! The two optional numbers place the window: its left and top in points, counted from the
//! top left corner of the main screen with y downwards (negative numbers are allowed). On
//! macOS the window is moved before anything else happens, and the frame read back from the
//! window goes into `summary.txt`. Without the two numbers the window stays where it opens.
//!
//! The optional folder at the end holds earlier pictures: every picture written is compared
//! with the one of the same name there, and the program ends with exit code 1 when one is
//! above the limits (`compare_lines`).

use std::fmt::Write as _;
use std::path::PathBuf;

use gold_keeper::font::{Align, FontMetrics};
use gold_keeper::render::{
    distinct_colours, draw_frame, draw_games_button, lowest_alpha, set_opaque, set_virtual_screen, texture_probe, Art, Text,
};
use gold_keeper::rules::Phase;
use gold_keeper::screens::{
    fit_values, frame, key_sizes, picture_scenes, result_items, TextItem, RESULT_BOX, RESULT_MAX_WIDTH, WHITE,
};
use gold_keeper::web::booth::{games_button, BUTTON};
use gold_keeper::view::{SCREEN_H, SCREEN_W};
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

/// A window place further than this from the one asked for is reported in the summary.
const PLACE_TOLERANCE: f64 = 40.0;

/// The optional window place of arguments 2 and 3: left and top in points, y downwards.
fn asked_place() -> Option<(f64, f64)> {
    let args: Vec<String> = std::env::args().collect();
    match (args.get(2), args.get(3)) {
        (Some(left), Some(top)) => Some((
            left.parse().expect("the left of the window is a number"),
            top.parse().expect("the top of the window is a number"),
        )),
        _ => None,
    }
}

/// Frame of the window as left, top (y downwards from the top of the main screen), width
/// and height in points.
type WindowFrame = (f64, f64, f64, f64);

#[cfg(target_os = "macos")]
mod place {
    use super::WindowFrame;
    use macroquad::miniquad::native::apple::frameworks::{
        class, msg_send, sel, sel_impl, NSPoint, NSRect, ObjcId,
    };

    /// The window of the miniquad view and the height of the first screen of
    /// `NSScreen screens`, from whose bottom AppKit counts y upwards.
    fn window_and_height() -> Option<(ObjcId, f64)> {
        let view = macroquad::miniquad::window::apple_view();
        if view.is_null() {
            return None;
        }
        // SAFETY: plain AppKit messages to live objects on the main thread.
        unsafe {
            let window: ObjcId = msg_send![view, window];
            let screens: ObjcId = msg_send![class!(NSScreen), screens];
            if window.is_null() || screens.is_null() {
                return None;
            }
            let count: usize = msg_send![screens, count];
            if count == 0 {
                return None;
            }
            let first: ObjcId = msg_send![screens, objectAtIndex: 0usize];
            let screen: NSRect = msg_send![first, frame];
            Some((window, screen.size.height))
        }
    }

    /// Puts the top left corner of the window at (left, top), y downwards.
    pub fn move_to(left: f64, top: f64) -> bool {
        let Some((window, height)) = window_and_height() else {
            return false;
        };
        let point = NSPoint {
            x: left,
            y: height - top,
        };
        // SAFETY: as above.
        unsafe {
            let () = msg_send![window, setFrameTopLeftPoint: point];
        }
        true
    }

    /// The frame of the window as it is now.
    pub fn frame() -> Option<WindowFrame> {
        let (window, height) = window_and_height()?;
        // SAFETY: as above.
        let f: NSRect = unsafe { msg_send![window, frame] };
        Some((
            f.origin.x,
            height - (f.origin.y + f.size.height),
            f.size.width,
            f.size.height,
        ))
    }
}

#[cfg(not(target_os = "macos"))]
mod place {
    use super::WindowFrame;

    pub fn move_to(_left: f64, _top: f64) -> bool {
        false
    }

    pub fn frame() -> Option<WindowFrame> {
        None
    }
}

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
/// folder (and after the window place, when that is given).
fn earlier_folder() -> Option<PathBuf> {
    let args: Vec<String> = std::env::args().collect();
    match args.len() {
        3 => Some(PathBuf::from(&args[2])),
        5 => Some(PathBuf::from(&args[4])),
        _ => None,
    }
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

/// One summary line for the window frame read back, with a clear note when it lies further
/// than the tolerance from the place asked for.
fn frame_line(when: &str, asked: Option<(f64, f64)>, frame: Option<WindowFrame>) -> String {
    let Some((x, y, w, h)) = frame else {
        return format!("window frame {when}: not readable on this system");
    };
    let mut line = format!("window frame {when}: left {x:.0} top {y:.0} size {w:.0}x{h:.0}");
    if let Some((left, top)) = asked {
        line.push_str(&format!(" (asked left {left:.0} top {top:.0})"));
        if (x - left).abs() > PLACE_TOLERANCE || (y - top).abs() > PLACE_TOLERANCE {
            line.push_str(&format!(
                "\nWINDOW NOT WHERE ASKED: left or top differs by more than {PLACE_TOLERANCE:.0} \
                 points; the pictures are made where the window is"
            ));
        }
    }
    line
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
    let asked = asked_place();
    let moved = match asked {
        Some((left, top)) => place::move_to(left, top),
        None => false,
    };
    let frame_after_move = frame_line("after the move", asked, place::frame());
    let dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .filter(|d| !d.is_empty())
            .expect("give the output folder"),
    );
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

    // The art and the scenes are ready; from here on only screen captures make textures
    // (one each).
    let mid = texture_probe();
    let start = get_time();
    let mut warm = 0;
    let mut next = 0;
    let mut empty = 0;
    let mut lowest_written = 255u8;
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
    let expected = mid + next as u64 + 1;
    writeln!(
        summary,
        "texture check over all scenes: probe ids {mid} -> {end}, {next} screen captures ({}); glyphs drawn that were not baked: {} {:?}",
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
    writeln!(summary, "{}", frame_line("at the end", asked, place::frame())).unwrap();
    let above = match earlier_folder() {
        Some(earlier) => compare_lines(&dir, &earlier, &written, &mut summary),
        None => {
            writeln!(summary, "compare with earlier pictures: not asked").unwrap();
            0
        }
    };
    std::fs::write(dir.join("summary.txt"), &summary).expect("summary");
    print!("{summary}");
    if above > 0 {
        eprintln!("{above} pictures above the limits of the comparison");
        std::process::exit(1);
    }
    if !covered.is_empty() {
        eprintln!("{} texts under the GAMES button", covered.len());
        std::process::exit(1);
    }
}
