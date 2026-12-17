//! Frontline Swap in a window, with the default seed (docs/spec/G8_frontline_swap_match_input.md
//! and docs/spec/G9_frontline_swap_view.md). Space, a left click or a touch anywhere is the one
//! button. Before the first match the Ready screen shows the preview. The board is drawn with
//! the imported pictures; when a file cannot be loaded the game goes on as G9 section 1 says.

use frontline_swap::board::view::{art_dir, load_art, picture_board, Look};
use frontline_swap::board::{View, SCREEN_H, SCREEN_W};
use frontline_swap::control::{Buttons, Control};
use frontline_swap::window::{draw_pictures, exit_on_panic, ArtTextures, Digits, InputEvents};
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
    // All digits and letters are baked once while loading, before anything is drawn; the
    // pictures are read and sent to the graphics card once.
    let mut digits = Digits::load();
    let loaded = load_art(&art_dir());
    for problem in &loaded.problems {
        eprintln!("not loaded: {problem}");
    }
    let art = ArtTextures::upload(&loaded);
    drop(loaded);
    let mut input = InputEvents::new();
    let mut buttons = Buttons::new();
    let mut control = Control::new(DEFAULT_SEED);
    let mut look = Look::new();
    loop {
        let presses = buttons.frame(&input.take());
        let seconds = f64::from(get_frame_time());
        control.frame(seconds, &presses);
        look.frame(seconds, &control);
        let pictures = picture_board(View::of(&control), &look, &art.art, digits.sheets().layout());
        draw_pictures(&pictures, &art, &mut digits);
        next_frame().await;
    }
}
