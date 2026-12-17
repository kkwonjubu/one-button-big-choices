//! G11 acceptance checks 1 to 5, the pure part of check 7 and check 8 for Gold Keeper
//! (docs/spec/G11_booth_flow.md): the GAMES button, the idle return, the upright pause, the
//! shared name and the addresses, on the pure page with a store in memory; the button covers
//! no word; the old keys stay unused; and the native page has no booth.

use gold_keeper::board::{parse, Got, MapStore, Row, Store, KEY};
use gold_keeper::font::FontMetrics;
use gold_keeper::keypad::{KeyIn, QUIET_TICKS};
use gold_keeper::render::{bake_plan, missing_glyphs};
use gold_keeper::screens::{fit_values, result_items, TextItem, RESULT_BOX, RESULT_PRESS_DELAY, RES_TITLE_BASELINE, WHITE};
use gold_keeper::sheet::{Rig, P2};
use gold_keeper::view::Stage;
use gold_keeper::web::booth::{address_ok, clean_name, games_button, BoothOut, Leave, BUTTON, MENU_ADDRESS, NAME_KEY};
use gold_keeper::web::{FrameInput, Page};
use gold_keeper::words::{Words, ENGLISH, KOREAN};
use gold_keeper::{Autoplayer, Phase, DEFAULT_SEED};

fn stage() -> Stage {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../materials/gold-keeper/art");
    Stage::new(Rig::load(&dir).unwrap())
}

const NOW: u64 = 1_765_000_000_000;

/// A page of the booth set, with the shared name stored before it opened.
fn booth_page(name: Option<&str>) -> Page<MapStore> {
    let mut store = MapStore::new();
    if let Some(n) = name {
        store.put(NAME_KEY, n);
    }
    Page::with_booth(DEFAULT_SEED, store)
}

fn press() -> FrameInput {
    FrameInput { press: true, ..Default::default() }
}

/// A click or a touch at `p`: also the one button.
fn tap(p: P2) -> FrameInput {
    FrameInput { press: true, taps: vec![p], active: true, ..Default::default() }
}

/// A key going down that is not the one button and types nothing.
fn key_down() -> FrameInput {
    FrameInput { active: true, ..Default::default() }
}

fn keys(k: &[KeyIn]) -> FrameInput {
    FrameInput { keys: k.to_vec(), press: k.contains(&KeyIn::Accept), active: true, ..Default::default() }
}

fn escape() -> FrameInput {
    FrameInput { escape: true, active: true, ..Default::default() }
}

/// One frame of `dt` seconds in a 1280 x 720 window.
fn frame(p: &mut Page<MapStore>, st: &Stage, dt: f64, input: &FrameInput) {
    p.frame(dt, 1280.0, 720.0, input, st, NOW + u64::from(p.game().real().clock()));
}

/// One frame of 1/60 s (one tick).
fn step(p: &mut Page<MapStore>, st: &Stage, input: &FrameInput) {
    frame(p, st, 1.0 / 60.0, input);
}

/// `n` frames of 0.1 s without input.
fn wait(p: &mut Page<MapStore>, st: &Stage, n: u32) {
    for _ in 0..n {
        frame(p, st, 0.1, &FrameInput::default());
    }
}

/// Start a match from the start screen and play it to its end.
fn play(p: &mut Page<MapStore>, st: &Stage, player: Autoplayer) {
    while p.game().real().phase() == Phase::Ready {
        step(p, st, &press());
    }
    while !p.game().real().is_over() {
        let pr = player.presses(p.game().real());
        step(p, st, &FrameInput { press: pr, active: pr, ..Default::default() });
    }
}

fn stored(p: &Page<MapStore>) -> Vec<Row> {
    parse(p.store().value(KEY).unwrap_or(""))
}

fn went_to_menu() -> BoothOut {
    BoothOut::Go(MENU_ADDRESS.to_string())
}

/// The four screens of the idle count: the preview, the start box, the result screen and the
/// keypad, each on a page of its own with nothing left to do outside.
fn four_screens(st: &Stage) -> Vec<(&'static str, Page<MapStore>)> {
    let preview = booth_page(None);
    let mut start = booth_page(Some("ADA"));
    play(&mut start, st, Autoplayer::Ideal);
    for _ in 0..RESULT_PRESS_DELAY {
        step(&mut start, st, &FrameInput::default());
    }
    step(&mut start, st, &press());
    assert!(start.game().real().phase() == Phase::Ready && start.game().preview().is_none(), "the start box");
    let mut result = booth_page(None);
    play(&mut result, st, Autoplayer::Ideal);
    let mut keypad = booth_page(None);
    play(&mut keypad, st, Autoplayer::Ideal);
    for _ in 0..RESULT_PRESS_DELAY {
        step(&mut keypad, st, &FrameInput::default());
    }
    step(&mut keypad, st, &press());
    assert!(keypad.keypad().is_some(), "the keypad");
    let mut out = vec![("preview", preview), ("start box", start), ("result", result), ("keypad", keypad)];
    for (_, p) in &mut out {
        assert!(p.booth_out().is_empty());
        assert!(!p.leaving());
    }
    out
}

#[test]
fn check1_games_button() {
    let st = stage();
    let (x, y, w, h) = BUTTON;
    let inner = [P2::new(x, y), P2::new(x + w, y), P2::new(x, y + h), P2::new(x + w, y + h)];
    let outside = [P2::new(x - 1.0, y), P2::new(x, y - 1.0), P2::new(x + w + 1.0, y + h), P2::new(x + w, y + h + 1.0)];
    for (screen, input) in inner.iter().map(|p| ("tap", tap(*p))).chain(std::iter::once(("Esc", escape()))) {
        // On the preview, with a shared name, and on the first result screen (where a press
        // from 1.0 s on would open the keypad).
        let mut p = booth_page(Some("ADA"));
        step(&mut p, &st, &input);
        assert_eq!(p.booth().leaving(), Some(Leave::Button), "{screen}");
        assert_eq!(p.booth_out(), vec![went_to_menu()], "{screen}: no name cleared");
        assert_eq!(p.name(), Some("ADA"));
        assert_eq!(p.game().real().phase(), Phase::Ready, "{screen}: no match started");
        assert!(p.games_button_shown(), "it shows pressed while the page goes");
        // From then on: no input, nothing started or stored.
        for _ in 0..60 {
            step(&mut p, &st, &press());
        }
        assert_eq!(p.game().real().phase(), Phase::Ready);
        assert!(p.booth_out().is_empty());

        let mut r = booth_page(None);
        play(&mut r, &st, Autoplayer::Ideal);
        for _ in 0..RESULT_PRESS_DELAY {
            step(&mut r, &st, &FrameInput::default());
        }
        step(&mut r, &st, &input);
        assert_eq!(r.booth().leaving(), Some(Leave::Button), "{screen} on the result screen");
        assert!(r.keypad().is_none(), "{screen}: no keypad");
        assert_eq!(stored(&r).len(), 1);
    }
    for p in outside {
        let mut page = booth_page(None);
        step(&mut page, &st, &tap(p));
        assert!(!page.leaving(), "{p:?} is outside");
        assert!(page.booth_out().is_empty());
        assert_ne!(page.game().real().phase(), Phase::Ready, "{p:?}: a tap outside is the start press");
    }
    // During a match the tap on the box is a normal game press and Esc does nothing: the
    // match goes on exactly as with a press elsewhere, or with no input.
    let mut a = booth_page(None);
    let mut b = booth_page(None);
    let mut c = booth_page(None);
    for p in [&mut a, &mut b, &mut c] {
        step(p, &st, &press());
        for _ in 0..200 {
            step(p, &st, &FrameInput::default());
        }
        assert!(p.match_running() && !p.games_button_shown());
    }
    step(&mut a, &st, &tap(inner[0]));
    step(&mut b, &st, &tap(P2::new(640.0, 400.0)));
    assert!(!a.leaving());
    assert_eq!(format!("{:?}", a.game().real()), format!("{:?}", b.game().real()), "the tap on the box is a game press");
    let mut d = booth_page(None);
    step(&mut d, &st, &press());
    for _ in 0..200 {
        step(&mut d, &st, &FrameInput::default());
    }
    step(&mut c, &st, &escape());
    step(&mut d, &st, &FrameInput::default());
    assert!(!c.leaving());
    assert_eq!(format!("{:?}", c.game().real()), format!("{:?}", d.game().real()), "Esc does nothing in a match");
    println!("check1: taps at the four inner corners {inner:?} and Esc leave (no match, no keypad, name kept); one px outside {outside:?} does not; in a match the tap is a game press and Esc does nothing");
}

#[test]
fn check2_idle_return() {
    let st = stage();
    for (screen, mut p) in four_screens(&st) {
        wait(&mut p, &st, 199);
        assert!(!p.leaving(), "{screen}: 19.9 s stays");
        wait(&mut p, &st, 1);
        assert_eq!(p.booth().leaving(), Some(Leave::Idle), "{screen}: 20.0 s leaves");
        assert_eq!(p.booth_out(), vec![BoothOut::ClearName, went_to_menu()], "{screen}");
    }
    for (screen, mut p) in four_screens(&st) {
        wait(&mut p, &st, 190);
        frame(&mut p, &st, 0.1, &key_down());
        wait(&mut p, &st, 199);
        assert!(!p.leaving(), "{screen}: a key at 19 s starts the count again");
        wait(&mut p, &st, 1);
        assert!(p.leaving(), "{screen}");
    }
    for (screen, mut p) in four_screens(&st) {
        for _ in 0..600 {
            frame(&mut p, &st, 0.1, &FrameInput { active: true, ..Default::default() });
        }
        assert!(!p.leaving(), "{screen}: a held finger never leaves");
    }
    // A tap at 19 s on the keypad (outside its cells) starts the count again too.
    let (_, mut k) = four_screens(&st).pop().unwrap();
    wait(&mut k, &st, 190);
    frame(&mut k, &st, 0.1, &tap(P2::new(640.0, 700.0)));
    assert!(k.keypad().is_some());
    wait(&mut k, &st, 199);
    assert!(!k.leaving());
    wait(&mut k, &st, 1);
    assert!(k.leaving());
    // A match without any press after the start does not leave; 20 s after its end it does.
    let mut m = booth_page(None);
    step(&mut m, &st, &press());
    let mut frames = 0u32;
    while !m.game().real().is_over() {
        step(&mut m, &st, &FrameInput::default());
        frames += 1;
        assert!(!m.leaving());
    }
    assert!(frames >= 2600, "a whole match: {frames}");
    wait(&mut m, &st, 199);
    assert!(!m.leaving());
    wait(&mut m, &st, 1);
    assert_eq!(m.booth().leaving(), Some(Leave::Idle));
    println!("check2: on the preview, start box, result screen and keypad 19.9 s stays and 20.0 s clears the name and leaves; a key or tap at 19 s starts again; a held finger never leaves; a match of {frames} frames (1/60 s) without a press does not leave, 20 s after its end it does");
}

#[test]
fn check3_upright_then_back() {
    let st = stage();
    let mut p = booth_page(None);
    wait(&mut p, &st, 100);
    for _ in 0..600 {
        p.frame(0.1, 720.0, 1280.0, &FrameInput::default(), &st, NOW);
    }
    assert!(p.upright() && !p.leaving());
    assert_eq!(p.booth().idle_micros(), 0, "nothing counted while upright");
    frame(&mut p, &st, 0.1, &FrameInput::default());
    assert!(!p.leaving(), "no leaving at once");
    wait(&mut p, &st, 199);
    assert!(!p.leaving());
    wait(&mut p, &st, 1);
    assert!(p.leaving(), "20 s after turning back it leaves");
    println!("check3: 60 s upright -> back: no leaving at once, 20 s later it leaves");
}

/// A store whose getting fails and whose setting does nothing.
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

    let st = stage();
    let fm = FontMetrics::built_in();
    let words = Words::parse(ENGLISH).unwrap();
    let mut p = booth_page(Some("ab-1 c!"));
    assert_eq!(p.name(), Some("AB1C"), "the name of this visit from the start");
    assert!(p.game().preview().is_some(), "the preview still runs");
    play(&mut p, &st, Autoplayer::Ideal);
    assert_eq!(stored(&p)[0].name, "AB1C", "the first match is stored with it");
    let k: Vec<&str> = p.frame_state(&st, &words, &fm).texts.iter().map(|t| t.key).collect();
    assert!(k.contains(&"res_again") && !k.contains(&"res_enter_name"), "res_again at 0 s: {k:?}");
    while p.game().over_ticks() < 54 {
        step(&mut p, &st, &FrameInput::default());
    }
    step(&mut p, &st, &press());
    assert!(p.game().real().is_over() && p.keypad().is_none(), "a press at 0.9 s does nothing");
    while p.game().over_ticks() < RESULT_PRESS_DELAY {
        step(&mut p, &st, &FrameInput::default());
    }
    step(&mut p, &st, &press());
    assert!(p.keypad().is_none(), "no keypad by itself");
    assert!(p.game().real().phase() == Phase::Ready && p.game().preview().is_none(), "the start box at 1.0 s");
    assert!(p.booth_out().is_empty(), "nothing written yet");

    // OK on the keypad writes the key once (from the start box here).
    step(&mut p, &st, &FrameInput { enter: true, keys: vec![KeyIn::Accept], active: true, ..Default::default() });
    for _ in 0..QUIET_TICKS {
        step(&mut p, &st, &FrameInput::default());
    }
    step(&mut p, &st, &keys(&[KeyIn::Backspace, KeyIn::Char('D')]));
    step(&mut p, &st, &keys(&[KeyIn::Accept]));
    assert_eq!(p.booth_out(), vec![BoothOut::WriteName("AB1D".to_string())]);

    // And from the first result screen of a page without a name.
    let mut q = booth_page(None);
    play(&mut q, &st, Autoplayer::Ideal);
    let k: Vec<&str> = q.frame_state(&st, &words, &fm).texts.iter().map(|t| t.key).collect();
    assert!(k.contains(&"res_enter_name"), "without a name the first result asks for one");
    for _ in 0..RESULT_PRESS_DELAY {
        step(&mut q, &st, &FrameInput::default());
    }
    step(&mut q, &st, &press());
    for _ in 0..QUIET_TICKS {
        step(&mut q, &st, &FrameInput::default());
    }
    step(&mut q, &st, &keys(&[KeyIn::Char('E'), KeyIn::Char('V'), KeyIn::Char('A')]));
    step(&mut q, &st, &keys(&[KeyIn::Accept]));
    assert_eq!(q.booth_out(), vec![BoothOut::WriteName("EVA".to_string())]);
    assert_eq!(stored(&q)[0].name, "EVA");

    // Storage blocked: no name at the start; a name given stays in the page.
    let mut b = Page::with_booth(DEFAULT_SEED, Blocked);
    assert_eq!(b.name(), None);
    let mut seen_over = false;
    for _ in 0..4000 {
        let pr = b.game().real().phase() == Phase::Ready || Autoplayer::Ideal.presses(b.game().real());
        b.frame(1.0 / 60.0, 1280.0, 720.0, &FrameInput { press: pr, ..Default::default() }, &st, NOW);
        if b.game().real().is_over() {
            seen_over = true;
            break;
        }
    }
    assert!(seen_over);
    for _ in 0..RESULT_PRESS_DELAY {
        b.frame(1.0 / 60.0, 1280.0, 720.0, &FrameInput::default(), &st, NOW);
    }
    b.frame(1.0 / 60.0, 1280.0, 720.0, &press(), &st, NOW);
    for _ in 0..QUIET_TICKS {
        b.frame(1.0 / 60.0, 1280.0, 720.0, &FrameInput::default(), &st, NOW);
    }
    b.frame(1.0 / 60.0, 1280.0, 720.0, &keys(&[KeyIn::Char('Z')]), &st, NOW);
    b.frame(1.0 / 60.0, 1280.0, 720.0, &keys(&[KeyIn::Accept]), &st, NOW);
    assert_eq!(b.name(), Some("Z"), "the name stays in the page");
    println!("check4: ab-1 c! -> AB1C, abcdefghij -> ABCDEFGH, empty and only other characters -> no name; with a name the first match is stored with it, res_again at 0 s, a press at 0.9 s does nothing and at 1.0 s opens the start box; OK writes the key once; with storage blocked the name stays in the page");
}

#[test]
fn check5_addresses() {
    assert!(address_ok(MENU_ADDRESS));
    let refused = ["https://example.com/", "//example.com/", "/\\example.com/", "\\\\example.com/", "..\\index.html", " //example.com/", "\t//example.com/", "javascript:0"];
    for a in refused {
        assert!(!address_ok(a), "{a:?}");
        let mut p = booth_page(None);
        assert!(!p.leaving());
        let mut b = gold_keeper::web::booth::Booth::on();
        assert!(!b.go(a, Leave::Button), "{a:?}");
        assert_eq!(b.leaving(), None, "{a:?}: the page stays");
        assert!(b.take().is_empty());
        assert!(p.booth_out().is_empty());
    }
    println!("check5: {MENU_ADDRESS} accepted; {refused:?} refused and the page stays");
}

#[test]
fn next_player_signal_leaves_in_a_match_without_storing() {
    let st = stage();
    let mut p = booth_page(Some("ADA"));
    step(&mut p, &st, &press());
    for _ in 0..600 {
        step(&mut p, &st, &FrameInput::default());
    }
    assert!(p.match_running());
    p.next_player();
    assert_eq!(p.booth().leaving(), Some(Leave::NextPlayer));
    assert_eq!(p.booth_out(), vec![went_to_menu()]);
    for _ in 0..3000 {
        step(&mut p, &st, &press());
    }
    assert!(stored(&p).is_empty(), "that match is not stored");
    println!("next player: in the middle of a match the page leaves at once and stores nothing");
}

#[test]
fn native_page_has_no_booth() {
    let st = stage();
    let mut p = Page::new(DEFAULT_SEED, MapStore::new());
    assert!(!p.games_button_shown());
    for _ in 0..600 {
        frame(&mut p, &st, 0.1, &FrameInput::default());
    }
    frame(&mut p, &st, 0.1, &escape());
    assert!(!p.leaving() && p.booth_out().is_empty(), "never leaves when idle, no Esc");
    frame(&mut p, &st, 0.1, &tap(P2::new(100.0, 130.0)));
    assert!(!p.leaving());
    assert!(p.match_running(), "a tap there is the start press");
    p.next_player();
    assert!(!p.leaving());
    println!("native: no GAMES button, 60 s idle and Esc do not leave");
}

#[test]
fn check8_old_keys_unused_and_byte_same() {
    const OLD: [(&str, &str); 2] = [("c9.bundle.v1.name", "OLDNAME \u{d55c} \t x"), ("c9.bundle.v1.reset", "1765000000000")];
    let st = stage();
    let mut store = MapStore::new();
    for (k, v) in OLD {
        store.put(k, v);
    }
    let mut p = Page::with_booth(DEFAULT_SEED, store);
    assert_eq!(p.name(), None, "the old name key is not read");
    play(&mut p, &st, Autoplayer::Ideal);
    for _ in 0..RESULT_PRESS_DELAY {
        step(&mut p, &st, &FrameInput::default());
    }
    step(&mut p, &st, &press());
    for _ in 0..QUIET_TICKS {
        step(&mut p, &st, &FrameInput::default());
    }
    step(&mut p, &st, &keys(&[KeyIn::Char('O'), KeyIn::Char('K')]));
    step(&mut p, &st, &keys(&[KeyIn::Accept]));
    let out = p.booth_out();
    assert_eq!(out, vec![BoothOut::WriteName("OK".to_string())]);
    wait(&mut p, &st, 200);
    assert_eq!(p.booth_out(), vec![BoothOut::ClearName, went_to_menu()]);
    for (k, v) in OLD {
        assert_eq!(p.store().value(k), Some(v), "{k} byte-same");
    }
    assert_ne!(NAME_KEY, OLD[0].0);
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for f in ["src/web/booth.rs", "src/web.rs", "src/main.rs", "../../web/gold-keeper/booth.js"] {
        let text = std::fs::read_to_string(root.join(f)).unwrap();
        assert!(!text.contains("c9.bundle"), "{f} names no old key");
    }
    println!("check8: c9.bundle.v1.name and c9.bundle.v1.reset not read and byte-same after a match, a name and the idle return; no source of the page names them");
}

/// Whether two boxes share an area (touching edges do not count).
fn overlap(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// The result lines with the longest values of the G5 fit check, shrunk to fit as drawn.
fn fit_lines(words: &Words, fm: &FontMetrics) -> Vec<TextItem> {
    let values = fit_values();
    let mut lines = vec![("res_title", words.text("res_title", &[]), 26.0, RES_TITLE_BASELINE), ("score", "9999".to_string(), 144.0, 262.0)];
    for key in ["fix_expired", "fix_late", "fix_never", "fix_wasted", "fix_zero", "fix_best"] {
        lines.push((key, words.text(key, &values), 22.0, 304.0));
    }
    for key in ["best_first", "best_new", "best_same", "best_below"] {
        lines.push((key, words.text(key, &values), 22.0, 334.0));
    }
    lines.push(("res_counts", words.text("res_counts", &values), 18.0, 362.0));
    for key in ["res_again", "res_enter_name"] {
        lines.push((key, words.text(key, &values), 20.0, 394.0));
    }
    result_items(lines.into_iter().map(|(k, t, s, y)| (k, t, s, WHITE, y)).collect(), fm)
}

#[test]
fn check7_the_button_covers_no_word() {
    let st = stage();
    let fm = FontMetrics::built_in();
    let plan = bake_plan();
    for (lang, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let words = Words::parse(file).unwrap();
        let button = games_button(&words);
        assert!(missing_glyphs(&plan, &button.word).is_empty(), "{lang}: the word of the button is in the glyph plan");
        let b = button.word.bounds(&fm);
        assert!(b.0 >= BUTTON.0 && b.0 + b.2 <= BUTTON.0 + BUTTON.2 && b.1 >= BUTTON.1 && b.1 + b.3 <= BUTTON.1 + BUTTON.3, "{lang}: the word {b:?} inside the box");
        let mut texts: Vec<(String, TextItem)> = Vec::new();
        let mut take = |what: &str, p: &Page<MapStore>| {
            assert!(p.games_button_shown(), "{what}");
            for t in p.frame_state(&st, &words, &fm).all_texts() {
                texts.push((what.to_string(), t.clone()));
            }
        };
        let preview = booth_page(None);
        take("preview", &preview);
        // The result screen asking for a name, and with a full BEST 3 box of long names.
        let mut store = MapStore::new();
        let rows: Vec<Row> = (0..3).map(|i| Row { name: "WWWWWWWW".to_string(), score: 9999, seed: DEFAULT_SEED, ms: NOW + i }).collect();
        store.put(KEY, &gold_keeper::board::format(&rows));
        let mut r = Page::with_booth(DEFAULT_SEED, store);
        play(&mut r, &st, Autoplayer::Ideal);
        take("result asking for a name", &r);
        let mut n = booth_page(Some("WWWWWWWW"));
        play(&mut n, &st, Autoplayer::Ideal);
        take("result with a name", &n);
        for _ in 0..RESULT_PRESS_DELAY {
            step(&mut n, &st, &FrameInput::default());
        }
        step(&mut n, &st, &press());
        take("start box with the name line", &n);
        let mut left = f64::MAX;
        for t in fit_lines(&words, &fm) {
            left = left.min(t.bounds(&fm).0);
            texts.push(("result lines with the fit values".to_string(), t));
        }
        for (what, t) in &texts {
            let tb = t.bounds(&fm);
            assert!(!overlap(tb, BUTTON), "{lang} {what}: {} {:?} {tb:?} under the button", t.key, t.text);
        }
        // The one known touch: the result box from x 200 lies 16 px under the button.
        assert_eq!(BUTTON.0 + BUTTON.2 - RESULT_BOX.0, 16.0);
        assert!(left >= 220.0 - 1e-9, "{lang}: the widest result line starts at x {left}");
        println!("check7 {lang}: {} texts measured, none under the button {BUTTON:?}; result box from x {} under it by 16 px, leftmost result line at x {left:.1}", texts.len(), RESULT_BOX.0);
    }
}
