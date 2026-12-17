//! The game's side of the page shell of docs/spec/G12_web_shell.md: the list of the files the
//! page gets for the game (section 2), and the ready signal (section 3) with its answer. The
//! native window has no shell and no signal.

use super::{ART_DIR, BG_FILE, FONT_FILE, SOUND_FILES};
use crate::sheet::ClipId;

/// The files of `assets/` that the game asks for, as the page lists them, in the order the
/// game asks: the font, the frame data and sheet of each clip, the sounds, the background.
/// License texts are not asked for and not listed.
pub fn page_files() -> Vec<String> {
    let mut out = vec![format!("assets/{FONT_FILE}")];
    for id in ClipId::ALL {
        out.push(format!("assets/{ART_DIR}/{}.txt", id.file_stem()));
        out.push(format!("assets/{ART_DIR}/{}.png", id.file_stem()));
    }
    out.extend(SOUND_FILES.iter().map(|p| format!("assets/{p}")));
    out.push(format!("assets/{BG_FILE}"));
    out
}

/// What a frame drew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawn {
    /// The loading words.
    Loading,
    /// The whole preview screen.
    Preview,
    /// The screen that asks to turn the phone, drawn in place of the preview.
    Upright,
    /// Any other screen.
    Other,
}

/// What a frame of the page drew, from the page state: the upright screen while the window is
/// upright, else the preview while the game shows it, else another screen.
pub fn drawn(upright: bool, preview: bool) -> Drawn {
    if upright {
        Drawn::Upright
    } else if preview {
        Drawn::Preview
    } else {
        Drawn::Other
    }
}

/// The ready signal: the game tells the page once, right after it has drawn its first full
/// frame with all materials: the preview, or the upright screen that stands for it on a phone
/// held upright (a team decision on G12 section 3).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReadySignal {
    sent: bool,
}

impl ReadySignal {
    pub fn new() -> ReadySignal {
        ReadySignal::default()
    }

    /// After a frame is drawn. `materials_in`: every material is loaded; `drawn`: what the frame
    /// drew. True exactly once: in the first frame with all materials that drew the preview or
    /// the upright screen.
    pub fn after_frame(&mut self, materials_in: bool, drawn: Drawn) -> bool {
        if self.sent || !materials_in || !matches!(drawn, Drawn::Preview | Drawn::Upright) {
            return false;
        }
        self.sent = true;
        true
    }

    pub fn sent(&self) -> bool {
        self.sent
    }
}

/// The page shell (`shell.js`).
#[cfg(target_arch = "wasm32")]
pub mod browser {
    extern "C" {
        fn shell_ready() -> i32;
    }

    /// The version of the page shell this program expects.
    #[no_mangle]
    pub extern "C" fn shell_crate_version() -> u32 {
        1
    }

    /// Give the ready signal. True when the answer says that a help screen stays up: then the
    /// game does not count its idle time (G12 section 5.1).
    pub fn ready() -> bool {
        // SAFETY: a plain call into the page's script.
        unsafe { shell_ready() == 1 }
    }
}
