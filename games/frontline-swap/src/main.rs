//! Frontline Swap in a window, with the default seed (docs/spec/G8_frontline_swap_match_input.md).
//! Space, a left click or a touch anywhere is the one button. Before the first match the Ready
//! screen shows the preview; the board is drawn with plain shapes and digits.

use frontline_swap::board::{board, View, SCREEN_H, SCREEN_W};
use frontline_swap::control::{Buttons, Control};
use frontline_swap::window::{draw_board, exit_on_panic, Digits, InputEvents};
use frontline_swap::DEFAULT_SEED;
use macroquad::prelude::*;

fn conf() -> Conf {
    // Before the window opens: a panic ends the program with exit code 1, never an abort.
    exit_on_panic();
    Conf {
        window_title: "Frontline Swap".to_string(),
        window_width: SCREEN_W as i32,
        window_height: SCREEN_H as i32,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    // All digits are baked once while loading, before anything is drawn.
    let mut digits = Digits::load();
    let mut input = InputEvents::new();
    let mut buttons = Buttons::new();
    let mut control = Control::new(DEFAULT_SEED);
    loop {
        let presses = buttons.frame(&input.take());
        control.frame(f64::from(get_frame_time()), &presses);
        draw_board(&board(View::of(&control)), &mut digits);
        next_frame().await;
    }
}
