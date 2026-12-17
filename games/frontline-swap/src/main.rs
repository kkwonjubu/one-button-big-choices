//! Frontline Swap in a window or in the browser, with the default seed
//! (docs/spec/G8_frontline_swap_match_input.md, docs/spec/G9_frontline_swap_view.md,
//! docs/spec/G10a_frontline_swap_words_sound.md and docs/spec/G10b_frontline_swap_web_board.md).
//! Space, a left click or a touch anywhere is the one button; the name keypad also takes letter
//! and digit keys by their place, Backspace and Enter. Before the first match the Ready screen
//! shows the preview. English words by default, Korean with `--features korean`. When a
//! picture or a sound cannot be loaded the game goes on without it. In the window the scores
//! stay in memory for the run and the files are read from `materials/`; the web build keeps the
//! scores in the page's local storage and loads its files from `assets/`. The web page is part
//! of the booth set of docs/spec/G11_booth_flow.md: the GAMES button (or Esc), the idle return
//! and the shared name; the window has none of these.

use frontline_swap::board::screen::{loading_label, page_screen, Talk};
use frontline_swap::board::sound::{sounds, Player, FILES};
use frontline_swap::board::upright::upright_screen;
use frontline_swap::board::view::{Clip, Loaded, Look};
use frontline_swap::board::words::Words;
use frontline_swap::board::{SCREEN_H, SCREEN_W};
use frontline_swap::control::{Buttons, Page, PageInput};
use frontline_swap::window::{draw_alone, draw_pictures, draw_upright, ArtTextures, Digits, InputEvents};
use frontline_swap::{Match, DEFAULT_SEED};
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;

fn conf() -> Conf {
    // Before the window opens: a panic ends the program with exit code 1, never an abort.
    #[cfg(not(target_arch = "wasm32"))]
    frontline_swap::window::exit_on_panic();
    Conf {
        window_title: Words::active().text("title", &[]),
        window_width: SCREEN_W as i32,
        window_height: SCREEN_H as i32,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
}

/// The digits and letters, the pictures and the bytes of the sounds, read from `materials/`.
#[cfg(not(target_arch = "wasm32"))]
async fn load(words: &Words) -> (Digits, Loaded, Vec<Option<Vec<u8>>>) {
    use frontline_swap::board::view::{art_dir, load_art};
    let mut digits = Digits::load();
    draw_alone(&loading_label(words, digits.sheets().layout()), &mut digits);
    next_frame().await;
    let sound_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../materials/sound");
    let sounds = FILES.iter().map(|f| std::fs::read(sound_dir.join(f)).ok()).collect();
    (digits, load_art(&art_dir()), sounds)
}

/// The same from the files under `assets/` of the page: the font first (it draws the loading
/// words), then the pictures and the sounds.
#[cfg(target_arch = "wasm32")]
async fn load(words: &Words) -> (Digits, Loaded, Vec<Option<Vec<u8>>>) {
    use frontline_swap::board::view::{art_files, load_art_with, ART_FOLDER, FONT_FILE};
    let font = macroquad::file::load_file(&format!("assets/{FONT_FILE}")).await.expect("assets/font loads");
    let mut digits = Digits::load_from(&font);
    drop(font);
    draw_alone(&loading_label(words, digits.sheets().layout()), &mut digits);
    next_frame().await;
    let mut files = std::collections::BTreeMap::new();
    for name in art_files() {
        let got = macroquad::file::load_file(&format!("assets/{ART_FOLDER}/{name}")).await.map_err(|e| e.to_string());
        files.insert(name, got);
    }
    let loaded = load_art_with(&mut |name: &str| files.get(name).cloned().unwrap_or_else(|| Err("not asked for".to_string())));
    let mut sounds = Vec::new();
    for f in FILES {
        sounds.push(macroquad::file::load_file(&format!("assets/sound/{f}")).await.ok());
    }
    (digits, loaded, sounds)
}

#[cfg(not(target_arch = "wasm32"))]
fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

#[cfg(target_arch = "wasm32")]
fn now_ms() -> u64 {
    frontline_swap::board::scores::browser::now_ms()
}

/// The page-change script carries out what the booth asks: write or clear the shared name, and
/// change the page.
#[cfg(target_arch = "wasm32")]
fn booth_work(page: &mut Page<frontline_swap::board::scores::browser::WebStore>) {
    use frontline_swap::board::scores::Store;
    use frontline_swap::control::booth::{browser, BoothOut, NAME_KEY};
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

#[macroquad::main(conf)]
async fn main() {
    let words = Words::active();
    // All digits and letters are baked once while loading, before anything is drawn. The
    // pictures are read and sent to the graphics card once; so are the sounds. A file that
    // does not load is left out.
    let (mut digits, loaded, sound_bytes) = load(&words).await;
    for problem in &loaded.problems {
        eprintln!("not loaded: {problem}");
    }
    let art = ArtTextures::upload(&loaded);
    drop(loaded);
    let mut sound_files: Vec<Option<Sound>> = Vec::new();
    for (file, bytes) in FILES.iter().zip(sound_bytes) {
        let sound = match bytes {
            Some(b) => load_sound_from_bytes(&b).await.ok(),
            None => None,
        };
        if sound.is_none() {
            eprintln!("not loaded: sound {file}");
        }
        sound_files.push(sound);
    }
    let run = art.art.clip(Clip::HunterRun).cloned();

    #[cfg(not(target_arch = "wasm32"))]
    let mut page = Page::new(DEFAULT_SEED, frontline_swap::board::scores::MapStore::new());
    #[cfg(target_arch = "wasm32")]
    let mut page = Page::with_booth(DEFAULT_SEED, frontline_swap::board::scores::browser::WebStore);
    // The idle time of the booth starts from 0 at the ready signal of the page shell (G12).
    #[cfg(target_arch = "wasm32")]
    page.hold_idle(true);
    #[cfg(target_arch = "wasm32")]
    let mut ready = frontline_swap::control::shell::ReadySignal::new();
    let mut input = InputEvents::new();
    let mut buttons = Buttons::new();
    let mut look = Look::new();
    let mut talk = Talk::new();
    let mut player = Player::new();
    loop {
        let (w, h) = (f64::from(screen_width()), f64::from(screen_height()));
        let events = input.take_page(w, h);
        // The one button sees every event, so a key held while upright is not a new press later.
        let presses = buttons.frame(&events.raw);
        let frame_input = PageInput { presses, taps: events.taps, keys: events.keys, enter: events.enter, escape: events.escape, active: events.active };
        let (before, replays) = (page.control().real().clone(), page.control().replays());
        #[cfg(target_arch = "wasm32")]
        if frontline_swap::control::booth::browser::reset_seen() {
            page.next_player();
        }
        let framed = page.frame(f64::from(get_frame_time()), w, h, &frame_input, now_ms());
        #[cfg(target_arch = "wasm32")]
        booth_work(&mut page);
        if let Some((seconds, _)) = framed {
            let c = page.control();
            look.frame(seconds, c);
            talk.frame(&look, c);
            // A new match made ready in this frame starts from its own Ready state.
            let before = if c.replays() != replays { Match::new(c.seed()) } else { before };
            let cues = sounds(&before, c.real(), run.as_ref());
            for (file, volume) in player.due(look.tick(), &cues) {
                if let Some(Some(s)) = sound_files.get(file.index()) {
                    play_sound(s, PlaySoundParams { looped: false, volume: volume as f32 });
                }
            }
        }
        if page.upright() {
            draw_upright(&upright_screen(w, h, &words), &mut digits);
        } else {
            let (pictures, _) = page_screen(&page, &look, &talk, &art.art, digits.sheets().layout(), &words);
            draw_pictures(&pictures, &art, &mut digits);
        }
        // Every material is in before this loop; the preview (or the upright screen in its
        // place) is the screen it starts on.
        #[cfg(target_arch = "wasm32")]
        if ready.after_frame(true, frontline_swap::control::shell::drawn(page.upright(), page.control().preview().is_some())) {
            let help_stays = frontline_swap::control::shell::browser::ready();
            page.hold_idle(help_stays);
        }
        next_frame().await;
    }
}
