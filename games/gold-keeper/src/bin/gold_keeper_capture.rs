//! The capture command of Gold Keeper (docs/spec/G18_captures.md, section 2). It writes into an
//! empty folder the numbered PNG frames of the preview clip and one cover picture, drawn by the
//! game's own drawing in the words of this build, and a list file next to them. Everything that
//! moves follows the step count, never the real time, so two runs give the same pictures. Every
//! picture is made fully opaque just before it is written (G6 section 10.4). It plays no sound
//! and closes by itself.
//!
//! `cargo run --release --locked -p gold_keeper --bin gold_keeper_capture [--features korean] -- <en|ko> <empty-folder> [<left> <top>] [--cover-step <clock>]`
//!
//! - The language is that of the build: `en` by default, `ko` with `--features korean`.
//! - The folder is empty, or not there yet (then it is made).
//! - The two numbers place the window: its left and top in points, counted from the top left
//!   corner of the main screen with y downwards (negative numbers are allowed).
//! - `--cover-step` takes the cover at another match clock (0 to 2699) of the same match; without
//!   it the cover is taken 40 ticks before the hunter's first arrival.
//!
//! A wrong argument or a folder that is not empty ends the program with exit code 1 and the
//! reason in stderr, before the window opens. The window opens at 960 x 540 for the frames and
//! is then made 1280 x 720 for the cover: the game's drawing fills the window it has, so each
//! picture is drawn at its own size.

// The test build leaves out `main`, and with it the window part.
#![cfg_attr(test, allow(dead_code))]

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use gold_keeper::font::FontMetrics;
use gold_keeper::render::{distinct_colours, draw_frame, exit_on_panic, lowest_alpha, set_opaque, Art, Text};
use gold_keeper::screens::{drive, frame, Game, Preview, PREVIEW_SEED};
use gold_keeper::view::Stage;
use gold_keeper::web::Materials;
use gold_keeper::words::Words;
use gold_keeper::{Autoplayer, Match, Phase, Plan, DEFAULT_SEED, MATCH_TICKS};
use macroquad::prelude::*;

/// The name of the game in the list file.
const GAME: &str = "gold-keeper";
const PROGRAM: &str = "gold_keeper_capture";
const USAGE: &str = "usage: gold_keeper_capture <en|ko> <empty-folder> [<left> <top>] [--cover-step <clock>]";
/// The size of the frames of the clip and of the cover picture (G18 section 1).
const CLIP_SIZE: (u32, u32) = (960, 540);
const COVER_SIZE: (u32, u32) = (1280, 720);
/// The clip starts this many ticks before the hunter's arrival in the preview.
const CLIP_LEAD: u32 = 60;
/// Every second step of the start screen is one frame.
const FRAME_EVERY: u32 = 2;
/// The cover is taken this many ticks before the hunter's first arrival.
const COVER_LEAD: u32 = 40;
const LIST_FILE: &str = "list.tsv";
const COVER_FILE: &str = "cover.png";
/// Frames drawn before the first capture of a size, so the window is on screen.
const WARM_FRAMES: u32 = 20;
/// Frames to wait for the window to take the cover size.
const SIZE_WAIT_FRAMES: u32 = 120;
/// The program gives up after this many seconds.
const TIME_LIMIT: f64 = 100.0;

/// The language of this build's words.
fn built_language() -> &'static str {
    if cfg!(feature = "korean") {
        "ko"
    } else {
        "en"
    }
}

/// What the command was asked for.
#[derive(Clone, Debug, PartialEq)]
struct Args {
    language: String,
    folder: PathBuf,
    place: Option<(f64, f64)>,
    cover_step: Option<u32>,
}

/// The arguments after the program name; `built` is the language of the build.
fn parse_args(args: &[String], built: &str) -> Result<Args, String> {
    let mut positional: Vec<&str> = Vec::new();
    let mut cover_step = None;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--cover-step" {
            if cover_step.is_some() {
                return Err("--cover-step is given twice".to_string());
            }
            let v = args.get(i + 1).ok_or("--cover-step needs a match clock")?;
            let step: u32 = v.parse().map_err(|_| format!("the cover step {v:?} is not a whole number from 0"))?;
            if step >= MATCH_TICKS {
                return Err(format!("the cover step is a match clock from 0 to {}, not {step}", MATCH_TICKS - 1));
            }
            cover_step = Some(step);
            i += 2;
        } else if a.starts_with("--") {
            return Err(format!("unknown option {a:?}"));
        } else {
            positional.push(a);
            i += 1;
        }
    }
    if positional.len() != 2 && positional.len() != 4 {
        return Err(format!(
            "give the language and the folder, and optionally the left and top of the window ({} given)",
            positional.len()
        ));
    }
    let language = positional[0];
    if language != "en" && language != "ko" {
        return Err(format!("the language is en or ko, not {language:?}"));
    }
    if language != built {
        let how = if built == "en" { "build with --features korean for ko" } else { "build without --features korean for en" };
        return Err(format!("this build draws the {built} words, not {language}; {how}"));
    }
    let folder = positional[1];
    if folder.is_empty() {
        return Err("the folder is empty text".to_string());
    }
    let place = if positional.len() == 4 {
        let number = |what: &str, v: &str| -> Result<f64, String> {
            v.parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or(format!("the {what} of the window {v:?} is not a number"))
        };
        Some((number("left", positional[2])?, number("top", positional[3])?))
    } else {
        None
    };
    Ok(Args { language: language.to_string(), folder: PathBuf::from(folder), place, cover_step })
}

/// The folder must be empty; one that is not there yet is made.
fn prepare_folder(dir: &Path) -> Result<(), String> {
    if dir.to_str().is_none() {
        return Err("the folder path is not UTF-8".to_string());
    }
    match std::fs::read_dir(dir) {
        Ok(mut entries) => match entries.next() {
            None => Ok(()),
            Some(_) => Err(format!("the folder {} is not empty", dir.display())),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            std::fs::create_dir_all(dir).map_err(|e| format!("the folder {} cannot be made: {e}", dir.display()))
        }
        Err(e) => Err(format!("the folder {} cannot be read: {e}", dir.display())),
    }
}

/// The frames of the clip in steps of the start screen, counted from the opening of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ClipPlan {
    /// The step of the first frame.
    start: u32,
    /// The steps of one loop of the preview.
    loop_steps: u32,
    /// Loops the frames cover: one when a loop has an even number of steps, else two.
    loops: u32,
    frames: u32,
}

impl ClipPlan {
    /// The step of frame `i` (0 is the first).
    fn step_of(&self, i: u32) -> u32 {
        self.start + FRAME_EVERY * i
    }

    /// The step after the last frame: the same point of the loop as the first frame.
    fn after_last(&self) -> u32 {
        self.start + self.loops * self.loop_steps
    }
}

/// The clip of section 1: from 60 ticks before the hunter's arrival in the preview, every second
/// step, around whole loops.
fn clip_plan() -> ClipPlan {
    let arrival = Plan::new(PREVIEW_SEED, 1).arrival;
    let mut p = Preview::new();
    let mut start = 0;
    while !(p.rules().phase() == Phase::Camp && p.rules().camp_timer() + CLIP_LEAD == arrival) {
        p.tick();
        start += 1;
    }
    let mut p = Preview::new();
    let mut loop_steps = 0;
    while p.loops() == 0 {
        p.tick();
        loop_steps += 1;
    }
    let loops = if loop_steps % 2 == 0 { 1 } else { 2 };
    ClipPlan { start, loop_steps, loops, frames: loops * loop_steps / FRAME_EVERY }
}

/// The start screen as it is `step` steps after the game opened.
fn start_screen(step: u32, stage: &Stage) -> Game {
    let mut g = Game::new(DEFAULT_SEED);
    for _ in 0..step {
        g.tick(false, stage);
    }
    g
}

fn ideal(m: &Match) -> bool {
    Autoplayer::Ideal.presses(m)
}

/// The match clock of the cover of section 1: the default seed with the Ideal autoplayer, 40
/// ticks before the hunter's first arrival.
fn default_cover_step() -> Result<u32, String> {
    let mut m = Match::new(DEFAULT_SEED);
    while !m.is_over() {
        let first_camp = m.phase() == Phase::Camp && m.sortie() == 1;
        if first_camp && m.current_plan().is_some_and(|p| m.camp_timer() + COVER_LEAD == p.arrival) {
            return Ok(m.clock());
        }
        let press = ideal(&m);
        m.step(press);
    }
    Err("no tick of the first sortie lies 40 ticks before the arrival".to_string())
}

/// The match of the cover at match clock `step`.
fn cover_game(step: u32, stage: &Stage) -> Result<Game, String> {
    let g = drive(DEFAULT_SEED, ideal, stage, |g| g.real().phase() != Phase::Ready && g.real().clock() == step);
    let m = g.real();
    if m.phase() == Phase::Ready || m.is_over() || m.clock() != step {
        return Err(format!("the match does not run at clock {step}"));
    }
    Ok(g)
}

fn frame_file(i: u32) -> String {
    format!("frame_{:03}.png", i + 1)
}

/// The list file: comment lines on the steps, then one row for each picture.
fn list_file(language: &str, clip: &ClipPlan, cover_step: u32, given: bool) -> String {
    let mut s = String::new();
    writeln!(s, "# {GAME}, {language} words, default seed {DEFAULT_SEED}").unwrap();
    writeln!(
        s,
        "# frames: {} of {} x {}; step = step of the start screen since the game opened; every second step from step {}; one loop of the preview is {} steps and the frames cover {} loop(s); the step after the last frame is step {}, the same point of the loop as the first frame",
        clip.frames,
        CLIP_SIZE.0,
        CLIP_SIZE.1,
        clip.start,
        clip.loop_steps,
        clip.loops,
        clip.after_last()
    )
    .unwrap();
    writeln!(
        s,
        "# cover: {} x {}; step = match clock of the default seed with the Ideal autoplayer; {}",
        COVER_SIZE.0,
        COVER_SIZE.1,
        if given { "given with --cover-step" } else { "40 ticks before the first arrival" }
    )
    .unwrap();
    writeln!(s, "file\tgame\tlanguage\tstep\tseed").unwrap();
    for i in 0..clip.frames {
        writeln!(s, "{}\t{GAME}\t{language}\t{}\t{DEFAULT_SEED}", frame_file(i), clip.step_of(i)).unwrap();
    }
    writeln!(s, "{COVER_FILE}\t{GAME}\t{language}\t{cover_step}\t{DEFAULT_SEED}").unwrap();
    s
}

/// Everything the window part needs, worked out before the window opens.
struct Job {
    args: Args,
    clip: ClipPlan,
    cover_step: u32,
    cover: Game,
}

fn prepare(args: &[String]) -> Result<Job, String> {
    let args = parse_args(args, built_language())?;
    prepare_folder(&args.folder)?;
    let stage = Stage::new(Materials::built_in().rig()?);
    let clip = clip_plan();
    let cover_step = match args.cover_step {
        Some(s) => s,
        None => default_cover_step()?,
    };
    let cover = cover_game(cover_step, &stage)?;
    Ok(Job { args, clip, cover_step, cover })
}

fn fail(reason: &str) -> ! {
    eprintln!("{PROGRAM}: {reason}");
    std::process::exit(1);
}

#[cfg(target_os = "macos")]
mod place {
    use macroquad::miniquad::native::apple::frameworks::{class, msg_send, sel, sel_impl, NSPoint, NSRect, NSSize, ObjcId};

    /// The window of the engine's view and the height of the first screen, from whose bottom
    /// AppKit counts y upwards.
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

    /// Makes the inside of the window `width` x `height` points; the engine hears of it as a
    /// resize of the window.
    pub fn set_inside(width: f64, height: f64) -> bool {
        let Some((window, _)) = window_and_height() else {
            return false;
        };
        // SAFETY: as above.
        unsafe {
            let () = msg_send![window, setContentSize: NSSize { width, height }];
        }
        true
    }

    /// The frame of the window: left, top (y downwards), width and height in points.
    pub fn frame() -> Option<(f64, f64, f64, f64)> {
        let (window, height) = window_and_height()?;
        // SAFETY: as above.
        let f: NSRect = unsafe { msg_send![window, frame] };
        Some((f.origin.x, height - (f.origin.y + f.size.height), f.size.width, f.size.height))
    }
}

#[cfg(not(target_os = "macos"))]
mod place {
    pub fn move_to(_left: f64, _top: f64) -> bool {
        false
    }

    pub fn set_inside(width: f64, height: f64) -> bool {
        macroquad::window::request_new_screen_size(width as f32, height as f32);
        true
    }

    pub fn frame() -> Option<(f64, f64, f64, f64)> {
        None
    }
}

fn frame_line(when: &str) -> String {
    match place::frame() {
        Some((x, y, w, h)) => format!("window frame {when}: left {x:.0} top {y:.0} size {w:.0}x{h:.0}"),
        None => format!("window frame {when}: not readable on this system"),
    }
}

fn window_size() -> (u32, u32) {
    (screen_width() as u32, screen_height() as u32)
}

/// Captures the window, checks its size, sets every alpha to 255 and writes the PNG; then reads
/// the file back and returns its lowest alpha and whether it has more than one colour.
fn write_capture(dir: &Path, file: &str, size: (u32, u32)) -> Result<(u8, bool), String> {
    let mut img = get_screen_data();
    let got = (u32::from(img.width), u32::from(img.height));
    if got != size {
        return Err(format!("{file}: the window gave {} x {}, not {} x {}", got.0, got.1, size.0, size.1));
    }
    set_opaque(&mut img.bytes);
    let path = dir.join(file);
    // The capture comes bottom row first (the GL order); `export_png` turns it over once.
    img.export_png(path.to_str().ok_or("the folder path is not UTF-8")?);
    let bytes = std::fs::read(&path).map_err(|e| format!("{file} cannot be read back: {e}"))?;
    let back = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).map_err(|e| format!("{file} is not a PNG: {e}"))?;
    if (u32::from(back.width), u32::from(back.height)) != size {
        return Err(format!("{file} reads back as {} x {}", back.width, back.height));
    }
    Ok((lowest_alpha(&back.bytes), distinct_colours(&back, 2) > 1))
}

fn conf() -> Conf {
    Conf {
        window_title: "Gold Keeper capture".to_string(),
        window_width: CLIP_SIZE.0 as i32,
        window_height: CLIP_SIZE.1 as i32,
        high_dpi: false,
        window_resizable: false,
        ..Default::default()
    }
}

async fn run(job: Job) {
    let started = get_time();
    let over_time = || get_time() - started > TIME_LIMIT;
    let mut out = String::new();
    let moved = job.args.place.map(|(left, top)| place::move_to(left, top));
    match moved {
        Some(true) => writeln!(out, "window place asked: moved").unwrap(),
        Some(false) => writeln!(out, "window place asked: NOT moved (no window found)").unwrap(),
        None => writeln!(out, "window place: not asked").unwrap(),
    }
    writeln!(out, "{}", frame_line("after the move")).unwrap();

    let text = Text::load();
    let fm = FontMetrics::built_in();
    let art = Art::load();
    let words = Words::active();
    let dir = job.args.folder.clone();
    let mut lowest = 255u8;
    let mut one_colour: Vec<String> = Vec::new();

    // The frames: the start screen from the step of the first frame, two steps a frame.
    let mut game = start_screen(job.clip.start, &art.stage);
    let first = frame(&game, &art.stage, &words, &fm);
    for _ in 0..WARM_FRAMES {
        draw_frame(&art, &text, &fm, &first);
        next_frame().await;
    }
    for i in 0..job.clip.frames {
        if over_time() {
            fail(&format!("not done after {TIME_LIMIT} s, at frame {}", i + 1));
        }
        draw_frame(&art, &text, &fm, &frame(&game, &art.stage, &words, &fm));
        let file = frame_file(i);
        match write_capture(&dir, &file, CLIP_SIZE) {
            Ok((alpha, coloured)) => {
                lowest = lowest.min(alpha);
                if !coloured {
                    one_colour.push(file);
                }
            }
            Err(e) => fail(&e),
        }
        for _ in 0..FRAME_EVERY {
            game.tick(false, &art.stage);
        }
        next_frame().await;
    }
    let again = format!("{:?}", frame(&game, &art.stage, &words, &fm)) == format!("{first:?}");

    // The cover: the window is made 1280 x 720, then the match is drawn at that size.
    let resized = place::set_inside(f64::from(COVER_SIZE.0), f64::from(COVER_SIZE.1));
    if let Some((left, top)) = job.args.place {
        place::move_to(left, top);
    }
    let cover = frame(&job.cover, &art.stage, &words, &fm);
    let mut waited = 0;
    while window_size() != COVER_SIZE {
        if !resized || waited >= SIZE_WAIT_FRAMES || over_time() {
            let (w, h) = window_size();
            fail(&format!("the window did not become {} x {} for the cover (it is {w} x {h})", COVER_SIZE.0, COVER_SIZE.1));
        }
        draw_frame(&art, &text, &fm, &cover);
        next_frame().await;
        waited += 1;
    }
    for _ in 0..WARM_FRAMES {
        draw_frame(&art, &text, &fm, &cover);
        next_frame().await;
    }
    draw_frame(&art, &text, &fm, &cover);
    match write_capture(&dir, COVER_FILE, COVER_SIZE) {
        Ok((alpha, coloured)) => {
            lowest = lowest.min(alpha);
            if !coloured {
                one_colour.push(COVER_FILE.to_string());
            }
        }
        Err(e) => fail(&e),
    }
    next_frame().await;

    let list = list_file(&job.args.language, &job.clip, job.cover_step, job.args.cover_step.is_some());
    if let Err(e) = std::fs::write(dir.join(LIST_FILE), &list) {
        fail(&format!("{LIST_FILE} cannot be written: {e}"));
    }
    let c = &job.clip;
    writeln!(out, "words: {}", job.args.language).unwrap();
    writeln!(
        out,
        "frames: {} of {} x {}, steps {} to {}; one loop is {} steps, {} loop(s); the step after the last frame is step {}",
        c.frames,
        CLIP_SIZE.0,
        CLIP_SIZE.1,
        c.start,
        c.step_of(c.frames - 1),
        c.loop_steps,
        c.loops,
        c.after_last()
    )
    .unwrap();
    writeln!(out, "the drawing at the step after the last frame equals the first frame: {}", if again { "yes" } else { "NO" }).unwrap();
    writeln!(out, "cover: {} x {} at match clock {} (waited {waited} frames for the size)", COVER_SIZE.0, COVER_SIZE.1, job.cover_step).unwrap();
    writeln!(out, "lowest alpha read back from all {} PNGs: {lowest}; pictures of one colour: {}", c.frames + 1, one_colour.len()).unwrap();
    writeln!(out, "{}", frame_line("at the end")).unwrap();
    writeln!(out, "seconds: {:.1}", get_time() - started).unwrap();
    print!("{out}");
    if !one_colour.is_empty() {
        fail(&format!("pictures of one colour: {one_colour:?}"));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let job = match prepare(&args) {
        Ok(job) => job,
        Err(reason) => {
            eprintln!("{PROGRAM}: {reason}");
            eprintln!("{USAGE}");
            std::process::exit(1);
        }
    };
    // From here on a panic ends the program with exit code 1, never an abort.
    exit_on_panic();
    macroquad::Window::from_config(conf(), run(job));
}

#[cfg(test)]
mod tests {
    use super::*;
    use gold_keeper::screens::match_frame;

    fn strings(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    fn stage() -> Stage {
        Stage::new(Materials::built_in().rig().unwrap())
    }

    #[test]
    fn arguments_in_the_language_of_the_build() {
        let a = parse_args(&strings(&["en", "out"]), "en").unwrap();
        assert_eq!(a, Args { language: "en".into(), folder: PathBuf::from("out"), place: None, cover_step: None });
        let a = parse_args(&strings(&["ko", "out", "-1280", "600", "--cover-step", "200"]), "ko").unwrap();
        assert_eq!(a.place, Some((-1280.0, 600.0)));
        assert_eq!(a.cover_step, Some(200));
        let a = parse_args(&strings(&["--cover-step", "0", "en", "out"]), "en").unwrap();
        assert_eq!(a.cover_step, Some(0));
    }

    #[test]
    fn wrong_arguments_are_refused() {
        for (args, built) in [
            (vec![], "en"),
            (vec!["en"], "en"),
            (vec!["ko", "out"], "en"),
            (vec!["en", "out"], "ko"),
            (vec!["de", "out"], "en"),
            (vec!["en", ""], "en"),
            (vec!["en", "out", "-1280"], "en"),
            (vec!["en", "out", "left", "600"], "en"),
            (vec!["en", "out", "--cover-step"], "en"),
            (vec!["en", "out", "--cover-step", "-1"], "en"),
            (vec!["en", "out", "--cover-step", "2700"], "en"),
            (vec!["en", "out", "--cover-step", "5", "--cover-step", "6"], "en"),
            (vec!["en", "out", "--steps", "5"], "en"),
        ] {
            assert!(parse_args(&strings(&args), built).is_err(), "{args:?} in a {built} build");
        }
    }

    #[test]
    fn the_folder_must_be_empty() {
        let dir = std::env::temp_dir().join(format!("{PROGRAM}_unit_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let inner = dir.join("new");
        assert!(prepare_folder(&inner).is_ok(), "a folder not there yet is made");
        assert!(inner.is_dir());
        assert!(prepare_folder(&inner).is_ok(), "an empty folder is taken");
        std::fs::write(inner.join("x.png"), b"x").unwrap();
        assert!(prepare_folder(&inner).is_err(), "a folder with a file is refused");
        assert!(prepare_folder(&inner.join("x.png")).is_err(), "a file is not a folder");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_clip_starts_60_ticks_before_the_arrival_and_covers_whole_loops() {
        let c = clip_plan();
        let stage = stage();
        let g = start_screen(c.start, &stage);
        let p = g.preview().expect("the start screen shows the preview");
        let arrival = Plan::new(PREVIEW_SEED, 1).arrival;
        assert_eq!(p.rules().phase(), Phase::Camp);
        assert_eq!(p.rules().camp_timer() + 60, arrival);
        assert_eq!(c.start, 50, "the preview starts 110 ticks before the arrival");
        // One loop: 110 ticks to the arrival at the most, the pause, and so on; whole loops only.
        assert_eq!(c.loops, if c.loop_steps % 2 == 0 { 1 } else { 2 });
        assert_eq!(c.frames * 2, c.loops * c.loop_steps, "the frames are half of the steps");
        assert_eq!(c.step_of(c.frames - 1) + 2, c.after_last(), "the last frame is two steps before the end");
        // The step after the last frame is the first frame again.
        let after = start_screen(c.after_last(), &stage);
        assert_eq!(after.preview().unwrap().loops(), c.loops);
        assert_eq!(format!("{:?}", after.preview().unwrap().rules()), format!("{:?}", p.rules()));
        assert_eq!(after.preview().unwrap().press_dot(), p.press_dot());
        assert_eq!(after.preview().unwrap().paused(), p.paused());
        // No two frames of one run are the same point of the loop.
        let mut points: Vec<u32> = (0..c.frames).map(|i| c.step_of(i) % c.loop_steps).collect();
        if c.loops == 1 {
            points.sort_unstable();
            points.dedup();
            assert_eq!(points.len() as u32, c.frames);
        }
    }

    #[test]
    fn every_frame_shows_the_preview_with_its_words() {
        let c = clip_plan();
        let stage = stage();
        let fm = FontMetrics::built_in();
        let words = Words::active();
        let mut g = start_screen(c.start, &stage);
        for i in 0..c.frames {
            let f = frame(&g, &stage, &words, &fm);
            let keys: Vec<&str> = f.texts.iter().map(|t| t.key).collect();
            assert_eq!(keys, ["tag_preview", "band_start"], "frame {}", i + 1);
            assert!(f.dark > 0.0);
            g.tick(false, &stage);
            g.tick(false, &stage);
        }
    }

    #[test]
    fn the_cover_is_40_ticks_before_the_first_arrival() {
        let stage = stage();
        let step = default_cover_step().unwrap();
        let g = cover_game(step, &stage).unwrap();
        let m = g.real();
        assert_eq!(m.clock(), step);
        assert_eq!((m.phase(), m.sortie()), (Phase::Camp, 1));
        assert_eq!(m.camp_timer() + 40, m.current_plan().unwrap().arrival);
        assert!(g.preview().is_none());
        // A match without the preview words, the start box or the dark layer.
        let fm = FontMetrics::built_in();
        let words = Words::active();
        let f = frame(&g, &stage, &words, &fm);
        assert_eq!(format!("{f:?}"), format!("{:?}", match_frame(&g, &stage, &words, &fm)));
        assert_eq!(f.dark, 0.0);
        assert!(f.boxes.is_empty());
        assert!(f.press_dot.is_none());
        assert!(f.texts.iter().all(|t| !["tag_preview", "band_start", "start_1", "start_2", "start_line"].contains(&t.key)));
        // The same match played by the autoplayer alone reaches the same tick.
        let mut alone = Match::new(DEFAULT_SEED);
        while alone.clock() < step || alone.phase() == Phase::Ready {
            let press = Autoplayer::Ideal.presses(&alone);
            alone.step(press);
        }
        assert_eq!(format!("{alone:?}"), format!("{m:?}"));
    }

    #[test]
    fn the_cover_step_can_be_given() {
        let stage = stage();
        let g = cover_game(600, &stage).unwrap();
        assert_eq!(g.real().clock(), 600);
        assert!(cover_game(MATCH_TICKS, &stage).is_err());
    }

    #[test]
    fn the_list_file_names_every_picture_with_its_step() {
        let c = clip_plan();
        let step = default_cover_step().unwrap();
        let list = list_file("en", &c, step, false);
        let rows: Vec<&str> = list.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(rows[0], "file\tgame\tlanguage\tstep\tseed");
        assert_eq!(rows.len() as u32, 1 + c.frames + 1);
        assert_eq!(rows[1], format!("frame_001.png\tgold-keeper\ten\t{}\t1207", c.start));
        let last = rows[c.frames as usize].split('\t').collect::<Vec<_>>();
        assert_eq!(last[0], frame_file(c.frames - 1));
        assert_eq!(last[3].parse::<u32>().unwrap() + 2, c.after_last());
        assert_eq!(rows[rows.len() - 1], format!("cover.png\tgold-keeper\ten\t{step}\t1207"));
        assert!(list.contains(&format!("the step after the last frame is step {}", c.after_last())));
        assert!(list_file("ko", &c, 7, true).contains("cover.png\tgold-keeper\tko\t7\t1207\n"));
        assert!(list.is_ascii());
    }

    #[test]
    fn every_alpha_becomes_255_and_the_colours_stay() {
        let mut bytes = vec![10, 20, 30, 0, 200, 100, 50, 128, 1, 2, 3, 255];
        set_opaque(&mut bytes);
        assert_eq!(bytes, [10, 20, 30, 255, 200, 100, 50, 255, 1, 2, 3, 255]);
        assert_eq!(lowest_alpha(&bytes), 255);
    }
}
