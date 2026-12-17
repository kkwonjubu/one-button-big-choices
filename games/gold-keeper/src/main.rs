//! Gold Keeper in a window: one match with the default seed. Space, a left click or a touch
//! anywhere is the one button. Labels are placeholders until G5.

use gold_keeper::pacing::Pacer;
use gold_keeper::render::{draw_view, Art};
use gold_keeper::view::view_state;
use gold_keeper::{Match, DEFAULT_SEED};
use macroquad::prelude::*;

fn conf() -> Conf {
    Conf {
        window_title: "Gold Keeper".to_string(),
        window_width: 1280,
        window_height: 720,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
}

/// Whether the one button went down in this frame: Space (no key repeat), the left mouse
/// button, or a new touch.
fn pressed_this_frame() -> bool {
    is_key_pressed(KeyCode::Space)
        || is_mouse_button_pressed(MouseButton::Left)
        || touches().iter().any(|t| t.phase == TouchPhase::Started)
}

#[macroquad::main(conf)]
async fn main() {
    let art = Art::load();
    let mut m = Match::new(DEFAULT_SEED);
    let mut pacer = Pacer::new();
    loop {
        let pressed = pressed_this_frame();
        for press in pacer.frame(f64::from(get_frame_time()), pressed) {
            m.step(press);
        }
        draw_view(&art, &view_state(&m, &art.stage));
        next_frame().await;
    }
}
