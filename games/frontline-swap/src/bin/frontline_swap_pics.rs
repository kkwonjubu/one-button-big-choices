//! Picture check of the board (docs/spec/G8_frontline_swap_match_input.md, check 10). Runs to
//! its end without a hand on it: one window without sound opens for a short time, checks the
//! direction of the screen, draws the scenes of `board::picture_scenes`, writes one PNG per
//! scene and `summary.txt` into the folder given as the first argument (outside the
//! repository), and closes by itself.
//!
//! `cargo run --release -p frontline_swap --bin frontline_swap_pics -- <out-folder> [<left> <top>]`
//!
//! The two optional numbers place the window: its left and top in points, counted from the
//! top left corner of the main screen with y downwards (negative numbers are allowed). On
//! macOS the window is moved before anything else happens, and the frame read back from the
//! window goes into `summary.txt`. A failure ends the program with exit code 1 and the reason
//! in stderr, without a summary.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use frontline_swap::board::{board, outside, picture_scenes, View, SCREEN_H, SCREEN_W};
use frontline_swap::window::{draw_board, exit_on_panic, virtual_camera, Digits};
use frontline_swap::DEFAULT_SEED;
use macroquad::prelude::*;

/// The program gives up and closes after this many seconds.
const TIME_LIMIT: f64 = 50.0;
/// The largest side of a texture.
const TEXTURE_LIMIT: u32 = 4096;
/// A window place further than this from the one asked for is reported in the summary.
const PLACE_TOLERANCE: f64 = 40.0;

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

/// Frame of the window as left, top (y downwards from the top of the main screen), width and
/// height in points.
type WindowFrame = (f64, f64, f64, f64);

#[cfg(target_os = "macos")]
mod place {
    use super::WindowFrame;
    use macroquad::miniquad::native::apple::frameworks::{class, msg_send, sel, sel_impl, NSPoint, NSRect, ObjcId};

    /// The window of the miniquad view and the height of the first screen of `NSScreen
    /// screens`, from whose bottom AppKit counts y upwards.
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
        let point = NSPoint { x: left, y: height - top };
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
        Some((f.origin.x, height - (f.origin.y + f.size.height), f.size.width, f.size.height))
    }

    /// The window number of the window server (what `screencapture -l` takes).
    pub fn number() -> Option<i64> {
        let (window, _) = window_and_height()?;
        // SAFETY: as above.
        let n: i64 = unsafe { msg_send![window, windowNumber] };
        (n > 0).then_some(n)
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

    pub fn number() -> Option<i64> {
        None
    }
}

/// The picture of the live window that the system's `screencapture -x -o -l` takes (the real
/// screen, not the capture of the program).
const LIVE_FILE: &str = "00_direction_live_window.png";

/// Take the picture of the live window while the direction box is up, keeping the box on the
/// screen until `screencapture` ends (at most 10 s), then read it back: the window frame holds
/// a title bar above the 960 x 540 content, at the scale of its screen. One summary line says
/// whether the white box is at the top there too. A box that is not at the top ends the
/// program with exit code 1; a picture that cannot be taken is written down and the run goes on.
async fn live_window_picture(dir: &Path, summary: &mut String) {
    let Some(number) = place::number() else {
        writeln!(summary, "live window picture: no window number on this system; not taken").unwrap();
        return;
    };
    let path = dir.join(LIVE_FILE);
    let child = std::process::Command::new("/usr/sbin/screencapture")
        .args(["-x", "-o", "-l", &number.to_string()])
        .arg(&path)
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            writeln!(summary, "live window picture: screencapture did not start ({e}); not taken").unwrap();
            return;
        }
    };
    let start = get_time();
    let status = loop {
        set_default_camera();
        clear_background(BLACK);
        set_camera(&virtual_camera(screen_width(), screen_height()));
        draw_rectangle(20.0, 20.0, 60.0, 30.0, WHITE);
        next_frame().await;
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if get_time() - start < 10.0 => {}
            _ => {
                let _ = child.kill();
                break None;
            }
        }
    };
    set_default_camera();
    let read = std::fs::read(&path).ok().and_then(|b| Image::from_file_with_format(&b, None).ok());
    let (Some(status), Some(img)) = (status, read) else {
        writeln!(summary, "live window picture {LIVE_FILE} (window {number}): NOT TAKEN or not readable").unwrap();
        return;
    };
    let (w, h) = (f64::from(img.width), f64::from(img.height));
    let scale = w / SCREEN_W;
    let title = h - SCREEN_H * scale;
    let rgb = |x: f64, y: f64| {
        let (x, y) = ((x * scale) as u32, (title + y * scale) as u32);
        let i = ((y * u32::from(img.width) + x) * 4) as usize;
        [img.bytes[i], img.bytes[i + 1], img.bytes[i + 2]]
    };
    let (top, bottom) = (rgb(50.0, 35.0), rgb(50.0, 505.0));
    let white = top.iter().all(|&c| c >= 200);
    let black = bottom.iter().all(|&c| c <= 60);
    writeln!(
        summary,
        "live window picture {LIVE_FILE} (screencapture -x -o -l {number}, {status}): {} x {} px, scale {scale:.2}, title bar {title:.0} px; content pixel (50, 35) {top:?} {}, (50, 505) {bottom:?} {}; the white box is at the top: {}",
        img.width,
        img.height,
        if white { "white" } else { "NOT WHITE" },
        if black { "black" } else { "NOT BLACK" },
        if white && black { "yes" } else { "NO" }
    )
    .unwrap();
    if !(white && black) {
        eprint!("{summary}");
        eprintln!("the white box is not at the top of the live window picture");
        std::process::exit(1);
    }
}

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
        if virtual_screen {
            // The box stays up while the system takes its picture of the live window.
            live_window_picture(dir, summary).await;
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
/// the layout, or has a side above 4096.
fn texture_lines(digits: &Digits, when: &str, summary: &mut String) {
    let sheets = digits.sheets();
    let layout = sheets.layout();
    let mut failed = Vec::new();
    let mut largest = 0;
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
                "\nWINDOW NOT WHERE ASKED: left or top differs by more than {PLACE_TOLERANCE:.0} points; the pictures are made where the window is"
            ));
        }
    }
    line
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

#[macroquad::main(conf)]
async fn main() {
    // The window place comes first.
    let asked = asked_place();
    let moved = asked.is_some_and(|(left, top)| place::move_to(left, top));
    let frame_after_move = frame_line("after the move", asked, place::frame());
    let dir = PathBuf::from(std::env::args().nth(1).filter(|d| !d.is_empty()).expect("give the output folder"));
    std::fs::create_dir_all(&dir).expect("output folder");

    let mut summary = String::new();
    match asked {
        Some(_) if moved => writeln!(summary, "window place asked: moved").unwrap(),
        Some(_) => writeln!(summary, "window place asked: NOT moved (no window found)").unwrap(),
        None => writeln!(summary, "window place: not asked").unwrap(),
    }
    writeln!(summary, "{frame_after_move}").unwrap();

    // The digits: every size baked once while loading.
    let first = texture_probe();
    let loading = get_time();
    let mut digits = Digits::load();
    let loading = get_time() - loading;
    let after_loading = texture_probe();
    writeln!(
        summary,
        "digits loading: {loading:.2} s; {} textures made for {} glyph sheets of the steps {:?}",
        after_loading - first - 1,
        digits.sheets().layout().sheets().len(),
        frontline_swap::board::plan().iter().map(|(s, _)| *s).collect::<Vec<_>>()
    )
    .unwrap();
    texture_lines(&digits, "after loading", &mut summary);

    // The scenes and the check that every panel, column and number lies inside the screen.
    let scenes = picture_scenes(DEFAULT_SEED);
    let layout = digits.sheets().layout().clone();
    let mut all_inside = true;
    for (name, c) in &scenes {
        for (part, b) in outside(&layout, &board(View::of(c))) {
            all_inside = false;
            writeln!(summary, "OUTSIDE 960x540: {name} {part:?} {b:?}").unwrap();
        }
    }
    writeln!(summary, "panels, columns and numbers inside 960x540 in every scene: {all_inside}").unwrap();

    direction_check(&dir, &mut summary).await;

    let mid = texture_probe();
    let start = get_time();
    let mut warm = 0;
    let mut next = 0;
    let mut empty = 0;
    let mut lowest_written = 255u8;
    while next < scenes.len() && get_time() - start < TIME_LIMIT {
        let (name, c) = &scenes[next];
        draw_board(&board(View::of(c)), &mut digits);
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
            // The capture comes bottom row first (the GL order); `export_png` turns it over
            // once, so the file is the right way round.
            img.export_png(dir.join(&file).to_str().expect("path"));
            let (m, preview) = match c.preview() {
                Some(p) => (p.rules(), true),
                None => (c.real(), false),
            };
            writeln!(
                summary,
                "{file} {} phase={:?} clock={} front={} hp={}:{} down={}:{} crossing={} mm={} size={}x{} lowest alpha read={read_alpha} written={written_alpha} colours={colours} {}",
                if preview { "preview" } else { "real" },
                m.phase(),
                m.clock(),
                m.front().name(),
                m.hp(frontline_swap::Unit::Big),
                m.hp(frontline_swap::Unit::Small),
                m.down_time(frontline_swap::Unit::Big),
                m.down_time(frontline_swap::Unit::Small),
                m.crossing(),
                m.distance(),
                img.width,
                img.height,
                if colours > 1 { "non-empty" } else { "EMPTY" }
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
    texture_lines(&digits, "after the last scene", &mut summary);
    writeln!(summary, "{}", frame_line("at the end", asked, place::frame())).unwrap();
    // A failure ends with exit code 1 and no summary file.
    if next < scenes.len() || empty > 0 || digits.misses() > 0 {
        eprint!("{summary}");
        eprintln!("pictures {next}/{}, empty {empty}, digits not baked {}", scenes.len(), digits.misses());
        std::process::exit(1);
    }
    std::fs::write(dir.join("summary.txt"), &summary).expect("summary");
    print!("{summary}");
}
