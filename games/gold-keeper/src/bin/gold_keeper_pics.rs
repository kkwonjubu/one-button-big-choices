//! Picture check of the play view (G4 spec, acceptance check 5). Runs to its end without a
//! hand on it: one window without sound opens for a short time, draws the named ticks of the
//! default seed with the Ideal and LateThenIdeal autoplayers, writes one PNG per tick into
//! the folder given as the first argument (outside the repository), and closes by itself.
//!
//! `cargo run --release -p gold_keeper --bin gold_keeper_pics -- <out-folder> [<left> <top>]`
//!
//! The two optional numbers place the window: its left and top in points, counted from the
//! top left corner of the main screen with y downwards (negative numbers are allowed). On
//! macOS the window is moved before anything else happens, and the frame read back from the
//! window goes into `summary.txt`. Without the two numbers the window stays where it opens.

use std::fmt::Write as _;
use std::path::PathBuf;

use gold_keeper::render::{distinct_colours, draw_view, flip_rows, Art};
use gold_keeper::view::{layout, view_state, SCREEN_H, SCREEN_W};
use gold_keeper::{Autoplayer, Match, Phase, Plan, DEFAULT_SEED};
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
type Frame = (f64, f64, f64, f64);

#[cfg(target_os = "macos")]
mod place {
    use super::Frame;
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
    pub fn frame() -> Option<Frame> {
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
    use super::Frame;

    pub fn move_to(_left: f64, _top: f64) -> bool {
        false
    }

    pub fn frame() -> Option<Frame> {
        None
    }
}

/// One summary line for the window frame read back, with a clear note when it lies further
/// than the tolerance from the place asked for.
fn frame_line(when: &str, asked: Option<(f64, f64)>, frame: Option<Frame>) -> String {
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

/// The named ticks of one autoplayer: the first tick of each phase, ticks 0 and 70,
/// warning + 30 and arrival - 1 of the first sortie.
fn snapshots(player: Autoplayer) -> Vec<(String, Match)> {
    let first = Plan::new(DEFAULT_SEED, 1);
    let named = [
        (0, "tick0".to_string()),
        (70, "tick70".to_string()),
        (60 + first.warning + 30, "warning_plus_30".to_string()),
        (60 + first.arrival - 1, "arrival_minus_1".to_string()),
    ];
    let mut out = Vec::new();
    let mut m = Match::new(DEFAULT_SEED);
    let mut seen_phases = vec![Phase::Ready];
    out.push(("first_Ready".to_string(), m.clone()));
    let mut taken = [false; 4];
    while !m.is_over() {
        let p = player.presses(&m);
        m.step(p);
        if !seen_phases.contains(&m.phase()) {
            seen_phases.push(m.phase());
            out.push((format!("first_{:?}", m.phase()), m.clone()));
        }
        for (i, (tick, name)) in named.iter().enumerate() {
            if !taken[i] && m.clock() == *tick && m.phase() != Phase::Ready {
                taken[i] = true;
                out.push((name.clone(), m.clone()));
            }
        }
    }
    out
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
    let art = Art::load();
    let mut jobs = Vec::new();
    for player in [Autoplayer::Ideal, Autoplayer::LateThenIdeal] {
        for (name, m) in snapshots(player) {
            jobs.push((format!("{}_{:02}_{}", player.name(), jobs.len(), name), m));
        }
    }
    let mut summary = String::new();
    let inside = layout::panels().iter().all(|(_, (x, y, w, h))| {
        *x >= 0.0 && *y >= 0.0 && x + w <= SCREEN_W && y + h <= SCREEN_H
    });
    writeln!(
        summary,
        "screen {}x{}; panels inside 1280x720: {inside}",
        screen_width(),
        screen_height()
    )
    .unwrap();
    match asked {
        Some(_) if moved => writeln!(summary, "window place asked: moved").unwrap(),
        Some(_) => writeln!(summary, "window place asked: NOT moved (no window found)").unwrap(),
        None => writeln!(summary, "window place: not asked").unwrap(),
    }
    writeln!(summary, "{frame_after_move}").unwrap();
    let start = get_time();
    let mut warm = 0;
    let mut next = 0;
    let mut empty = 0;
    while next < jobs.len() && get_time() - start < TIME_LIMIT {
        let (name, m) = &jobs[next];
        draw_view(&art, &view_state(m, &art.stage));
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
            let path = dir.join(format!("{name}.png"));
            img.export_png(path.to_str().expect("path"));
            writeln!(
                summary,
                "{name}.png clock={} phase={:?} size={}x{} colours={} {}",
                m.clock(),
                m.phase(),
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
    writeln!(
        summary,
        "pictures {}/{}; empty {empty}; seconds {:.1}",
        next,
        jobs.len(),
        get_time() - start
    )
    .unwrap();
    writeln!(summary, "{}", frame_line("at the end", asked, place::frame())).unwrap();
    std::fs::write(dir.join("summary.txt"), &summary).expect("summary");
    print!("{summary}");
}
