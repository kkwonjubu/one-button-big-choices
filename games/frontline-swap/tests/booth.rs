//! G11 acceptance checks 1 to 5, the pure part of check 7 and check 8 for Frontline Swap
//! (docs/spec/G11_booth_flow.md): the GAMES button, the idle return, the upright pause, the
//! shared name and the addresses, on the pure page with a store in memory; the button covers
//! no word; the old keys stay unused; the page-change script is the same in both web folders;
//! and the native page has no booth.

use std::sync::OnceLock;

use frontline_swap::board::keypad::{name_line, KeyIn, Physical};
use frontline_swap::board::scores::{best3, format, parse, Got, MapStore, Row, Store, KEY};
use frontline_swap::board::screen::{
    fall_lines, games_scenes, labels, page_screen, result_places, under_games_button, Talk, DISTANCE_BASELINE, START_BASELINES, TITLE_BASELINE,
};
use frontline_swap::board::view::{art_dir, load_art, Art, Look, Pictures};
use frontline_swap::board::words::{word_glyph_sheets, word_plan, word_step, Label, Lang, Value, Words, FIX_SIZE};
use frontline_swap::board::{SCREEN_W, WHITE};
use frontline_swap::control::booth::{address_ok, clean_name, Booth, BoothOut, Leave, BUTTON, MENU_ADDRESS, NAME_KEY, WORD_SIZE};
use frontline_swap::control::{Page, PageInput, Press};
use frontline_swap::{Autoplayer, Phase, Unit, DEFAULT_SEED};
use glyph_sheet::Layout;

fn layout() -> &'static Layout {
    static LAYOUT: OnceLock<Layout> = OnceLock::new();
    LAYOUT.get_or_init(|| word_glyph_sheets().layout)
}

fn art() -> &'static Art {
    static ART: OnceLock<Art> = OnceLock::new();
    ART.get_or_init(|| {
        let loaded = load_art(&art_dir());
        assert!(loaded.problems.is_empty(), "every file loads: {:?}", loaded.problems);
        loaded.art
    })
}

/// A page of the default seed in a 960 x 540 window, with its own browser clock, and the
/// look and pop-up words of the screen.
#[derive(Clone)]
struct Script {
    page: Page<MapStore>,
    look: Look,
    talk: Talk,
    ms: u64,
}

impl Script {
    fn with(page: Page<MapStore>) -> Script {
        Script { page, look: Look::new(), talk: Talk::new(), ms: 1_800_000_000_000 }
    }

    /// A page of the booth set, with the shared name stored before it opened.
    fn booth(name: Option<&str>) -> Script {
        let mut store = MapStore::new();
        if let Some(n) = name {
            store.put(NAME_KEY, n);
        }
        Script::with(Page::with_booth(DEFAULT_SEED, store))
    }

    fn frame_in(&mut self, seconds: f64, w: f64, h: f64, input: PageInput) {
        self.ms += (seconds * 1000.0) as u64;
        if let Some((s, _)) = self.page.frame(seconds, w, h, &input, self.ms) {
            self.look.frame(s, self.page.control());
            self.talk.frame(&self.look, self.page.control());
        }
    }

    fn frame(&mut self, seconds: f64, input: PageInput) {
        self.frame_in(seconds, SCREEN_W, 540.0, input);
    }

    /// `n` frames of 0.1 s without input.
    fn wait(&mut self, n: u32) {
        for _ in 0..n {
            self.frame(0.1, PageInput::default());
        }
    }

    /// A press (a click, also a tap) at a place away from the button and the name line.
    fn press(&mut self) {
        self.frame(0.1, tap((480.0, 520.0)));
    }

    fn keys(&mut self, keys: Vec<KeyIn>) {
        self.frame(0.1, PageInput { keys, active: true, ..PageInput::default() });
    }

    /// From the start band or the preview, one match played by the Planner to its end.
    fn play(&mut self) {
        while self.page.control().real().phase() != Phase::Over {
            let m = self.page.control().real();
            let press = match m.phase() {
                Phase::Ready => true,
                Phase::Walking => Autoplayer::Planner.presses(m),
                Phase::Over => false,
            };
            let presses = if press { vec![Press::Pointer] } else { Vec::new() };
            self.frame(1.0 / 60.0, PageInput { presses, active: press, ..PageInput::default() });
        }
    }

    fn stored(&self) -> Vec<Row> {
        parse(self.page.store().value(KEY).unwrap_or(""))
    }

    fn screen(&self, w: &Words) -> Pictures {
        page_screen(&self.page, &self.look, &self.talk, art(), layout(), w).0
    }

    fn keys_shown(&self, w: &Words) -> Vec<&'static str> {
        labels(&self.screen(w)).iter().map(|l| l.key).collect()
    }
}

/// A click or a touch at `p`: also the one button.
fn tap(p: (f64, f64)) -> PageInput {
    PageInput { presses: vec![Press::Pointer], taps: vec![p], active: true, ..PageInput::default() }
}

fn escape() -> PageInput {
    PageInput { escape: true, active: true, ..PageInput::default() }
}

fn chars(s: &str) -> Vec<KeyIn> {
    s.chars().map(|c| KeyIn::plain(Physical::Char(c))).collect()
}

fn went_to_menu() -> BoothOut {
    BoothOut::Go(MENU_ADDRESS.to_string())
}

/// The four screens of the idle count: the preview, the start band, the result screen and the
/// keypad, each on a page of its own with nothing left to do outside.
fn four_screens() -> Vec<(&'static str, Script)> {
    let preview = Script::booth(None);
    let mut start = Script::booth(Some("ANNA"));
    start.play();
    start.wait(15);
    start.press();
    assert!(start.page.on_start_band(), "the start band");
    let mut result = Script::booth(None);
    result.play();
    let mut keypad = result.clone();
    keypad.wait(15);
    keypad.press();
    assert!(keypad.page.keypad().is_some(), "the keypad");
    let mut out = vec![("preview", preview), ("start band", start), ("result", result), ("keypad", keypad)];
    for (_, s) in &mut out {
        assert!(s.page.booth_out().is_empty());
        assert!(!s.page.leaving());
    }
    out
}

#[test]
fn check1_games_button() {
    let (x, y, w, h) = BUTTON;
    let inner = [(x, y), (x + w, y), (x, y + h), (x + w, y + h)];
    let outside = [(x - 1.0, y), (x, y - 1.0), (x + w + 1.0, y + h), (x + w, y + h + 1.0)];
    let mut result = Script::booth(None);
    result.play();
    result.wait(15);
    for (how, input) in inner.iter().map(|p| ("tap", tap(*p))).chain(std::iter::once(("Esc", escape()))) {
        let mut s = Script::booth(Some("ANNA"));
        s.frame(0.1, input.clone());
        assert_eq!(s.page.booth().leaving(), Some(Leave::Button), "{how}");
        assert_eq!(s.page.booth_out(), vec![went_to_menu()], "{how}: no name cleared");
        assert_eq!(s.page.name(), Some("ANNA"));
        assert_eq!(s.page.control().real().phase(), Phase::Ready, "{how}: no match started");
        assert!(s.page.games_button_shown() && s.page.games_button_pressed(), "it shows pressed while the page goes");
        for _ in 0..60 {
            s.press();
        }
        assert_eq!(s.page.control().real().phase(), Phase::Ready, "no input after that");
        assert!(s.page.booth_out().is_empty());

        // On the first result screen, where a press from 1.5 s on would open the keypad.
        let mut r = result.clone();
        r.frame(0.1, input);
        assert_eq!(r.page.booth().leaving(), Some(Leave::Button), "{how} on the result screen");
        assert!(r.page.keypad().is_none(), "{how}: no keypad");
        assert_eq!(r.stored().len(), 1);
    }
    for p in outside {
        let mut s = Script::booth(None);
        s.frame(0.1, tap(p));
        s.frame(0.1, PageInput::default());
        assert!(!s.page.leaving(), "{p:?} is outside");
        assert!(s.page.booth_out().is_empty());
        assert_eq!(s.page.control().real().phase(), Phase::Walking, "{p:?}: a tap outside is the start press");
    }
    // During a match the tap on the box is a normal game press and Esc does nothing.
    let mut a = Script::booth(None);
    a.press();
    for _ in 0..200 {
        a.frame(1.0 / 60.0, PageInput::default());
    }
    assert!(a.page.match_running() && !a.page.games_button_shown());
    let (mut b, mut c, mut d) = (a.clone(), a.clone(), a.clone());
    a.frame(1.0 / 60.0, tap(inner[0]));
    b.frame(1.0 / 60.0, tap((480.0, 400.0)));
    assert!(!a.page.leaving());
    assert_eq!(format!("{:?}", a.page.control()), format!("{:?}", b.page.control()), "the tap on the box is a game press");
    c.frame(1.0 / 60.0, escape());
    d.frame(1.0 / 60.0, PageInput::default());
    assert!(!c.page.leaving());
    assert_eq!(format!("{:?}", c.page.control()), format!("{:?}", d.page.control()), "Esc does nothing in a match");
    println!("check1: taps at the four inner corners {inner:?} and Esc leave (no match, no keypad, name kept); one px outside {outside:?} does not; in a match the tap is a game press and Esc does nothing");
}

#[test]
fn check2_idle_return() {
    for (screen, mut s) in four_screens() {
        s.wait(199);
        assert!(!s.page.leaving(), "{screen}: 19.9 s stays");
        s.wait(1);
        assert_eq!(s.page.booth().leaving(), Some(Leave::Idle), "{screen}: 20.0 s leaves");
        assert_eq!(s.page.booth_out(), vec![BoothOut::ClearName, went_to_menu()], "{screen}");
    }
    for (screen, mut s) in four_screens() {
        s.wait(190);
        s.frame(0.1, PageInput { active: true, ..PageInput::default() });
        s.wait(199);
        assert!(!s.page.leaving(), "{screen}: a key at 19 s starts the count again");
        s.wait(1);
        assert!(s.page.leaving(), "{screen}");
    }
    for (screen, mut s) in four_screens() {
        for _ in 0..600 {
            s.frame(0.1, PageInput { active: true, ..PageInput::default() });
        }
        assert!(!s.page.leaving(), "{screen}: a held finger never leaves");
    }
    // A tap at 19 s on the keypad (outside its cells) starts the count again too.
    let (_, mut k) = four_screens().pop().unwrap();
    k.wait(190);
    k.frame(0.1, tap((480.0, 530.0)));
    assert!(k.page.keypad().is_some());
    k.wait(199);
    assert!(!k.page.leaving());
    k.wait(1);
    assert!(k.page.leaving());
    // A match without any press after the start does not leave; 20 s after its end it does.
    let mut m = Script::booth(None);
    m.press();
    let mut frames = 0u32;
    while m.page.control().real().phase() != Phase::Over {
        m.frame(1.0 / 60.0, PageInput::default());
        frames += 1;
        assert!(!m.page.leaving());
    }
    m.wait(199);
    assert!(!m.page.leaving());
    m.wait(1);
    assert_eq!(m.page.booth().leaving(), Some(Leave::Idle));
    println!("check2: on the preview, start band, result screen and keypad 19.9 s stays and 20.0 s clears the name and leaves; a key or tap at 19 s starts again; a held finger never leaves; a match of {frames} frames (1/60 s) without a press does not leave, 20 s after its end it does");
}

#[test]
fn check3_upright_then_back() {
    let mut s = Script::booth(None);
    s.wait(100);
    for _ in 0..600 {
        s.frame_in(0.1, 540.0, SCREEN_W, PageInput::default());
    }
    assert!(s.page.upright() && !s.page.leaving());
    assert_eq!(s.page.booth().idle_micros(), 0, "nothing counted while upright");
    s.wait(1);
    assert!(!s.page.leaving(), "no leaving at once");
    s.wait(199);
    assert!(!s.page.leaving());
    s.wait(1);
    assert!(s.page.leaving(), "20 s after turning back it leaves");
    println!("check3: 60 s upright -> back: no leaving at once, 20 s later it leaves");
}

/// A store whose getting fails and whose setting does nothing.
#[derive(Clone, Debug)]
struct Blocked;

impl Store for Blocked {
    fn get(&mut self, _key: &str) -> Got {
        Got::Failed
    }

    fn set(&mut self, _key: &str, _value: &str) {}
}

#[test]
fn check4_shared_name() {
    assert_eq!(clean_name("ab-1 c!"), Some("AB1C".to_string()));
    assert_eq!(clean_name("abcdefghij"), Some("ABCDEFGH".to_string()));
    assert_eq!(clean_name(""), None);
    assert_eq!(clean_name("-!? ."), None);

    let w = Words::active();
    let mut s = Script::booth(Some("ab-1 c!"));
    assert_eq!(s.page.name(), Some("AB1C"), "the name of this visit from the start");
    assert!(s.page.control().preview().is_some(), "the preview still runs");
    s.play();
    assert_eq!(s.stored()[0].name, "AB1C", "the first match is stored with it");
    let replays = s.page.control().replays();
    // 0.1 s frames from the end: at 1.4 s no `res_again` and a press does nothing; at 1.5 s it
    // is there and a press opens the start band. Never `res_enter_name`.
    s.wait(13);
    let mut t = s.clone();
    t.press();
    assert!((t.page.control().over_seconds() - 1.4).abs() < 1e-9);
    assert_eq!(t.page.control().real().phase(), Phase::Over, "a press at 1.4 s does nothing");
    assert!(t.page.keypad().is_none());
    s.frame(0.1, PageInput::default());
    let k = s.keys_shown(&w);
    assert!(!k.contains(&"res_again") && !k.contains(&"res_enter_name"), "1.4 s: {k:?}");
    let mut u = s.clone();
    u.frame(0.1, PageInput::default());
    assert!((u.page.control().over_seconds() - 1.5).abs() < 1e-9);
    let k = u.keys_shown(&w);
    assert!(k.contains(&"res_again") && !k.contains(&"res_enter_name"), "1.5 s: {k:?}");
    s.press();
    assert!(s.page.on_start_band() && s.page.keypad().is_none(), "the start band, no keypad");
    assert_eq!(s.page.control().replays(), replays + 1);
    assert!(s.page.booth_out().is_empty(), "nothing written yet");

    // OK on the keypad writes the key once (from the start band here).
    s.frame(0.1, PageInput { enter: true, keys: vec![KeyIn::plain(Physical::Accept)], active: true, ..PageInput::default() });
    s.wait(5);
    s.keys(vec![KeyIn::plain(Physical::Backspace), KeyIn::plain(Physical::Char('D'))]);
    s.keys(vec![KeyIn::plain(Physical::Accept)]);
    assert_eq!(s.page.booth_out(), vec![BoothOut::WriteName("AB1D".to_string())]);

    // And from the first result screen of a page without a name.
    let mut q = Script::booth(None);
    q.play();
    q.wait(15);
    assert!(q.keys_shown(&w).contains(&"res_enter_name"), "without a name the first result asks for one");
    q.press();
    q.wait(5);
    q.keys(chars("EVA"));
    q.keys(vec![KeyIn::plain(Physical::Accept)]);
    assert_eq!(q.page.booth_out(), vec![BoothOut::WriteName("EVA".to_string())]);
    assert_eq!(q.stored()[0].name, "EVA");

    // Storage blocked: no name at the start; a name given stays in the page.
    let mut b = Page::with_booth(DEFAULT_SEED, Blocked);
    assert_eq!(b.name(), None);
    let mut ms = 1_800_000_000_000;
    let mut go = |b: &mut Page<Blocked>, seconds: f64, input: PageInput| {
        ms += 100;
        b.frame(seconds, SCREEN_W, 540.0, &input, ms);
    };
    while b.control().real().phase() != Phase::Over {
        let m = b.control().real();
        let press = m.phase() == Phase::Ready || Autoplayer::Planner.presses(m);
        go(&mut b, 1.0 / 60.0, PageInput { presses: if press { vec![Press::Pointer] } else { Vec::new() }, ..PageInput::default() });
    }
    for _ in 0..15 {
        go(&mut b, 0.1, PageInput::default());
    }
    go(&mut b, 0.1, PageInput { presses: vec![Press::Pointer], ..PageInput::default() });
    for _ in 0..5 {
        go(&mut b, 0.1, PageInput::default());
    }
    go(&mut b, 0.1, PageInput { keys: chars("Z"), ..PageInput::default() });
    go(&mut b, 0.1, PageInput { keys: vec![KeyIn::plain(Physical::Accept)], ..PageInput::default() });
    assert_eq!(b.name(), Some("Z"), "the name stays in the page");
    println!("check4: ab-1 c! -> AB1C, abcdefghij -> ABCDEFGH, empty and only other characters -> no name; with a name the first match is stored with it, res_again not at 1.4 s (a press does nothing) and at 1.5 s (a press opens the start band), never res_enter_name; OK writes the key once; with storage blocked the name stays in the page");
}

#[test]
fn check5_addresses() {
    assert!(address_ok(MENU_ADDRESS));
    let refused = ["https://example.com/", "//example.com/", "/\\example.com/", "\\\\example.com/", "..\\index.html", " //example.com/", "\t//example.com/", "javascript:0"];
    for a in refused {
        assert!(!address_ok(a), "{a:?}");
        let mut b = Booth::on();
        assert!(!b.go(a, Leave::Button), "{a:?}");
        assert_eq!(b.leaving(), None, "{a:?}: the page stays");
        assert!(b.take().is_empty());
    }
    println!("check5: {MENU_ADDRESS} accepted; {refused:?} refused and the page stays");
}

#[test]
fn next_player_signal_leaves_in_a_match_without_storing() {
    let mut s = Script::booth(Some("ANNA"));
    s.press();
    for _ in 0..600 {
        s.frame(1.0 / 60.0, PageInput::default());
    }
    assert!(s.page.match_running());
    s.page.next_player();
    assert_eq!(s.page.booth().leaving(), Some(Leave::NextPlayer));
    assert_eq!(s.page.booth_out(), vec![went_to_menu()]);
    for _ in 0..3000 {
        s.frame(1.0 / 60.0, PageInput { presses: vec![Press::Pointer], ..PageInput::default() });
    }
    assert!(s.stored().is_empty(), "that match is not stored");
    println!("next player: in the middle of a match the page leaves at once and stores nothing");
}

#[test]
fn native_page_has_no_booth() {
    let mut s = Script::with(Page::new(DEFAULT_SEED, MapStore::new()));
    assert!(!s.page.games_button_shown());
    s.wait(600);
    s.frame(0.1, escape());
    assert!(!s.page.leaving() && s.page.booth_out().is_empty(), "never leaves when idle, no Esc");
    let w = Words::active();
    assert!(!s.keys_shown(&w).contains(&"btn_games"), "no GAMES button");
    s.frame(0.1, tap((90.0, 106.0)));
    s.frame(0.1, PageInput::default());
    assert!(!s.page.leaving());
    assert!(s.page.match_running(), "a tap there is the start press");
    s.page.next_player();
    assert!(!s.page.leaving());
    println!("native: no GAMES button, 60 s idle and Esc do not leave");
}

#[test]
fn check8_old_keys_unused_and_byte_same() {
    const OLD: [(&str, &str); 2] = [("c9.bundle.v1.name", "OLDNAME \u{d55c} \t x"), ("c9.bundle.v1.reset", "1765000000000")];
    let mut store = MapStore::new();
    for (k, v) in OLD {
        store.put(k, v);
    }
    let mut s = Script::with(Page::with_booth(DEFAULT_SEED, store));
    assert_eq!(s.page.name(), None, "the old name key is not read");
    s.play();
    s.wait(15);
    s.press();
    s.wait(5);
    s.keys(chars("OK"));
    s.keys(vec![KeyIn::plain(Physical::Accept)]);
    assert_eq!(s.page.booth_out(), vec![BoothOut::WriteName("OK".to_string())]);
    s.wait(200);
    assert_eq!(s.page.booth_out(), vec![BoothOut::ClearName, went_to_menu()]);
    for (k, v) in OLD {
        assert_eq!(s.page.store().value(k), Some(v), "{k} byte-same");
    }
    assert_ne!(NAME_KEY, OLD[0].0);
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for f in ["src/control/booth.rs", "src/control.rs", "src/main.rs", "src/window.rs", "../../web/shared/booth.js"] {
        let text = std::fs::read_to_string(root.join(f)).unwrap();
        assert!(!text.contains("c9.bundle"), "{f} names no old key");
    }
    println!("check8: c9.bundle.v1.name and c9.bundle.v1.reset not read and byte-same after a match, a name and the idle return; no source of the page names them");
}

#[test]
fn page_change_script_is_one_file_for_both_pages() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web");
    let one = std::fs::read(root.join("shared/booth.js")).unwrap();
    assert!(!root.join("gold-and-gone/booth.js").exists() && !root.join("frontline-swap/booth.js").exists(), "one file");
    let text = String::from_utf8(one.clone()).unwrap();
    assert!(text.is_ascii());
    for needle in ["\"booth.v1.reset\"", "location.replace(", "name: \"booth\"", "version: 1"] {
        assert!(text.contains(needle), "{needle}");
    }
    for page in ["gold-and-gone", "frontline-swap"] {
        let html = std::fs::read_to_string(root.join(page).join("index.html")).unwrap();
        let store = html.find("<script src=\"../shared/local_store.js\"></script>").expect("local_store.js");
        let booth = html.find("<script src=\"../shared/booth.js\"></script>").expect("booth.js");
        assert!(store < booth, "{page}: booth.js after local_store.js");
        assert_eq!(html.matches("booth.js").count(), 1, "{page}");
    }
    println!("booth.js: {} bytes, one file in web/shared for both pages, loaded once after local_store.js on both pages", one.len());
}

/// The values of the G10a fit check.
fn fit_values<'a>(unit: &'a str, other: &'a str) -> Vec<(&'static str, Value<'a>)> {
    vec![
        ("secs", Value::Tenths(449)),
        ("dmg", Value::Whole(38)),
        ("hp", Value::Whole(120)),
        ("other_hp", Value::Whole(120)),
        ("swaps", Value::Whole(999)),
        ("wasted", Value::Whole(999)),
        ("count", Value::Whole(999)),
        ("blocked", Value::Whole(99)),
        ("m", Value::Tenths(1609)),
        ("seed", Value::Whole(99999)),
        ("unit", Value::Text(unit)),
        ("other", Value::Text(other)),
    ]
}

#[test]
fn check7_the_button_covers_no_word() {
    let l = layout();
    let plan = word_plan();
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        // The word of the button is in the one plan, at its step, and inside the box.
        let text = w.text("btn_games", &[]);
        let step = word_step("btn_games", WORD_SIZE, &text);
        let chars = &plan.iter().find(|(s, _)| *s == step).expect("the step is in the plan").1;
        assert!(text.chars().all(|c| chars.contains(&c)), "{lang:?}: {text} at step {step}");
        let word = Label::centred(l, "btn_games", text.clone(), WORD_SIZE, 108.0, 115.0, WHITE);
        let b = word.glyph_box(l).unwrap();
        assert!(b.0 >= BUTTON.0 && b.0 + b.2 <= BUTTON.0 + BUTTON.2 && b.1 >= BUTTON.1 && b.1 + b.3 <= BUTTON.1 + BUTTON.3, "{lang:?}: the word {b:?} inside the box");

        // The screens with the button: the preview, the result screens, the start band.
        let mut measured = 0;
        for s in games_scenes(DEFAULT_SEED) {
            let (p, _) = page_screen(&s.page, &s.look, &s.talk, art(), l, &w);
            assert!(s.page.games_button_shown(), "{}", s.name);
            assert!(labels(&p).iter().any(|x| x.key == "btn_games"), "{}", s.name);
            assert!(under_games_button(&p, l).is_empty(), "{lang:?} {}: {:?}", s.name, under_games_button(&p, l));
            measured += labels(&p).len();
        }

        // Every text with the longest values of the G10a fit check, at its place.
        let longer = if w.unit(Unit::Small).len() >= w.unit(Unit::Big).len() { Unit::Small } else { Unit::Big };
        let values = fit_values(w.unit(longer), w.unit(longer.other()));
        let korean = lang == Lang::Korean;
        let (three, two) = (result_places(lang, 3), result_places(lang, 2));
        let (title, distance, again_y) = (TITLE_BASELINE, DISTANCE_BASELINE, three.again);
        let c = |key: &'static str, size: f64, y: f64| Label::centred(l, key, w.text(key, &values), size, SCREEN_W / 2.0, y, WHITE);
        let mut texts = vec![
            Label::left("tag_preview", w.text("tag_preview", &[]), 30.0, 34.0, 54.0, WHITE),
            Label::left("hud_distance", w.text("hud_distance", &values), 30.0, 24.0, 36.0, WHITE),
            c("band_start", 44.0, 222.0),
            // The start band base lines of G19 2.2 (they were 120, 160 and 200).
            c("start_1", if korean { 38.0 } else { 34.0 }, START_BASELINES[0]),
            c("start_2", 28.0, START_BASELINES[1]),
            c("start_line", 26.0, START_BASELINES[2]),
            c("res_title", 30.0, title),
            c("res_distance", 135.0, distance),
            c("res_again", 28.0, again_y),
            c("res_enter_name", 28.0, again_y),
        ];
        // G35 2.2: a text of a fall on its two lines, at 32 px.
        for key in ["fall_crossing", "fall_other", "fall_nobody"] {
            let (head, rest) = fall_lines(&w.text(key, &values));
            texts.push(Label::centred(l, "fall_line", head, FIX_SIZE, SCREEN_W / 2.0, three.fix[0], WHITE));
            texts.push(Label::centred(l, "fall_rest", rest, FIX_SIZE, SCREEN_W / 2.0, three.fix[1], WHITE));
        }
        texts.push(c("fall_none", FIX_SIZE, two.fix[0]));
        for key in ["next_crossing", "next_other", "next_nobody"] {
            texts.push(c(key, FIX_SIZE, three.fix[2]));
        }
        texts.push(c("next_none", FIX_SIZE, two.fix[1]));
        let mut p = Pictures::default();
        for t in texts {
            p.items.push(frontline_swap::board::view::Picture { what: frontline_swap::board::view::What::Word(t.key), draw: frontline_swap::board::view::Draw::Label(t) });
        }
        p.items.extend(name_line("WWWWWWWW", &w, l).items);
        let rows: Vec<Row> = (0..4).map(|i| Row { name: "WWWWWWWW".to_string(), mm: 160_900 - i, seed: DEFAULT_SEED, ms: 1 + i }).collect();
        let mut st = MapStore::new();
        st.put(KEY, &format(&rows));
        let board = frontline_swap::board::scores::Board::open(&mut st);
        let mine = rows[3].clone();
        p.items.extend(best3(&board, Some(&mine), DEFAULT_SEED, 0, &w, l).items);
        measured += labels(&p).len();
        assert!(under_games_button(&p, l).is_empty(), "{lang:?}: {:?}", under_games_button(&p, l));
        println!("check7 {lang:?}: {measured} texts of the GAMES scenes and of the fit values measured, none under the button {BUTTON:?}");
    }
}
