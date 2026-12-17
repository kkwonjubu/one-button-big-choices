//! Gold Keeper in a window or in the browser, with the default seed. Space, a left click or a
//! touch anywhere is the one button; the name keypad also takes letter and digit keys,
//! Backspace and Enter. English words by default; build with `--features korean` for Korean.
//! The native program keeps scores in memory for the run; the web build keeps them in the
//! page's local storage and loads its materials from `assets/`. The web page is part of the
//! booth set of G11: the GAMES button (or Esc), the idle return and the shared name; the native
//! window has none of these.

use gold_keeper::font::FontMetrics;
use gold_keeper::keypad::KeyIn;
use gold_keeper::render::{draw_frame, draw_games_button, draw_loading, draw_upright, Art, Text};
use gold_keeper::web::booth::games_button;
use gold_keeper::sheet::P2;
use gold_keeper::upright::upright_screen;
use gold_keeper::web::{to_virtual, FrameInput, Materials, Page};
use gold_keeper::words::Words;
use gold_keeper::DEFAULT_SEED;
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;

fn conf() -> Conf {
    // Before the window opens: a panic ends the program with exit code 1, never an abort.
    #[cfg(not(target_arch = "wasm32"))]
    gold_keeper::render::exit_on_panic();
    Conf {
        window_title: Words::active().text("title", &[]),
        window_width: 1280,
        window_height: 720,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
}

/// The input of this frame. A touch also moves the engine's mouse, so taps come from the
/// touches when there are any and from the mouse otherwise.
fn frame_input() -> FrameInput {
    let (w, h) = (f64::from(screen_width()), f64::from(screen_height()));
    let started: Vec<P2> = touches()
        .iter()
        .filter(|t| t.phase == TouchPhase::Started)
        .map(|t| to_virtual(P2::new(f64::from(t.position.x), f64::from(t.position.y)), w, h))
        .collect();
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let taps = if !started.is_empty() {
        started.clone()
    } else if clicked {
        let (x, y) = mouse_position();
        vec![to_virtual(P2::new(f64::from(x), f64::from(y)), w, h)]
    } else {
        Vec::new()
    };
    let space = is_key_pressed(KeyCode::Space);
    let enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
    let mut keys = Vec::new();
    while let Some(c) = get_char_pressed() {
        if c.is_ascii_alphanumeric() {
            keys.push(KeyIn::Char(c));
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        keys.push(KeyIn::Backspace);
    }
    if space || enter {
        keys.push(KeyIn::Accept);
    }
    // For the idle count: a key going down, a mouse button or a finger down or held.
    let held = [MouseButton::Left, MouseButton::Right, MouseButton::Middle].into_iter().any(is_mouse_button_down);
    let active = !get_keys_pressed().is_empty() || held || !touches().is_empty();
    FrameInput {
        press: space || clicked || !started.is_empty(),
        taps,
        keys,
        enter,
        escape: is_key_pressed(KeyCode::Escape),
        active,
    }
}

/// The page-change script carries out what the booth asks: write or clear the shared name, and
/// change the page.
#[cfg(target_arch = "wasm32")]
fn booth_work(page: &mut Page<gold_keeper::web::browser::WebStore>) {
    use gold_keeper::board::Store;
    use gold_keeper::web::booth::{browser, BoothOut, NAME_KEY};
    for out in page.booth_out() {
        match out {
            BoothOut::WriteName(name) => page.store_mut().set(NAME_KEY, &name),
            BoothOut::ClearName => browser::remove(NAME_KEY),
            BoothOut::Go(address) => {
                browser::go(&address);
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

#[cfg(target_arch = "wasm32")]
fn now_ms() -> u64 {
    gold_keeper::web::browser::now_ms()
}

#[cfg(not(target_arch = "wasm32"))]
async fn load() -> (Materials, Text, FontMetrics) {
    let mats = Materials::built_in();
    let fm = FontMetrics::parse(&mats.font).expect("the font has its tables");
    let text = Text::from_font(&mats.font);
    draw_loading(&text, &fm, &Words::active());
    next_frame().await;
    (mats, text, fm)
}

#[cfg(target_arch = "wasm32")]
async fn load() -> (Materials, Text, FontMetrics) {
    let font = macroquad::file::load_file(&format!("assets/{}", gold_keeper::web::FONT_FILE))
        .await
        .expect("assets/font loads");
    let fm = FontMetrics::parse(&font).expect("the font has its tables");
    let text = Text::from_font(&font);
    draw_loading(&text, &fm, &Words::active());
    next_frame().await;
    let mats = Materials::fetch("assets/", font).await.expect("the assets load");
    (mats, text, fm)
}

#[macroquad::main(conf)]
async fn main() {
    let words = Words::active();
    let (mats, text, fm) = load().await;
    let art = Art::from_materials(&mats);
    let mut sounds: Vec<Option<Sound>> = Vec::new();
    for bytes in &mats.sounds {
        sounds.push(load_sound_from_bytes(bytes).await.ok());
    }
    #[cfg(not(target_arch = "wasm32"))]
    let store = gold_keeper::board::MapStore::new();
    #[cfg(not(target_arch = "wasm32"))]
    let mut page = Page::new(DEFAULT_SEED, store);
    #[cfg(target_arch = "wasm32")]
    let mut page = Page::with_booth(DEFAULT_SEED, gold_keeper::web::browser::WebStore);
    // The idle time of the booth starts from 0 at the ready signal of the page shell (G12).
    #[cfg(target_arch = "wasm32")]
    page.hold_idle(true);
    #[cfg(target_arch = "wasm32")]
    let mut ready = gold_keeper::web::shell::ReadySignal::new();
    let button = games_button(&words);
    loop {
        let (w, h) = (f64::from(screen_width()), f64::from(screen_height()));
        let input = frame_input();
        #[cfg(target_arch = "wasm32")]
        if gold_keeper::web::booth::browser::reset_seen() {
            page.next_player();
        }
        let cues = page.frame(f64::from(get_frame_time()), w, h, &input, &art.stage, now_ms());
        #[cfg(target_arch = "wasm32")]
        booth_work(&mut page);
        for cue in cues {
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
        if page.upright() {
            draw_upright(&text, &fm, &upright_screen(w, h, &words));
        } else {
            draw_frame(&art, &text, &fm, &page.frame_state(&art.stage, &words, &fm));
            if page.games_button_shown() {
                draw_games_button(&text, &fm, &button);
            }
        }
        // Every material is in before this loop; the preview (or the upright screen in its
        // place) is the screen it starts on.
        #[cfg(target_arch = "wasm32")]
        if ready.after_frame(true, gold_keeper::web::shell::drawn(page.upright(), page.game().preview().is_some())) {
            let help_stays = gold_keeper::web::shell::browser::ready();
            page.hold_idle(help_stays);
        }
        next_frame().await;
    }
}
