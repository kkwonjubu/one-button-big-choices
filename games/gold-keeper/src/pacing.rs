//! Real time to fixed ticks (G4 spec, section 1.1). No window here, so it can be tested.

/// Length of one tick in seconds.
pub const TICK_SECONDS: f64 = 1.0 / 60.0;
/// The most real time one frame may add; time above it is dropped.
pub const MAX_FRAME_SECONDS: f64 = 0.1;

/// Gathers real time and presses and hands out ticks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pacer {
    /// Real time gathered and not yet turned into a tick, in seconds.
    gathered: f64,
    /// A press that no tick has taken yet.
    pending_press: bool,
}

impl Pacer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add one frame of `dt` seconds in which the button was pressed (`pressed`) or not.
    /// Returns the ticks to run now, each with whether it takes a press. Every full 1/60 s is
    /// one tick; the rest waits for the next frame. A press waits for the next tick, and a
    /// tick takes at most one press.
    pub fn frame(&mut self, dt: f64, pressed: bool) -> Vec<bool> {
        if pressed {
            self.pending_press = true;
        }
        let dt = if dt.is_finite() { dt.clamp(0.0, MAX_FRAME_SECONDS) } else { 0.0 };
        self.gathered += dt;
        let mut ticks = Vec::new();
        // A tiny margin keeps sums like 3 x (1/180) from falling short by rounding.
        while self.gathered + 1e-9 >= TICK_SECONDS {
            self.gathered -= TICK_SECONDS;
            ticks.push(std::mem::take(&mut self.pending_press));
        }
        if self.gathered < 0.0 {
            self.gathered = 0.0;
        }
        ticks
    }

    /// Whether a press is waiting for the next tick.
    pub fn press_waiting(&self) -> bool {
        self.pending_press
    }

    /// Real time gathered toward the next tick, in seconds.
    pub fn gathered(&self) -> f64 {
        self.gathered
    }
}
