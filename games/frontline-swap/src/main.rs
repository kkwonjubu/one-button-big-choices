//! Frontline Swap in a window, with the default seed (docs/spec/G8_frontline_swap_match_input.md,
//! docs/spec/G9_frontline_swap_view.md and docs/spec/G10a_frontline_swap_words_sound.md). Space,
//! a left click or a touch anywhere is the one button. Before the first match the Ready screen
//! shows the preview. The board is drawn with the imported pictures and the words of this build:
//! English by default, Korean with `--features korean`. When a picture or a sound cannot be
//! loaded the game goes on without it.

use std::path::PathBuf;

use frontline_swap::board::screen::{loading_label, screen, Talk};
use frontline_swap::board::sound::{sounds, Player, FILES};
use frontline_swap::board::view::{art_dir, load_art, Clip, Look};
use frontline_swap::board::words::Words;
use frontline_swap::board::{SCREEN_H, SCREEN_W};
use frontline_swap::control::{Buttons, Control};
use frontline_swap::window::{draw_alone, draw_pictures, exit_on_panic, ArtTextures, Digits, InputEvents};
use frontline_swap::{Match, DEFAULT_SEED};
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;

fn conf() -> Conf {
    // Before the window opens: a panic ends the program with exit code 1, never an abort.
    exit_on_panic();
    Conf {
        window_title: Words::active().text("title", &[]),
        window_width: SCREEN_W as i32,
        window_height: SCREEN_H as i32,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
}

/// The imported sounds of G1.
fn sound_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../materials/sound")
}

#[macroquad::main(conf)]
async fn main() {
    let words = Words::active();
    // All digits and letters are baked once while loading, before anything is drawn.
    let mut digits = Digits::load();
    draw_alone(&loading_label(&words, digits.sheets().layout()), &mut digits);
    next_frame().await;

    // The pictures are read and sent to the graphics card once; so are the sounds. A file that
    // does not load is left out.
    let loaded = load_art(&art_dir());
    for problem in &loaded.problems {
        eprintln!("not loaded: {problem}");
    }
    let art = ArtTextures::upload(&loaded);
    drop(loaded);
    let mut sound_files: Vec<Option<Sound>> = Vec::new();
    for file in FILES {
        let sound = match std::fs::read(sound_dir().join(file)) {
            Ok(bytes) => load_sound_from_bytes(&bytes).await.ok(),
            Err(_) => None,
        };
        if sound.is_none() {
            eprintln!("not loaded: sound {file}");
        }
        sound_files.push(sound);
    }
    let run = art.art.clip(Clip::HunterRun).cloned();

    let mut input = InputEvents::new();
    let mut buttons = Buttons::new();
    let mut control = Control::new(DEFAULT_SEED);
    let mut look = Look::new();
    let mut talk = Talk::new();
    let mut player = Player::new();
    loop {
        let presses = buttons.frame(&input.take());
        let seconds = f64::from(get_frame_time());
        let (before, replays) = (control.real().clone(), control.replays());
        control.frame(seconds, &presses);
        look.frame(seconds, &control);
        talk.frame(&look, &control);
        // A new match made ready in this frame starts from its own Ready state.
        let before = if control.replays() != replays { Match::new(control.seed()) } else { before };
        let cues = sounds(&before, control.real(), run.as_ref());
        for (file, volume) in player.due(look.tick(), &cues) {
            if let Some(Some(s)) = sound_files.get(file.index()) {
                play_sound(s, PlaySoundParams { looped: false, volume: volume as f32 });
            }
        }
        let pictures = screen(&control, &look, &talk, &art.art, digits.sheets().layout(), &words);
        draw_pictures(&pictures, &art, &mut digits);
        next_frame().await;
    }
}
