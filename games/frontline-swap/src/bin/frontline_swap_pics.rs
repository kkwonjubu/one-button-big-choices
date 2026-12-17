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
//! `cargo run --release -p frontline_swap --bin frontline_swap_pics -- <out-folder> [<left> <top>]`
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
    games_scenes, labels, page_scenes, page_screen, screen, touching_result_lines, under_games_button, word_scenes, Talk,
};
use frontline_swap::control::booth::{BUTTON, WORD_SIZE};
use frontline_swap::board::view::{art_dir, load_art, outside_pictures, Look, Pictures};
use frontline_swap::board::words::{sample_texts, sizes, word_plan, Label, Lang, Words, KEYS, PAGE_TEXTS};
use frontline_swap::board::{SCREEN_H, SCREEN_W};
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
    drop(loaded);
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

    direction_check(&dir, &mut summary).await;

    let mid = texture_probe();
    let start = get_time();
    let mut warm = 0;
    let mut next = 0;
    let mut empty = 0;
    let mut lowest_written = 255u8;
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
    writeln!(summary, "{}", frame_line("at the end", asked, place::frame())).unwrap();
    // A failure ends with exit code 1 and no summary file.
    if next < scenes.len() || empty > 0 || digits.misses() > 0 || scenes.iter().any(|s| s.pictures.plain) || !sheets_same {
        eprint!("{summary}");
        eprintln!("pictures {next}/{}, empty {empty}, glyphs not baked {}, sheets the same {sheets_same}", scenes.len(), digits.misses());
        std::process::exit(1);
    }
    std::fs::write(dir.join("summary.txt"), &summary).expect("summary");
    print!("{summary}");
}
