//! Picture check of the screens (G5 checks 3, 7 and 11). Runs to its end without a hand on
//! it: one window without sound opens for a short time, checks that drawing every word does
//! not grow or rebuild the glyph texture, draws the named scenes in the word set of this
//! build, writes one PNG per scene into the folder given as the first argument (outside the
//! repository), and closes by itself.
//!
//! `cargo run --release -p gold_keeper --bin gold_keeper_pics [--features korean] -- <out-folder> [<left> <top>]`
//!
//! The two optional numbers place the window: its left and top in points, counted from the
//! top left corner of the main screen with y downwards (negative numbers are allowed). On
//! macOS the window is moved before anything else happens, and the frame read back from the
//! window goes into `summary.txt`. Without the two numbers the window stays where it opens.

use std::fmt::Write as _;
use std::path::PathBuf;

use gold_keeper::font::{Align, FontMetrics};
use gold_keeper::render::{distinct_colours, draw_frame, flip_rows, texture_probe, Art, Text};
use gold_keeper::screens::{
    fit_values, frame, key_sizes, picture_scenes, result_items, TextItem, RESULT_MAX_WIDTH, WHITE,
};
use gold_keeper::view::{SCREEN_H, SCREEN_W};
use gold_keeper::words::{Value, Words, ENGLISH, KEYS, KOREAN};
use macroquad::prelude::*;

/// The program gives up and closes after this many seconds.
const TIME_LIMIT: f64 = 50.0;

fn conf() -> Conf {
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

#[macroquad::main(conf)]
async fn main() {
    // The window place comes first, before the pictures of the game are loaded.
    let asked = asked_place();
    let moved = match asked {
        Some((left, top)) => place::move_to(left, top),
        None => false,
    };
    let frame_after_move = frame_line("after the move", asked, place::frame());
    let dir = PathBuf::from(std::env::args().nth(1).expect("give the output folder"));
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
    let text = Text::load();
    let before = texture_probe();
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
    let scenes = picture_scenes(&art.stage);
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

    // The art and the scenes are ready; from here on only screen captures make textures
    // (one each).
    let mid = texture_probe();
    let start = get_time();
    let mut warm = 0;
    let mut next = 0;
    let mut empty = 0;
    while next < scenes.len() && get_time() - start < TIME_LIMIT {
        let (name, g) = &scenes[next];
        let f = frame(g, &art.stage, &words, &fm);
        draw_frame(&art, &text, &fm, &f);
        // A few frames first, so the window is on screen before the first capture.
        if warm < 20 {
            warm += 1;
        } else {
            let mut img = get_screen_data();
            let (w, h) = (img.width as usize, img.height as usize);
            flip_rows(&mut img.bytes, w, h);
            let colours = distinct_colours(&img, 100_000);
            if colours <= 1 {
                empty += 1;
            }
            let file = format!("{:02}_{name}.png", next + 1);
            img.export_png(dir.join(&file).to_str().expect("path"));
            let words_line: Vec<&str> = f.texts.iter().map(|t| t.key).collect();
            writeln!(
                summary,
                "{file} phase={:?} clock={} size={}x{} colours={} {} words={words_line:?}",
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
        "pictures {}/{}; empty {empty}; seconds {:.1}",
        next,
        scenes.len(),
        get_time() - start
    )
    .unwrap();
    writeln!(summary, "{}", frame_line("at the end", asked, place::frame())).unwrap();
    std::fs::write(dir.join("summary.txt"), &summary).expect("summary");
    print!("{summary}");
}
