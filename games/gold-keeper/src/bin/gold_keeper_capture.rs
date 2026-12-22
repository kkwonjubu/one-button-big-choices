//! The capture command of Gold Keeper (docs/spec/G18_captures.md, section 2). It writes into an
//! empty folder the numbered PNG frames of the clip and one cover picture, drawn by the game's
//! own drawing in the words of this build, and a list file next to them. The frames are a part
//! of the match of the cover, in which a scripted player presses and the gold comes home
//! (docs/spec/G32_gold_keeper_clip_from_a_match.md). Everything that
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
use gold_keeper::screens::{drive, frame, Game};
use gold_keeper::view::Stage;
use gold_keeper::web::Materials;
use gold_keeper::words::Words;
use gold_keeper::{Autoplayer, Match, Phase, DEFAULT_SEED, MATCH_TICKS};
use macroquad::prelude::*;

/// The name of the game in the list file.
const GAME: &str = "gold-keeper";
const PROGRAM: &str = "gold_keeper_capture";
const USAGE: &str = "usage: gold_keeper_capture <en|ko> <empty-folder> [<left> <top>] [--cover-step <clock>]";
/// The size of the frames of the clip and of the cover picture (G18 section 1).
const CLIP_SIZE: (u32, u32) = (960, 540);
const COVER_SIZE: (u32, u32) = (1280, 720);
/// The part of the match of the cover that the clip shows (G32 2.1): the match clocks from
/// `PART_START` up to `PART_END`, which is not in it.
const PART_START: u32 = 288;
const PART_END: u32 = 504;
/// The match clock of the first frame, and so of the poster (G32 2.1).
const FIRST_CLOCK: u32 = 346;
/// Every second clock of the part is one frame.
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

/// The frames of the clip in match clocks of the match of the cover (G32 2.1 and 2.2). The clock
/// of a frame is the match clock before the rules take that tick, as for the cover.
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

/// The clip of G32: the part from clock 288 up to 504, every second clock, from clock 346.
fn clip_plan() -> ClipPlan {
    ClipPlan { part: (PART_START, PART_END), first: FIRST_CLOCK, frames: (PART_END - PART_START) / FRAME_EVERY }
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

/// The match of the cover at match clock `step`. The frames of the clip come from the same match.
fn cover_game(step: u32, stage: &Stage) -> Result<Game, String> {
    let g = drive(DEFAULT_SEED, ideal, stage, |g| g.real().phase() != Phase::Ready && g.real().clock() == step);
    let m = g.real();
    if m.phase() == Phase::Ready || m.is_over() || m.clock() != step {
        return Err(format!("the match does not run at clock {step}"));
    }
    Ok(g)
}

/// One tick of the game as `drive` plays it: the Ideal autoplayer presses while the match runs.
fn play_tick(g: &mut Game, stage: &Stage) {
    let press = match g.real().phase() {
        Phase::Ready => true,
        Phase::Over => false,
        _ => ideal(g.real()),
    };
    g.tick(press, stage);
}

/// The game at the clock of each frame of `clip`, and at the clock after the last frame: the
/// match of the cover from the clock of the first frame, two ticks a frame, and from the start
/// of the part again after its last clock (the cut).
fn clip_games(clip: &ClipPlan, stage: &Stage) -> Result<Vec<Game>, String> {
    let mut out = Vec::new();
    let mut g = cover_game(clip.first, stage)?;
    for i in 0..=clip.frames {
        let clock = clip.clock_of(i);
        if i > 0 && clock == clip.part.0 {
            g = cover_game(clip.part.0, stage)?;
        }
        let m = g.real();
        if m.phase() == Phase::Ready || m.is_over() || m.clock() != clock {
            return Err(format!("frame {}: the match does not run at clock {clock}", i + 1));
        }
        out.push(g.clone());
        for _ in 0..FRAME_EVERY {
            play_tick(&mut g, stage);
        }
    }
    Ok(out)
}

fn frame_file(i: u32) -> String {
    format!("frame_{:03}.png", i + 1)
}

/// The frames of the clip in words, for the list file and the summary (G32 2.4).
fn frames_line(clip: &ClipPlan) -> String {
    let last = clip.clock_of(clip.frames - 1);
    let cut_from = (0..clip.frames).map(|i| clip.clock_of(i)).max().unwrap_or(clip.first);
    format!(
        "{} of {} x {}; step = match clock of the default seed with the Ideal autoplayer; the part of the match from clock {} up to {} (not in it), every second clock; the first frame, the poster, is at clock {}; a scripted player (the Ideal autoplayer) presses; the frames go from clock {} to {}, then from {} to {}; the one cut is between {} and {}; the clock after the last frame is {}, the first frame again",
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
        "# cover: {} x {}; step = match clock of the default seed with the Ideal autoplayer; {}",
        COVER_SIZE.0,
        COVER_SIZE.1,
        if given { "given with --cover-step" } else { "40 ticks before the first arrival" }
    )
    .unwrap();
    writeln!(s, "file\tgame\tlanguage\tstep\tseed").unwrap();
    for i in 0..clip.frames {
        writeln!(s, "{}\t{GAME}\t{language}\t{}\t{DEFAULT_SEED}", frame_file(i), clip.clock_of(i)).unwrap();
    }
    writeln!(s, "{COVER_FILE}\t{GAME}\t{language}\t{cover_step}\t{DEFAULT_SEED}").unwrap();
    s
}

/// Everything the window part needs, worked out before the window opens.
struct Job {
    args: Args,
    clip: ClipPlan,
    /// The game at the clock of each frame, and at the clock after the last one.
    games: Vec<Game>,
    cover_step: u32,
    cover: Game,
}

fn prepare(args: &[String]) -> Result<Job, String> {
    let args = parse_args(args, built_language())?;
    prepare_folder(&args.folder)?;
    let stage = Stage::new(Materials::built_in().rig()?);
    let clip = clip_plan();
    let games = clip_games(&clip, &stage)?;
    let cover_step = match args.cover_step {
        Some(s) => s,
        None => default_cover_step()?,
    };
    let cover = cover_game(cover_step, &stage)?;
    Ok(Job { args, clip, games, cover_step, cover })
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
    writeln!(out, "{}", place::frame_line("after the move", None)).unwrap();

    let text = Text::load();
    let fm = FontMetrics::built_in();
    let art = Art::load();
    let words = Words::active();
    let dir = job.args.folder.clone();
    let mut lowest = 255u8;
    let mut one_colour: Vec<String> = Vec::new();

    // The frames: the running match at the clock of each frame (G32 2.2 and 2.3).
    let first = frame(&job.games[0], &art.stage, &words, &fm);
    for _ in 0..WARM_FRAMES {
        draw_frame(&art, &text, &fm, &first);
        next_frame().await;
    }
    for i in 0..job.clip.frames {
        if over_time() {
            fail(&format!("not done after {TIME_LIMIT} s, at frame {}", i + 1));
        }
        draw_frame(&art, &text, &fm, &frame(&job.games[i as usize], &art.stage, &words, &fm));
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
        next_frame().await;
    }
    let after = &job.games[job.clip.frames as usize];
    let again = format!("{:?}", frame(after, &art.stage, &words, &fm)) == format!("{first:?}");

    // The cover: the window is made 1280 x 720, then the match is drawn at that size.
    let resized = place::set_inside(f64::from(COVER_SIZE.0), f64::from(COVER_SIZE.1));
    if let Some((left, top)) = job.args.place {
        place::move_to(left, top);
    }
    let cover = frame(&job.cover, &art.stage, &words, &fm);
    let mut waited = 0;
    while place::inside_size() != COVER_SIZE {
        if !resized || waited >= SIZE_WAIT_FRAMES || over_time() {
            let (w, h) = place::inside_size();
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
    writeln!(out, "frames: {}", frames_line(c)).unwrap();
    writeln!(out, "the drawing at the clock after the last frame equals the first frame: {}", if again { "yes" } else { "NO" }).unwrap();
    writeln!(out, "cover: {} x {} at match clock {} (waited {waited} frames for the size)", COVER_SIZE.0, COVER_SIZE.1, job.cover_step).unwrap();
    writeln!(out, "lowest alpha read back from all {} PNGs: {lowest}; pictures of one colour: {}", c.frames + 1, one_colour.len()).unwrap();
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
    use gold_keeper::rules::Event;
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

    /// G32 check 1: the plan of the frames.
    #[test]
    fn the_frames_go_around_the_part_from_the_poster() {
        let c = clip_plan();
        let clocks: Vec<u32> = (0..c.frames).map(|i| c.clock_of(i)).collect();
        assert_eq!(c.frames, 108);
        assert_eq!(clocks[0], 346, "the first frame, the poster");
        // Every even clock of the part once, and no other.
        let mut sorted = clocks.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (288..504).filter(|c| c % 2 == 0).collect::<Vec<u32>>());
        // Two clocks after the one before, apart from the one cut.
        let cuts: Vec<(u32, u32)> = clocks.windows(2).filter(|w| w[1] != w[0] + 2).map(|w| (w[0], w[1])).collect();
        assert_eq!(cuts, [(502, 288)]);
        assert_eq!(clocks[c.frames as usize - 1] + 2, clocks[0], "the last frame is two clocks before the first");
        assert_eq!(c.after_last(), clocks[0]);
        println!("G32 check 1: {} frames, the first at clock {}, the last at clock {}, the cut from {} to {}", c.frames, clocks[0], clocks[c.frames as usize - 1], cuts[0].0, cuts[0].1);
    }

    /// G32 check 2: every frame is the drawing of the running match at its clock, the same as
    /// the cover at that clock, without anything of the start screen, and the match runs.
    #[test]
    fn every_frame_is_the_running_match_at_its_clock() {
        let c = clip_plan();
        let stage = stage();
        let fm = FontMetrics::built_in();
        let words = Words::active();
        let games = clip_games(&c, &stage).unwrap();
        assert_eq!(games.len() as u32, c.frames + 1);
        for i in 0..c.frames {
            let g = &games[i as usize];
            let clock = c.clock_of(i);
            let m = g.real();
            assert_eq!(m.clock(), clock, "frame {}", i + 1);
            assert!(!m.is_over() && m.phase() != Phase::Over && m.phase() != Phase::Ready, "frame {}: the match runs", i + 1);
            assert!(g.preview().is_none());
            let f = frame(g, &stage, &words, &fm);
            let cover = cover_game(clock, &stage).unwrap();
            assert_eq!(format!("{f:?}"), format!("{:?}", frame(&cover, &stage, &words, &fm)), "frame {}: the cover at clock {clock}", i + 1);
            assert_eq!(format!("{f:?}"), format!("{:?}", match_frame(g, &stage, &words, &fm)), "frame {}: the drawing of the match", i + 1);
            assert_eq!(f.dark, 0.0, "frame {}: no dark layer", i + 1);
            assert!(f.boxes.is_empty(), "frame {}: no start box", i + 1);
            assert!(f.press_dot.is_none(), "frame {}: no press dot", i + 1);
            assert!(
                f.texts.iter().all(|t| !["tag_preview", "band_start", "start_1", "start_2", "start_line"].contains(&t.key)),
                "frame {}: no word of the preview or the start box",
                i + 1
            );
        }
        // The clock after the last frame draws the first frame again.
        let after = frame(&games[c.frames as usize], &stage, &words, &fm);
        assert_eq!(format!("{after:?}"), format!("{:?}", frame(&games[0], &stage, &words, &fm)));
    }

    /// G32 check 3: in the part of the match there is one press, at clock 366 with 59 gold; the
    /// kept gold is 0 in every frame before clock 444 and 59 from the frame at 444 on; no sortie
    /// of the part is lost.
    #[test]
    fn the_part_holds_one_press_and_the_gold_comes_home() {
        let c = clip_plan();
        let stage = stage();
        let games = clip_games(&c, &stage).unwrap();
        // The match at the end of the part: what the rules keep for each press and recall.
        let end = cover_game(PART_END, &stage).unwrap();
        let m = end.real();
        let presses: Vec<u32> = m.presses().iter().filter(|p| p.phase != Phase::Ready && (PART_START..PART_END).contains(&p.tick)).map(|p| p.tick).collect();
        assert_eq!(presses, [366], "the presses in the part");
        let recall = m.recalls().iter().find(|r| r.press_tick == 366).expect("the press at 366 is a recall");
        assert_eq!(recall.gold, 59, "the carried gold at the press");
        // The kept gold, from the score of the match at each frame.
        let mut sorties = Vec::new();
        for i in 0..c.frames {
            let g = &games[i as usize];
            let clock = c.clock_of(i);
            let want = if clock < 444 { 0 } else { 59 };
            assert_eq!(g.real().score(), want, "the kept gold at clock {clock}");
            sorties.push(g.real().sortie());
        }
        sorties.sort_unstable();
        sorties.dedup();
        // No sortie of the part is lost: no hunter reaches it and none runs out.
        let lost: Vec<_> = m
            .events()
            .iter()
            .filter(|(_, e)| matches!(e, Event::Reached { sortie, .. } | Event::Expired { sortie, .. } if sorties.contains(sortie)))
            .collect();
        assert!(lost.is_empty(), "lost in the sorties {sorties:?} of the part: {lost:?}");
        let before: Vec<u32> = (0..c.frames).map(|i| c.clock_of(i)).filter(|k| *k < 444).collect();
        println!(
            "G32 check 3: presses in the part {presses:?}; the recall at clock {} with {} gold, outcome {:?}; kept gold 0 at the {} frames before clock 444, 59 at the {} frames from 444; sorties of the part {sorties:?}, none lost",
            recall.press_tick,
            recall.gold,
            recall.outcome,
            before.len(),
            c.frames as usize - before.len()
        );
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

    /// G32 check 4: one row for each frame with its match clock, and the row of the cover as
    /// before.
    #[test]
    fn the_list_file_names_every_frame_with_its_match_clock() {
        let c = clip_plan();
        let step = default_cover_step().unwrap();
        let language = built_language();
        let list = list_file(language, &c, step, false);
        println!("G32 check 4, the list file of the {language} build:\n{list}");
        let rows: Vec<&str> = list.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(rows[0], "file\tgame\tlanguage\tstep\tseed");
        assert_eq!(rows.len() as u32, 1 + c.frames + 1);
        for i in 0..c.frames {
            assert_eq!(rows[1 + i as usize], format!("frame_{:03}.png\tgold-keeper\t{language}\t{}\t1207", i + 1, c.clock_of(i)));
        }
        assert_eq!(rows[1], format!("frame_001.png\tgold-keeper\t{language}\t346\t1207"));
        assert_eq!(rows[c.frames as usize], format!("frame_108.png\tgold-keeper\t{language}\t344\t1207"));
        let comment = list.lines().find(|l| l.starts_with("# frames:")).unwrap();
        for part in ["default seed with the Ideal autoplayer", "from clock 288 up to 504", "is at clock 346", "a scripted player", "the one cut is between 502 and 288"] {
            assert!(comment.contains(part), "the comment on the frames names {part:?}: {comment}");
        }
        assert!(!list.contains("loop") && !list.contains("start screen"));
        assert_eq!(rows[rows.len() - 1], format!("cover.png\tgold-keeper\t{language}\t{step}\t1207"));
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
