//! Gold Keeper in a window, with the default seed. Space, a left click or a touch anywhere is
//! the one button. English words by default; build with `--features korean` for Korean.

use gold_keeper::font::FontMetrics;
use gold_keeper::pacing::Pacer;
use gold_keeper::render::{draw_frame, draw_loading, Art, Text};
use gold_keeper::screens::{frame, Game};
use gold_keeper::sound::SoundId;
use gold_keeper::words::Words;
use gold_keeper::DEFAULT_SEED;
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;

fn conf() -> Conf {
    Conf {
        window_title: Words::active().text("title", &[]),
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

/// The bytes of a sound file of `materials/sound/`.
fn sound_bytes(id: SoundId) -> &'static [u8] {
    match id {
        SoundId::Whoosh => include_bytes!("../../../materials/sound/whoosh.wav"),
        SoundId::Wind => include_bytes!("../../../materials/sound/wind.wav"),
        SoundId::Latch => include_bytes!("../../../materials/sound/latch.ogg"),
        SoundId::Click => include_bytes!("../../../materials/sound/click.ogg"),
        SoundId::Step(0) => include_bytes!("../../../materials/sound/step_0.wav"),
        SoundId::Step(1) => include_bytes!("../../../materials/sound/step_1.wav"),
        SoundId::Step(2) => include_bytes!("../../../materials/sound/step_2.wav"),
        SoundId::Step(3) => include_bytes!("../../../materials/sound/step_3.wav"),
        SoundId::Step(_) => include_bytes!("../../../materials/sound/step_4.wav"),
    }
}

#[macroquad::main(conf)]
async fn main() {
    let words = Words::active();
    let fm = FontMetrics::built_in();
    let text = Text::load();
    draw_loading(&text, &fm, &words);
    next_frame().await;

    let art = Art::load();
    let mut sounds: Vec<Option<Sound>> = Vec::new();
    for id in SoundId::ALL {
        sounds.push(load_sound_from_bytes(sound_bytes(id)).await.ok());
    }
    let mut game = Game::new(DEFAULT_SEED);
    let mut pacer = Pacer::new();
    loop {
        let pressed = pressed_this_frame();
        for press in pacer.frame(f64::from(get_frame_time()), pressed) {
            for cue in game.tick(press, &art.stage) {
                if let Some(s) = &sounds[cue.sound.index()] {
                    play_sound(
                        s,
                        PlaySoundParams {
                            looped: false,
                            volume: cue.volume as f32,
                        },
                    );
                }
            }
        }
        draw_frame(&art, &text, &fm, &frame(&game, &art.stage, &words, &fm));
        next_frame().await;
    }
}
