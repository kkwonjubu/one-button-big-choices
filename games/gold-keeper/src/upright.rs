//! The upright phone (G6 section 7): while the window is taller than it is wide the match does
//! not run, input is dropped and a black screen asks to turn the phone. Pure: the gate turns
//! window size and frame time into the time the game may use, and the screen is a list of
//! shapes in window pixels.

use crate::font::Align;
use crate::screens::{Rgba, TextItem, GOLD, WHITE};
use crate::sheet::P2;
use crate::words::{has_hangul, Words};

/// Whether a window of this size is upright (taller than it is wide).
pub fn is_upright(width: f64, height: f64) -> bool {
    height > width
}

/// Holds the game while the window is upright.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UprightGate {
    paused: bool,
}

impl UprightGate {
    pub fn new() -> Self {
        Self::default()
    }

    /// One frame of `dt` seconds at this window size: `None` while upright (no time is added
    /// and the input of the frame is dropped), otherwise the time to add, which is 0 on the
    /// first frame after the window turned back, so no ticks pile up from the pause.
    pub fn frame(&mut self, width: f64, height: f64, dt: f64) -> Option<f64> {
        if is_upright(width, height) {
            self.paused = true;
            None
        } else if self.paused {
            self.paused = false;
            Some(0.0)
        } else {
            Some(dt)
        }
    }

    /// Whether the last frame was upright.
    pub fn paused(&self) -> bool {
        self.paused
    }
}

/// One shape of the upright screen, in window pixels.
#[derive(Clone, Debug, PartialEq)]
pub enum UprightShape {
    /// A line through the points, `width` thick.
    Lines { points: Vec<P2>, width: f64, colour: Rgba },
    /// A filled triangle.
    Triangle { points: [P2; 3], colour: Rgba },
}

/// What the upright screen shows: shapes on black, then the word.
#[derive(Clone, Debug, PartialEq)]
pub struct UprightScreen {
    pub shapes: Vec<UprightShape>,
    pub word: TextItem,
}

/// The `rotate` word is 8% of the window width, at most this for Korean.
pub const KOREAN_ROTATE_MAX: f64 = 40.0;

/// The size of the `rotate` word in a window `width` wide.
pub fn rotate_size(width: f64, text: &str) -> f64 {
    let size = 0.08 * width;
    if has_hangul(text) {
        size.min(KOREAN_ROTATE_MAX)
    } else {
        size
    }
}

/// The outline of a phone: a rounded rectangle centred at `c`, closed.
fn phone(c: P2, w: f64, h: f64, r: f64) -> Vec<P2> {
    let mut pts = Vec::new();
    let corners = [
        (P2::new(c.x + w / 2.0 - r, c.y - h / 2.0 + r), -90.0),
        (P2::new(c.x + w / 2.0 - r, c.y + h / 2.0 - r), 0.0),
        (P2::new(c.x - w / 2.0 + r, c.y + h / 2.0 - r), 90.0),
        (P2::new(c.x - w / 2.0 + r, c.y - h / 2.0 + r), 180.0),
    ];
    for (centre, start) in corners {
        for i in 0..=6 {
            let a = (start + 90.0 * f64::from(i) / 6.0_f64).to_radians();
            pts.push(P2::new(centre.x + r * a.cos(), centre.y + r * a.sin()));
        }
    }
    pts.push(pts[0]);
    pts
}

/// The upright screen for a window of `width` x `height` pixels.
pub fn upright_screen(width: f64, height: f64, words: &Words) -> UprightScreen {
    let u = width;
    let cy = height * 0.42;
    let line = (u * 0.012).max(2.0);
    let (left, right) = (P2::new(u * 0.3, cy), P2::new(u * 0.7, cy));
    let (long, short) = (u * 0.30, u * 0.17);
    let mut shapes = vec![
        UprightShape::Lines { points: phone(left, short, long, u * 0.025), width: line, colour: WHITE },
        UprightShape::Lines { points: phone(right, long, short, u * 0.025), width: line, colour: WHITE },
    ];
    // A gold curved arrow over the gap, from the upright phone to the turned one.
    let centre = P2::new(u * 0.5, cy + u * 0.05);
    let r = u * 0.2;
    let (a0, a1) = (200f64.to_radians(), 330f64.to_radians());
    let arc: Vec<P2> = (0..=24)
        .map(|i| {
            let a = a0 + (a1 - a0) * f64::from(i) / 24.0;
            P2::new(centre.x + r * a.cos(), centre.y + r * a.sin())
        })
        .collect();
    let tip = arc[arc.len() - 1];
    // The arrow head points along the arc at its end.
    let dir = P2::new(-a1.sin(), a1.cos());
    let side = P2::new(-dir.y, dir.x);
    let head = u * 0.045;
    let back = tip.sub(dir.scale(head));
    shapes.push(UprightShape::Lines { points: arc[..arc.len() - 1].to_vec(), width: line * 1.3, colour: GOLD });
    shapes.push(UprightShape::Triangle {
        points: [tip.add(dir.scale(head * 0.6)), back.add(side.scale(head * 0.6)), back.sub(side.scale(head * 0.6))],
        colour: GOLD,
    });
    let text = words.text("rotate", &[]);
    let size = rotate_size(width, &text);
    let baseline = (cy + long / 2.0 + size * 1.6).min(height - size * 0.5);
    UprightScreen {
        shapes,
        word: TextItem {
            key: "rotate",
            text,
            size,
            colour: WHITE,
            x: width / 2.0,
            baseline,
            align: Align::Centre,
        },
    }
}
