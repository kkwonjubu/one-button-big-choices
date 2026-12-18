//! The place and size of the window of the two picture programs and the two capture commands
//! (docs/spec/G22_start_band_result_window_code.md, 2.3): the one place that all four use.
//!
//! It is for the desktop build only: the root of the crate names this file under
//! `#[cfg(not(target_arch = "wasm32"))]`, so nothing of it comes into a `.wasm` file.
//!
//! Places are in points, counted from the top left corner of the main screen with y downwards
//! (negative numbers are allowed). On macOS the window is moved and sized through AppKit; on other
//! systems it is not moved, its inside size is asked of the engine, and its frame is not readable.

use macroquad::window::{screen_height, screen_width};

/// The frame of a window: left, top (y downwards from the top of the main screen), width and
/// height in points.
pub type Frame = (f64, f64, f64, f64);

/// A window place further than this from the one asked for is reported in the summary.
pub const PLACE_TOLERANCE: f64 = 40.0;

#[cfg(target_os = "macos")]
mod system {
    use super::Frame;
    use macroquad::miniquad::native::apple::frameworks::{class, msg_send, sel, sel_impl, NSPoint, NSRect, NSSize, ObjcId};

    /// The window of the engine's view and the height of the first screen of `NSScreen screens`,
    /// from whose bottom AppKit counts y upwards.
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

    pub fn frame() -> Option<Frame> {
        let (window, height) = window_and_height()?;
        // SAFETY: as above.
        let f: NSRect = unsafe { msg_send![window, frame] };
        Some((f.origin.x, height - (f.origin.y + f.size.height), f.size.width, f.size.height))
    }
}

#[cfg(not(target_os = "macos"))]
mod system {
    use super::Frame;

    pub fn move_to(_left: f64, _top: f64) -> bool {
        false
    }

    pub fn set_inside(width: f64, height: f64) -> bool {
        macroquad::window::request_new_screen_size(width as f32, height as f32);
        true
    }

    pub fn frame() -> Option<Frame> {
        None
    }
}

/// Puts the top left corner of the window at (left, top). False when no window was found (or on
/// a system where the window cannot be moved).
pub fn move_to(left: f64, top: f64) -> bool {
    system::move_to(left, top)
}

/// Makes the inside of the window `width` x `height` points; the engine hears of it as a resize
/// of the window.
pub fn set_inside(width: f64, height: f64) -> bool {
    system::set_inside(width, height)
}

/// The frame of the window as it is now, where the system lets it be read.
pub fn frame() -> Option<Frame> {
    system::frame()
}

/// The inside of the window in px, as the engine has it now.
pub fn inside_size() -> (u32, u32) {
    (screen_width() as u32, screen_height() as u32)
}

/// The optional window place of the picture programs: the arguments at `at` and `at + 1` of the
/// command line, left and top. Ends the program with a panic when one is not a number.
pub fn asked_place(args: &[String], at: usize) -> Option<(f64, f64)> {
    match (args.get(at), args.get(at + 1)) {
        (Some(left), Some(top)) => Some((
            left.parse().expect("the left of the window is a number"),
            top.parse().expect("the top of the window is a number"),
        )),
        _ => None,
    }
}

/// One summary line for the frame of the window as it is now. With a place asked for, the line
/// gives it too, with a clear note when the frame lies further than `PLACE_TOLERANCE` from it.
pub fn frame_line(when: &str, asked: Option<(f64, f64)>) -> String {
    let Some((x, y, w, h)) = frame() else {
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
