//! The capture command of Frontline Swap (docs/spec/G18_captures.md, section 2). It writes into
//! an empty folder the numbered PNG frames of the clip and one cover picture, drawn by the game's
//! own drawing in the words of this build, and a list file next to them. The frames are a part
//! of the match of the cover, in which a scripted player presses and BIG takes a big hit
//! (docs/spec/G36_frontline_swap_clip_and_outside_words.md, F1). Everything that moves follows
//! the step count, never the real time: each step is a frame of exactly 1/60 s, so two runs give
//! the same pictures. Every picture is made fully opaque just before it is
//! written (G6 section 10.4). It plays no sound and closes by itself.
//!
//! `cargo run --release --locked -p frontline_swap --bin frontline_swap_capture [--features korean] -- <en|ko> <empty-folder> [<left> <top>] [--cover-step <clock>]`
//!
//! - The language is that of the build: `en` by default, `ko` with `--features korean`.
//! - The folder is empty, or not there yet (then it is made).
//! - The two numbers place the window: its left and top in points, counted from the top left
//!   corner of the main screen with y downwards (negative numbers are allowed).
//! - `--cover-step` takes the cover at another match clock (0 to 2699) of the same match; without
//!   it the cover is taken 30 steps before the first big hit that BIG takes in front with no
//!   crossing on.
//!
//! A wrong argument or a folder that is not empty ends the program with exit code 1 and the
//! reason in stderr, before the window opens. The window opens at 960 x 540 for the frames and
//! is then made 1280 x 720 for the cover: the game's drawing fills the window it has, so each
//! picture is drawn at its own size.

// The test build leaves out `main`, and with it the window part.
#![cfg_attr(test, allow(dead_code))]

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use frontline_swap::autoplay::planner_press;
use frontline_swap::board::scores::MapStore;
use frontline_swap::board::screen::{page_screen, Talk};
use frontline_swap::board::view::{art_dir, load_art, Look};
use frontline_swap::board::words::Words;
use frontline_swap::board::{SCREEN_H, SCREEN_W};
use frontline_swap::control::{Page, PageInput, Press};
use frontline_swap::window::{draw_pictures, exit_on_panic, ArtTextures, Digits};
use frontline_swap::{Event, HitSize, Match, Phase, Unit, DEFAULT_SEED, MATCH_STEPS};
use macroquad::prelude::*;

/// The name of the game in the list file.
const GAME: &str = "frontline-swap";
const PROGRAM: &str = "frontline_swap_capture";
const USAGE: &str = "usage: frontline_swap_capture <en|ko> <empty-folder> [<left> <top>] [--cover-step <clock>]";
/// The size of the frames of the clip and of the cover picture (G18 section 1).
const CLIP_SIZE: (u32, u32) = (960, 540);
const COVER_SIZE: (u32, u32) = (1280, 720);
/// The part of the match of the cover that the clip shows (G36 F1): the match clocks from
/// `PART_START` up to `PART_END`, which is not in it.
const PART_START: u32 = 1366;
const PART_END: u32 = 1506;
/// The match clock of the first frame, and so of the poster (G36 F1).
const FIRST_CLOCK: u32 = 1432;
/// Every second clock of the part is one frame.
const FRAME_EVERY: u32 = 2;
/// The cover is taken this many steps before its hit lands.
const COVER_LEAD: u32 = 30;
/// One step: a frame of this many seconds is exactly one step of the pacing.
const STEP_SECONDS: f64 = 1.0 / 60.0;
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
            if step >= MATCH_STEPS {
                return Err(format!("the cover step is a match clock from 0 to {}, not {step}", MATCH_STEPS - 1));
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

/// The frames of the clip in match clocks of the match of the cover (G36 F1). The clock of a
/// frame is the match clock before the rules take that tick, as for the cover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ClipPlan {
    /// The part of the match: from `part.0` up to `part.1`, which is not in it.
    part: (u32, u32),
    /// The clock of the first frame (the poster).
    first: u32,
    frames: u32,
}

impl ClipPlan {
    /// The match clock of frame `i` (0 is the first): every second clock from the first frame,
    /// around the part, so after the last clock of the part the frames go on from its start
    /// (the one cut).
    fn clock_of(&self, i: u32) -> u32 {
        let (start, end) = self.part;
        let c = self.first + FRAME_EVERY * i;
        if c >= end {
            c - (end - start)
        } else {
            c
        }
    }

    /// The clock after the last frame: the clock of the first frame again.
    fn after_last(&self) -> u32 {
        self.clock_of(self.frames)
    }
}

/// The clip of G36 F1: the part from clock 1366 up to 1506, every second clock, from clock 1432.
fn clip_plan() -> ClipPlan {
    ClipPlan { part: (PART_START, PART_END), first: FIRST_CLOCK, frames: (PART_END - PART_START) / FRAME_EVERY }
}

/// The game as the window shows it: the page of the native game (no booth, no GAMES button),
/// the view clock with its marks and the words of the events.
#[derive(Clone, Debug)]
struct Screen {
    page: Page<MapStore>,
    look: Look,
    talk: Talk,
}

impl Screen {
    /// The game as it opens: the start screen with the preview.
    fn new() -> Screen {
        Screen { page: Page::new(DEFAULT_SEED, MapStore::new()), look: Look::new(), talk: Talk::new() }
    }

    /// One frame of `seconds` with these presses, as the game's own loop does it.
    fn frame(&mut self, seconds: f64, presses: Vec<Press>) {
        let input = PageInput { presses, ..Default::default() };
        if let Some((used, _)) = self.page.frame(seconds, SCREEN_W, SCREEN_H, &input, 0) {
            self.look.frame(used, self.page.control());
            self.talk.frame(&self.look, self.page.control());
        }
    }

    /// One step of the match: a frame of 1/60 s, with a press when Planner presses.
    fn play_step(&mut self) {
        let presses = if planner_press(self.page.control().real()) { vec![Press::Space] } else { Vec::new() };
        self.frame(STEP_SECONDS, presses);
    }
}

/// The match clock of the cover of section 1: the default seed played by Planner, 30 steps
/// before the first big hit that BIG takes in front with no crossing on.
fn default_cover_step() -> Result<u32, String> {
    let mut m = Match::new(DEFAULT_SEED);
    m.press();
    while m.phase() != Phase::Over {
        if planner_press(&m) {
            m.press();
        }
        let seen = m.log().len();
        m.step();
        for &(clock, e) in &m.log()[seen..] {
            if e == (Event::Landed { unit: Unit::Big, damage: HitSize::Big.damage(), crossing: false }) {
                return clock.checked_sub(COVER_LEAD).ok_or(format!("the hit lands at clock {clock}, before clock {COVER_LEAD}"));
            }
        }
    }
    Err("no big hit lands on BIG in front without a crossing".to_string())
}

/// The match of the cover at match clock `step`: the start press, then a step for each frame of
/// 1/60 s with Planner's presses.
fn cover_screen(step: u32) -> Result<Screen, String> {
    let mut s = Screen::new();
    s.frame(0.0, vec![Press::Space]);
    while s.page.control().real().phase() == Phase::Walking && s.page.control().real().clock() < step {
        s.play_step();
    }
    let m = s.page.control().real();
    if m.phase() != Phase::Walking || m.clock() != step {
        return Err(format!("the match does not run at clock {step}"));
    }
    Ok(s)
}

/// The game at the clock of each frame of `clip`, and at the clock after the last frame: the
/// match of the cover from the clock of the first frame, two steps a frame, and from the start of
/// the part again after its last clock (the cut).
fn clip_screens(clip: &ClipPlan) -> Result<Vec<Screen>, String> {
    let mut out = Vec::new();
    let mut s = cover_screen(clip.first)?;
    for i in 0..=clip.frames {
        let clock = clip.clock_of(i);
        if i > 0 && clock == clip.part.0 {
            s = cover_screen(clip.part.0)?;
        }
        let m = s.page.control().real();
        if m.phase() != Phase::Walking || m.clock() != clock {
            return Err(format!("frame {}: the match does not run at clock {clock}", i + 1));
        }
        out.push(s.clone());
        for _ in 0..FRAME_EVERY {
            s.play_step();
        }
    }
    Ok(out)
}

fn frame_file(i: u32) -> String {
    format!("frame_{:03}.png", i + 1)
}

/// The frames of the clip in words, for the list file and the summary (G36 F1).
fn frames_line(clip: &ClipPlan) -> String {
    let last = clip.clock_of(clip.frames - 1);
    let cut_from = (0..clip.frames).map(|i| clip.clock_of(i)).max().unwrap_or(clip.first);
    format!(
        "{} of {} x {}; step = match clock of the default seed with the Planner autoplayer; the part of the match from clock {} up to {} (not in it), every second clock; the first frame, the poster, is at clock {}; a scripted player (the Planner autoplayer) presses; the frames go from clock {} to {}, then from {} to {}; the one cut is between {} and {}; the clock after the last frame is {}, the first frame again",
        clip.frames,
        CLIP_SIZE.0,
        CLIP_SIZE.1,
        clip.part.0,
        clip.part.1,
        clip.first,
        clip.first,
        cut_from,
        clip.part.0,
        last,
        cut_from,
        clip.part.0,
        clip.after_last()
    )
}

/// The list file: comment lines on the steps, then one row for each picture.
fn list_file(language: &str, clip: &ClipPlan, cover_step: u32, given: bool) -> String {
    let mut s = String::new();
    writeln!(s, "# {GAME}, {language} words, default seed {DEFAULT_SEED}").unwrap();
    writeln!(s, "# frames: {}", frames_line(clip)).unwrap();
    writeln!(
        s,
        "# cover: {} x {}; step = match clock of the default seed played by Planner; {}",
        COVER_SIZE.0,
        COVER_SIZE.1,
        if given { "given with --cover-step" } else { "30 steps before the first big hit that BIG takes in front with no crossing on" }
    )
    .unwrap();
    writeln!(s, "file\tgame\tlanguage\tstep\tseed").unwrap();
    for i in 0..clip.frames {
        writeln!(s, "{}\t{GAME}\t{language}\t{}\t{DEFAULT_SEED}", frame_file(i), clip.clock_of(i)).unwrap();
    }
    writeln!(s, "{COVER_FILE}\t{GAME}\t{language}\t{cover_step}\t{DEFAULT_SEED}").unwrap();
    s
}

/// Every alpha of an RGBA picture to 255; red, green and blue stay as they are.
fn set_opaque(bytes: &mut [u8]) {
    for px in bytes.chunks_exact_mut(4) {
        px[3] = 255;
    }
}

fn lowest_alpha(bytes: &[u8]) -> u8 {
    bytes.chunks_exact(4).map(|px| px[3]).min().unwrap_or(255)
}

/// Whether an RGBA picture has more than one colour.
fn coloured(bytes: &[u8]) -> bool {
    let mut px = bytes.chunks_exact(4);
    match px.next() {
        Some(first) => px.any(|p| p != first),
        None => false,
    }
}

/// Everything the window part needs, worked out before the window opens.
struct Job {
    args: Args,
    clip: ClipPlan,
    /// The game at the clock of each frame, and at the clock after the last one.
    screens: Vec<Screen>,
    cover_step: u32,
    cover: Screen,
}

fn prepare(args: &[String]) -> Result<Job, String> {
    let args = parse_args(args, built_language())?;
    prepare_folder(&args.folder)?;
    let clip = clip_plan();
    let screens = clip_screens(&clip)?;
    let cover_step = match args.cover_step {
        Some(s) => s,
        None => default_cover_step()?,
    };
    let cover = cover_screen(cover_step)?;
    Ok(Job { args, clip, screens, cover_step, cover })
}

fn fail(reason: &str) -> ! {
    eprintln!("{PROGRAM}: {reason}");
    std::process::exit(1);
}

// The window place and size and its frame line: the one place of G22 2.3, shared by the picture
// programs and the capture commands of both games.
use glyph_sheet::window_place as place;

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
    Ok((lowest_alpha(&back.bytes), coloured(&back.bytes)))
}

fn conf() -> Conf {
    Conf {
        window_title: "Frontline Swap capture".to_string(),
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
    writeln!(out, "{}", place::frame_line("after the move", None)).unwrap();

    let mut digits = Digits::load();
    let loaded = load_art(&art_dir());
    if !loaded.problems.is_empty() {
        fail(&format!("pictures not loaded: {:?}", loaded.problems));
    }
    let art = ArtTextures::upload(&loaded);
    drop(loaded);
    let words = Words::active();
    let layout = digits.sheets().layout().clone();
    let pictures = |s: &Screen| page_screen(&s.page, &s.look, &s.talk, &art.art, &layout, &words).0;
    let dir = job.args.folder.clone();
    let mut lowest = 255u8;
    let mut one_colour: Vec<String> = Vec::new();

    // The frames: the running match at the clock of each frame (G36 F1).
    let first = pictures(&job.screens[0]);
    for _ in 0..WARM_FRAMES {
        draw_pictures(&first, &art, &mut digits);
        next_frame().await;
    }
    for i in 0..job.clip.frames {
        if over_time() {
            fail(&format!("not done after {TIME_LIMIT} s, at frame {}", i + 1));
        }
        draw_pictures(&pictures(&job.screens[i as usize]), &art, &mut digits);
        let file = frame_file(i);
        match write_capture(&dir, &file, CLIP_SIZE) {
            Ok((alpha, many)) => {
                lowest = lowest.min(alpha);
                if !many {
                    one_colour.push(file);
                }
            }
            Err(e) => fail(&e),
        }
        next_frame().await;
    }
    let again = pictures(&job.screens[job.clip.frames as usize]) == first;

    // The cover: the window is made 1280 x 720, then the match is drawn at that size.
    let resized = place::set_inside(f64::from(COVER_SIZE.0), f64::from(COVER_SIZE.1));
    if let Some((left, top)) = job.args.place {
        place::move_to(left, top);
    }
    let cover = pictures(&job.cover);
    let mut waited = 0;
    while place::inside_size() != COVER_SIZE {
        if !resized || waited >= SIZE_WAIT_FRAMES || over_time() {
            let (w, h) = place::inside_size();
            fail(&format!("the window did not become {} x {} for the cover (it is {w} x {h})", COVER_SIZE.0, COVER_SIZE.1));
        }
        draw_pictures(&cover, &art, &mut digits);
        next_frame().await;
        waited += 1;
    }
    for _ in 0..WARM_FRAMES {
        draw_pictures(&cover, &art, &mut digits);
        next_frame().await;
    }
    draw_pictures(&cover, &art, &mut digits);
    match write_capture(&dir, COVER_FILE, COVER_SIZE) {
        Ok((alpha, many)) => {
            lowest = lowest.min(alpha);
            if !many {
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
    writeln!(out, "frames: {}", frames_line(c)).unwrap();
    writeln!(out, "the drawing at the clock after the last frame equals the first frame: {}", if again { "yes" } else { "NO" }).unwrap();
    writeln!(out, "cover: {} x {} at match clock {} (waited {waited} frames for the size)", COVER_SIZE.0, COVER_SIZE.1, job.cover_step).unwrap();
    writeln!(out, "lowest alpha read back from all {} PNGs: {lowest}; pictures of one colour: {}", c.frames + 1, one_colour.len()).unwrap();
    writeln!(out, "glyphs asked for outside the plan: {}", digits.misses()).unwrap();
    writeln!(out, "{}", place::frame_line("at the end", None)).unwrap();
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
    use frontline_swap::autoplay::{play, Autoplayer};
    use frontline_swap::board::screen::screen;
    use frontline_swap::board::view::{Art, Draw, Pictures, What};
    use frontline_swap::board::words::word_glyph_sheets;
    use frontline_swap::board::{Part, Shape};
    use frontline_swap::control::Control;
    use std::sync::OnceLock;

    fn strings(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    fn layout() -> &'static glyph_sheet::Layout {
        static LAYOUT: OnceLock<glyph_sheet::Layout> = OnceLock::new();
        LAYOUT.get_or_init(|| word_glyph_sheets().layout)
    }

    fn art() -> &'static Art {
        static ART: OnceLock<Art> = OnceLock::new();
        ART.get_or_init(|| {
            let loaded = load_art(&art_dir());
            assert!(loaded.problems.is_empty(), "every file loads: {:?}", loaded.problems);
            loaded.art
        })
    }

    /// The pictures of a screen as the window draws them, in the words of this build.
    fn pictures_of(s: &Screen) -> Pictures {
        page_screen(&s.page, &s.look, &s.talk, art(), layout(), &Words::active()).0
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

    /// G36 check 7: the plan of the frames.
    #[test]
    fn g36_check7_the_frames_go_around_the_part_from_the_poster() {
        let c = clip_plan();
        let clocks: Vec<u32> = (0..c.frames).map(|i| c.clock_of(i)).collect();
        assert_eq!(c.frames, 70);
        assert_eq!(clocks[0], 1432, "the first frame, the poster");
        // Every even clock of the part once, and no other.
        let mut sorted = clocks.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (1366..1506).filter(|c| c % 2 == 0).collect::<Vec<u32>>());
        // Two clocks after the one before, apart from the one cut.
        let cuts: Vec<(u32, u32)> = clocks.windows(2).filter(|w| w[1] != w[0] + 2).map(|w| (w[0], w[1])).collect();
        assert_eq!(cuts, [(1504, 1366)]);
        assert_eq!(clocks[c.frames as usize - 1] + 2, clocks[0], "the last frame is two clocks before the first");
        assert_eq!(c.after_last(), clocks[0]);
        println!("G36 check 7: {} frames, the first at clock {}, the last at clock {}, the cut from {} to {}", c.frames, clocks[0], clocks[c.frames as usize - 1], cuts[0].0, cuts[0].1);
    }

    /// G36 check 8: every frame is the drawing of the running match at its clock, the same as
    /// the cover at that clock, without anything of the start screen, and the match runs.
    #[test]
    fn g36_check8_every_frame_is_the_running_match_at_its_clock() {
        let c = clip_plan();
        let words = Words::active();
        let screens = clip_screens(&c).unwrap();
        assert_eq!(screens.len() as u32, c.frames + 1);
        // The items of the start screen in a drawing: its words, its boxes (the start box and the
        // band), the dark layer and the press ring.
        let start_items = |p: &Pictures| -> Vec<String> {
            let start_words = ["tag_preview", "band_start", "start_1", "start_2", "start_line"];
            let start_boxes = ["preview_frame", "band_start", "start_band"];
            let mut found = Vec::new();
            for item in &p.items {
                match item.what {
                    What::Word(k) if start_words.contains(&k) => found.push(format!("word {k}")),
                    What::WordBox(k) if start_boxes.contains(&k) => found.push(format!("box {k}")),
                    What::G8(Part::PreviewShade) => found.push("the dark layer".to_string()),
                    What::G8(Part::Ring) => found.push("the press ring".to_string()),
                    _ => {}
                }
            }
            found.dedup();
            found
        };
        // The look-up sees the start screen: the game as it opens, at the step of the first frame
        // of the old clip (step 20, clock 50 of the preview), and at the steps around the press of
        // the preview, where the rings show.
        let mut open = Screen::new();
        let mut seen: Vec<String> = Vec::new();
        for step in 0..=120 {
            if step == 20 {
                let at_20 = start_items(&pictures_of(&open));
                for k in ["word band_start", "box band_start", "the dark layer"] {
                    assert!(at_20.iter().any(|x| x == k), "the start screen at step 20 shows {k}: {at_20:?}");
                }
            }
            for k in start_items(&pictures_of(&open)) {
                if !seen.contains(&k) {
                    seen.push(k);
                }
            }
            open.frame(STEP_SECONDS, Vec::new());
        }
        assert!(seen.iter().any(|x| x == "the press ring"), "the start screen shows the press ring in its first 120 steps: {seen:?}");
        // And the start box: the drawing of a match in Ready without the preview.
        let ready = Control::with_match(Match::new(DEFAULT_SEED), false);
        let boxed = start_items(&screen(&ready, &Look::new(), &Talk::new(), art(), layout(), &words));
        for k in ["box start_band", "word start_1", "word start_2", "word start_line"] {
            assert!(boxed.iter().any(|x| x == k), "the start box shows {k}: {boxed:?}");
        }
        seen.extend(boxed);
        for i in 0..c.frames {
            let s = &screens[i as usize];
            let clock = c.clock_of(i);
            let ctl = s.page.control();
            let m = ctl.real();
            assert_eq!(m.clock(), clock, "frame {}", i + 1);
            assert_eq!(m.phase(), Phase::Walking, "frame {}: the match runs", i + 1);
            assert!(ctl.preview().is_none(), "frame {}: no preview", i + 1);
            let p = pictures_of(s);
            let cover = cover_screen(clock).unwrap();
            assert_eq!(p, pictures_of(&cover), "frame {}: the cover at clock {clock}", i + 1);
            assert_eq!(p, screen(ctl, &s.look, &s.talk, art(), layout(), &words), "frame {}: the drawing of the match", i + 1);
            assert_eq!(start_items(&p), Vec::<String>::new(), "frame {} at clock {clock}: nothing of the start screen", i + 1);
        }
        // The clock after the last frame draws the first frame again.
        assert_eq!(pictures_of(&screens[c.frames as usize]), pictures_of(&screens[0]));
        println!("G36 check 8, {} words: the look-up finds on the start screen of the first 120 steps and on the start box {seen:?}; {} frames, each the cover at its clock, none with a word or box of the start screen, the dark layer or the press ring; the clock after the last frame draws the first frame", built_language(), c.frames);
    }

    /// G36 check 9: in the part of the match there is one press, at clock 1434; one hit lands, at
    /// clock 1456, 380 on BIG in front with no crossing on (the tag of the hit shows -38), and BIG
    /// stands after it; nobody is down in any frame, and SMALL is in front in the frame at 1432.
    #[test]
    fn g36_check9_the_part_holds_one_press_and_big_takes_the_big_hit() {
        let c = clip_plan();
        let screens = clip_screens(&c).unwrap();
        // The match at the end of the part: the log of every press and hit.
        let end = cover_screen(PART_END).unwrap();
        let m = end.page.control().real();
        let part = |clock: &u32| (PART_START..PART_END).contains(clock);
        let presses: Vec<(u32, Event)> =
            m.log().iter().filter(|(k, e)| part(k) && matches!(e, Event::Swapped | Event::WastedPress)).copied().collect();
        assert_eq!(presses, [(1434, Event::Swapped)], "the presses in the part");
        let landed: Vec<(u32, Event)> = m.log().iter().filter(|(k, e)| part(k) && matches!(e, Event::Landed { .. })).copied().collect();
        assert_eq!(landed, [(1456, Event::Landed { unit: Unit::Big, damage: 380, crossing: false })], "the hits in the part");
        assert!(!m.log().iter().any(|(k, e)| part(k) && matches!(e, Event::Fell { .. })), "nobody falls in the part");
        // The frames: SMALL in front at 1432, BIG in front when the hit comes, nobody down.
        let at = |clock: u32| {
            let i = (0..c.frames).find(|&i| c.clock_of(i) == clock).unwrap();
            screens[i as usize].page.control().real().clone()
        };
        assert_eq!(at(1432).front(), Unit::Small, "SMALL in front in the frame at 1432");
        assert_eq!(at(1456).front(), Unit::Big, "BIG in front in the frame at 1456");
        // The screen shows a tenth: in the frame at 1454 the nearest hit is the one of 1456, and
        // the number on its tag is -38.
        let i_1454 = (0..c.frames).find(|&i| c.clock_of(i) == 1454).unwrap() as usize;
        let nearest = screens[i_1454].page.control().real().hits_in_view().first().map(|h| (h.clock, h.size.damage()));
        assert_eq!(nearest, Some((1456, 380)), "the nearest hit in the frame at 1454");
        let shown: Vec<String> = pictures_of(&screens[i_1454])
            .items
            .iter()
            .filter_map(|it| match (&it.what, &it.draw) {
                (What::G8(Part::Damage(0)), Draw::Shape(Shape::Text { text, .. })) => Some(text.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(shown, ["-38"], "the number on the tag of the hit of 1456 in the frame at 1454");
        for i in 0..c.frames {
            let r = screens[i as usize].page.control().real();
            assert!(r.both_stand(), "frame {} at clock {}: somebody is down", i + 1, c.clock_of(i));
            if c.clock_of(i) > 1456 {
                assert!(r.stands(Unit::Big) && r.hp(Unit::Big) > 0, "BIG stands after the hit, at clock {}", c.clock_of(i));
            }
        }
        println!(
            "G36 check 9: presses in the part {presses:?}; hits in the part {landed:?}; the number on the tag of that hit in the frame at 1454: {shown:?}; BIG hp {} at 1456 and {} at 1458; SMALL in front at 1432; both stand in all {} frames",
            at(1456).hp(Unit::Big),
            at(1458).hp(Unit::Big),
            c.frames
        );
    }

    #[test]
    fn the_cover_is_30_steps_before_the_first_big_hit_on_big_in_front() {
        let step = default_cover_step().unwrap();
        let s = cover_screen(step).unwrap();
        let c = s.page.control();
        assert!(c.preview().is_none(), "no preview words");
        assert!(!s.page.on_start_band(), "no start band");
        let m = c.real();
        assert_eq!((m.phase(), m.clock()), (Phase::Walking, step));
        // The match the control played is the one Planner plays alone.
        let mut alone = Match::new(DEFAULT_SEED);
        alone.press();
        while alone.clock() < step {
            if planner_press(&alone) {
                alone.press();
            }
            alone.step();
        }
        assert_eq!(format!("{:?}", alone.log()), format!("{:?}", m.log()));
        assert_eq!((alone.front(), alone.hp(Unit::Big), alone.hp(Unit::Small)), (m.front(), m.hp(Unit::Big), m.hp(Unit::Small)));
        // 30 steps on, a big hit lands on BIG in front with no crossing on, the first of its kind.
        let hit = m.hits().iter().find(|h| h.clock == step + 30).expect("a hit lands 30 steps later");
        assert_eq!(hit.size, HitSize::Big);
        let full = play(DEFAULT_SEED, Autoplayer::Planner);
        let big_on_big: Vec<u32> = full
            .log()
            .iter()
            .filter(|(_, e)| *e == Event::Landed { unit: Unit::Big, damage: HitSize::Big.damage(), crossing: false })
            .map(|(clock, _)| *clock)
            .collect();
        assert_eq!(big_on_big.first(), Some(&(step + 30)));
    }

    #[test]
    fn the_cover_step_can_be_given() {
        let s = cover_screen(600).unwrap();
        assert_eq!(s.page.control().real().clock(), 600);
        let s = cover_screen(0).unwrap();
        assert_eq!(s.page.control().real().clock(), 0);
        assert!(cover_screen(MATCH_STEPS).is_err());
    }

    #[test]
    fn the_list_file_names_every_picture_with_its_step() {
        let c = clip_plan();
        let step = default_cover_step().unwrap();
        let list = list_file("en", &c, step, false);
        let rows: Vec<&str> = list.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(rows[0], "file\tgame\tlanguage\tstep\tseed");
        // G36 check 10: one row for each frame with its match clock, then the row of the cover.
        assert_eq!(rows.len() as u32, 1 + c.frames + 1);
        for i in 0..c.frames {
            assert_eq!(rows[1 + i as usize], format!("frame_{:03}.png\tfrontline-swap\ten\t{}\t2287", i + 1, c.clock_of(i)));
        }
        // G27 2.2: the seed in the list is the default seed, now 2287.
        assert_eq!(rows[1], "frame_001.png\tfrontline-swap\ten\t1432\t2287");
        assert_eq!(rows[70], "frame_070.png\tfrontline-swap\ten\t1430\t2287");
        let comment = list.lines().find(|l| l.starts_with("# frames:")).unwrap();
        for part in ["default seed with the Planner autoplayer", "from clock 1366 up to 1506", "is at clock 1432", "a scripted player", "the one cut is between 1504 and 1366"] {
            assert!(comment.contains(part), "the comment on the frames names {part:?}: {comment}");
        }
        assert!(!list.contains("loop") && !list.contains("start screen"));
        assert_eq!(rows[71], format!("cover.png\tfrontline-swap\ten\t{step}\t2287"));
        println!("G36 check 10, the list file:\n{list}");
        assert!(list_file("ko", &c, 7, true).contains("cover.png\tfrontline-swap\tko\t7\t2287\n"));
        assert!(list.is_ascii());
    }

    #[test]
    fn every_alpha_becomes_255_and_the_colours_stay() {
        let mut bytes = vec![10, 20, 30, 0, 200, 100, 50, 128, 1, 2, 3, 255];
        set_opaque(&mut bytes);
        assert_eq!(bytes, [10, 20, 30, 255, 200, 100, 50, 255, 1, 2, 3, 255]);
        assert_eq!(lowest_alpha(&bytes), 255);
        assert!(coloured(&bytes));
        assert!(!coloured(&[7, 7, 7, 255, 7, 7, 7, 255]));
    }
}
