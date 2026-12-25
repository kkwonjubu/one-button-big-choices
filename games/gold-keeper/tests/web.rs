//! G6 acceptance checks 3 and 5, and the page rules of sections 3, 5, 6 and 7
//! (docs/spec/G6_gold_keeper_web_board.md): the name flow with scripted presses, the start box
//! name button, the BEST 3 board box, the upright pause, and the web folder (assets and engine
//! loader files byte-same to their sources, the page).

use std::path::{Path, PathBuf};

use gold_keeper::board::{format, parse, MapStore, Row, KEY, NO_NAME};
use gold_keeper::font::FontMetrics;
use gold_keeper::keypad::{KeyIn, QUIET_TICKS};
use gold_keeper::screens::{panel_shapes, Frame, PanelShape, PANEL_KEYS, RESULT_PRESS_DELAY};
use gold_keeper::sheet::{Rig, P2};
use gold_keeper::view::{Stage, SCREEN_H, SCREEN_W};
use gold_keeper::web::{asset_files, board_box, to_virtual, FrameInput, Page, BOARD_BOX, NAME_BUTTON, SOUND_FILES};
use gold_keeper::words::{Words, ENGLISH, KOREAN};
use gold_keeper::{Autoplayer, Phase, DEFAULT_SEED};

fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

fn stage() -> Stage {
    Stage::new(Rig::load(&repo("materials/gold-keeper/art")).unwrap())
}

const NOW: u64 = 1_765_000_000_000;

fn press() -> FrameInput {
    FrameInput {
        press: true,
        ..Default::default()
    }
}

fn keys(k: &[KeyIn]) -> FrameInput {
    FrameInput {
        keys: k.to_vec(),
        press: k.contains(&KeyIn::Accept),
        ..Default::default()
    }
}

fn tap(p: P2) -> FrameInput {
    FrameInput {
        press: true,
        taps: vec![p],
        ..Default::default()
    }
}

/// One frame of 1/60 s (one tick) in a 1280 x 720 window.
fn step(p: &mut Page<MapStore>, st: &Stage, input: &FrameInput) {
    p.frame(1.0 / 60.0, 1280.0, 720.0, input, st, NOW + u64::from(p.game().real().clock()));
}

/// Start a match from the start screen and play it to its end.
fn play(p: &mut Page<MapStore>, st: &Stage, player: Autoplayer) {
    while p.game().real().phase() == Phase::Ready {
        step(p, st, &press());
    }
    while !p.game().real().is_over() {
        let pr = player.presses(p.game().real());
        step(p, st, &FrameInput { press: pr, ..Default::default() });
    }
}

fn idle(p: &mut Page<MapStore>, st: &Stage, frames: u32) {
    for _ in 0..frames {
        step(p, st, &FrameInput::default());
    }
}

fn keys_of(f: &Frame) -> Vec<&'static str> {
    f.texts.iter().map(|t| t.key).collect()
}

fn stored(p: &Page<MapStore>) -> Vec<Row> {
    parse(p.store().value(KEY).unwrap_or(""))
}

#[test]
fn check3_name_flow() {
    let st = stage();
    let fm = FontMetrics::built_in();
    let words = Words::parse(ENGLISH).unwrap();
    let mut p = Page::new(DEFAULT_SEED, MapStore::new());
    play(&mut p, &st, Autoplayer::Ideal);
    let score = u64::from(p.game().real().score());

    // First match -> `---` row, stored at once.
    let rows = stored(&p);
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].name.as_str(), rows[0].score, rows[0].seed), (NO_NAME, score, DEFAULT_SEED));
    let f = p.frame_state(&st, &words, &fm);
    let k = keys_of(&f);
    assert!(k.contains(&"res_enter_name") && !k.contains(&"res_again"), "{k:?}");
    assert!(f.texts.iter().any(|t| t.key == "board_name" && t.text == NO_NAME));

    // A press before 1.0 s does nothing; from 1.0 s it opens the keypad.
    for _ in 0..RESULT_PRESS_DELAY - 2 {
        step(&mut p, &st, &press());
        assert!(p.keypad().is_none());
    }
    idle(&mut p, &st, 2);
    step(&mut p, &st, &press());
    assert!(p.keypad().is_some(), "the press opens the keypad");
    let f = p.frame_state(&st, &words, &fm);
    assert_eq!(f.dark, 0.98);
    assert!(keys_of(&f).contains(&"name_title"));

    // The press that opened it does not type; then a name.
    step(&mut p, &st, &keys(&[KeyIn::Char('x')]));
    assert_eq!(p.keypad().unwrap().name(), "");
    idle(&mut p, &st, QUIET_TICKS);
    step(&mut p, &st, &keys(&[KeyIn::Char('a'), KeyIn::Char('d'), KeyIn::Char('a')]));
    step(&mut p, &st, &keys(&[KeyIn::Accept]));
    assert!(p.keypad().is_none());
    assert_eq!(p.name(), Some("ADA"));
    assert!(p.game().real().is_over(), "the Space that accepted did not go on to the result screen");

    // Same row renamed; the same result screen again, now with `res_again`.
    let rows = stored(&p);
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].name.as_str(), rows[0].score), ("ADA", score));
    let f = p.frame_state(&st, &words, &fm);
    let k = keys_of(&f);
    assert!(k.contains(&"res_again") && !k.contains(&"res_enter_name"), "{k:?}");
    assert!(f.texts.iter().any(|t| t.key == "board_name" && t.text == "ADA"));

    // The next press goes to the start box, with the name button.
    step(&mut p, &st, &press());
    assert_eq!(p.game().real().phase(), Phase::Ready);
    assert!(p.game().preview().is_none());
    let f = p.frame_state(&st, &words, &fm);
    let line = f.texts.iter().find(|t| t.key == "name_line").expect("name line on the start box");
    assert!(line.text.contains("ADA"));

    // A tap on the name line opens the keypad and does not start the match; OK goes back.
    step(&mut p, &st, &tap(P2::new(730.0, 619.0)));
    assert!(p.keypad().is_some());
    assert_eq!(p.game().real().phase(), Phase::Ready, "that tap does not start the match");
    idle(&mut p, &st, QUIET_TICKS);
    assert_eq!(p.keypad().unwrap().name(), "ADA", "it starts from the name");
    step(&mut p, &st, &keys(&[KeyIn::Backspace, KeyIn::Char('M')]));
    step(&mut p, &st, &keys(&[KeyIn::Accept]));
    assert_eq!(p.name(), Some("ADM"));
    assert_eq!(p.game().real().phase(), Phase::Ready);
    assert!(keys_of(&p.frame_state(&st, &words, &fm)).contains(&"name_line"));
    assert_eq!(stored(&p)[0].name, "ADA", "a name change on the start box renames no row");

    // Enter opens it too.
    step(&mut p, &st, &FrameInput { enter: true, keys: vec![KeyIn::Accept], ..Default::default() });
    assert!(p.keypad().is_some());
    idle(&mut p, &st, QUIET_TICKS);
    step(&mut p, &st, &keys(&[KeyIn::Accept]));
    assert!(p.keypad().is_none());

    // A later match is stored with the name; its result screen has `res_again` at once.
    play(&mut p, &st, Autoplayer::Never);
    let rows = stored(&p);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].name, "ADM");
    assert!(keys_of(&p.frame_state(&st, &words, &fm)).contains(&"res_again"));
    idle(&mut p, &st, RESULT_PRESS_DELAY);
    step(&mut p, &st, &press());
    assert!(p.keypad().is_none(), "with a name the press goes to the start box");
    assert_eq!(p.game().real().phase(), Phase::Ready);
    println!("check3: first match -> --- row -> keypad -> ADA -> same row renamed -> res_again -> start box (name line, tap and Enter open the keypad without starting) -> a later match stored as ADM");
}

#[test]
fn best_line_uses_the_stored_list_before_this_row() {
    let st = stage();
    let mut s = MapStore::new();
    let old = Row { name: "OLD".into(), score: 7, seed: DEFAULT_SEED, ms: 1 };
    let other = Row { name: "OTHER".into(), score: 9999, seed: 4242, ms: 2 };
    s.put(KEY, &format(&[old, other]));
    let mut p = Page::new(DEFAULT_SEED, s);
    play(&mut p, &st, Autoplayer::Ideal);
    assert_eq!(p.best_before(), Some(7), "same seed only, before this row");
    println!("best line: best before = 7 from the stored list (the other seed's 9999 left out)");
}

#[test]
fn board_box_rows_band_and_my_rank_below_three() {
    let words = Words::parse(ENGLISH).unwrap();
    let fm = FontMetrics::built_in();
    let mut s = MapStore::new();
    let rows: Vec<Row> = [("AA", 900), ("BB", 800), ("CC", 800), ("DD", 10)]
        .iter()
        .enumerate()
        .map(|(i, (n, sc))| Row { name: n.to_string(), score: *sc, seed: DEFAULT_SEED, ms: i as u64 })
        .collect();
    s.put(KEY, &format(&rows));
    let board = gold_keeper::board::Board::open(&mut s);
    // My row is 3rd: gold band and gold text, pulsing.
    let (boxes, texts) = board_box(&board, Some(&rows[2]), DEFAULT_SEED, 0.0, &words);
    assert_eq!(boxes[0], (BOARD_BOX, [0.0, 0.0, 0.0, 0.88]));
    let band = boxes[1];
    assert_eq!((band.0 .0, band.0 .2, band.0 .3), (456.0, 496.0, 32.0));
    let em = gold_keeper::font::em_box(&fm, "CC", 26.0, 516.0, 556.0, gold_keeper::font::Align::Left);
    assert!(band.0 .1 <= em.1 && band.0 .1 + 32.0 >= em.1 + em.3, "the band holds the row");
    let a: Vec<f32> = (0..=30).map(|i| board_box(&board, Some(&rows[2]), DEFAULT_SEED, f64::from(i) / 60.0, &words).0[1].1[3]).collect();
    let (lo, hi) = (a.iter().cloned().fold(1.0, f32::min), a.iter().cloned().fold(0.0, f32::max));
    assert!((lo - 0.10).abs() < 1e-3 && (hi - 0.28).abs() < 1e-3, "band opacity {lo}..{hi}");
    assert!((a[0] - a[30]).abs() < 1e-4, "one pulse every 0.5 s");
    let names: Vec<&str> = texts.iter().filter(|t| t.key == "board_name").map(|t| t.text.as_str()).collect();
    assert_eq!(names, ["AA", "BB", "CC"], "ties keep the earlier row higher");
    let mine = texts.iter().find(|t| t.key == "board_name" && t.text == "CC").unwrap();
    assert_eq!(&mine.colour[..3], &gold_keeper::screens::GOLD[..3]);
    assert!((0.6..=1.0).contains(&mine.colour[3]));
    let score = texts.iter().find(|t| t.key == "board_score" && t.text == "900").unwrap();
    assert_eq!((score.x, score.baseline, score.align), (936.0, 492.0, gold_keeper::font::Align::Right));
    assert!(!texts.iter().any(|t| t.key == "board_mine"));
    // My row is 4th: `board_mine` under the rows.
    let (boxes, texts) = board_box(&board, Some(&rows[3]), DEFAULT_SEED, 0.0, &words);
    assert_eq!(boxes.len(), 1, "no band");
    let m = texts.iter().find(|t| t.key == "board_mine").unwrap();
    assert_eq!((m.x, m.baseline, m.size), (704.0, 602.0, 22.0));
    assert_eq!(m.text, "YOUR RUN: #4   DD   10");
    println!("board: rows at 492/524/556, band 456..952 x 32 pulsing 0.10..0.28, my row gold; below 3: {}", m.text);
}

#[test]
fn page_texts_stay_inside_in_both_languages() {
    let st = stage();
    let fm = FontMetrics::built_in();
    for (lang, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let words = Words::parse(file).unwrap();
        let mut p = Page::new(DEFAULT_SEED, MapStore::new());
        let mut frames: Vec<Frame> = Vec::new();
        play(&mut p, &st, Autoplayer::Ideal);
        frames.push(p.frame_state(&st, &words, &fm));
        idle(&mut p, &st, RESULT_PRESS_DELAY);
        step(&mut p, &st, &press());
        frames.push(p.frame_state(&st, &words, &fm));
        idle(&mut p, &st, QUIET_TICKS);
        step(&mut p, &st, &keys(&"WWWWWWWW".chars().map(KeyIn::Char).collect::<Vec<_>>()));
        frames.push(p.frame_state(&st, &words, &fm));
        step(&mut p, &st, &keys(&[KeyIn::Accept]));
        frames.push(p.frame_state(&st, &words, &fm));
        step(&mut p, &st, &press());
        frames.push(p.frame_state(&st, &words, &fm));
        let mut count = 0;
        for f in &frames {
            for t in f.all_texts() {
                let b = t.bounds(&fm);
                assert!(b.0 >= 0.0 && b.1 >= 0.0 && b.0 + b.2 <= SCREEN_W && b.1 + b.3 <= SCREEN_H, "{lang} {} {b:?}", t.key);
                assert!(!t.text.contains('{'), "{lang} {}: {}", t.key, t.text);
                count += 1;
            }
        }
        // The start box name button and its word.
        let f = frames.last().unwrap();
        assert!(f.boxes.iter().any(|(r, _)| *r == NAME_BUTTON));
        assert!(f.edges.iter().any(|(r, c, _)| *r == NAME_BUTTON && (c[3] - 0.5).abs() < 1e-6));
        let line = f.texts.iter().find(|t| t.key == "name_line").unwrap();
        assert_eq!((line.x, line.baseline, line.size), (730.0, 628.0, 24.0));
        let lb = line.bounds(&fm);
        assert!(lb.0 >= NAME_BUTTON.0 && lb.0 + lb.2 <= NAME_BUTTON.0 + NAME_BUTTON.2, "{lang}: the name line fits its button");
        println!("page: {lang}: {} frames, {count} text boxes inside 1280x720, no unfilled placeholder", frames.len());
    }
}

#[test]
fn upright_window_holds_the_match_and_drops_input() {
    let st = stage();
    let mut p = Page::new(DEFAULT_SEED, MapStore::new());
    step(&mut p, &st, &press());
    idle(&mut p, &st, 100);
    let clock = p.game().real().clock();
    assert!(clock > 0 && !p.game().real().is_over());
    for _ in 0..300 {
        p.frame(1.0 / 60.0, 720.0, 1280.0, &press(), &st, NOW);
        assert!(p.upright());
    }
    assert_eq!(p.game().real().clock(), clock, "the clock does not move while upright");
    assert_eq!(p.game().real().recalls().len(), 0, "presses were dropped");
    // Back to wide: the first frame adds no time, even a long one.
    p.frame(0.1, 1280.0, 720.0, &FrameInput::default(), &st, NOW);
    assert!(!p.upright());
    assert_eq!(p.game().real().clock(), clock, "no ticks pile up from the pause");
    p.frame(1.0 / 60.0, 1280.0, 720.0, &FrameInput::default(), &st, NOW);
    assert_eq!(p.game().real().clock(), clock + 1, "it moves on from the same tick");
    let words = Words::parse(KOREAN).unwrap();
    let u = gold_keeper::upright::upright_screen(720.0, 1280.0, &words);
    assert_eq!(u.word.size, 40.0, "8% of 720 is 57.6, at most 40 for Korean");
    let e = gold_keeper::upright::upright_screen(720.0, 1280.0, &Words::parse(ENGLISH).unwrap());
    assert!((e.word.size - 57.6).abs() < 1e-9);
    let fm = FontMetrics::built_in();
    for w in [&u, &e] {
        let b = w.word.bounds(&fm);
        assert!(b.0 >= 0.0 && b.0 + b.2 <= 720.0 && b.1 >= 0.0 && b.1 + b.3 <= 1280.0, "{b:?}");
    }
    assert_eq!(u.shapes.len(), 4, "two phones, the arc and its head");
    println!("upright: clock held at {clock} over 300 upright frames, presses dropped; back at 1280x720 the first frame adds no time, the next adds one tick");
}

#[test]
fn taps_map_to_the_virtual_screen() {
    let p = to_virtual(P2::new(640.0, 360.0), 1280.0, 720.0);
    assert_eq!((p.x, p.y), (640.0, 360.0));
    // A 2560 x 1080 window: scale 1.5, 320 px bars at the sides.
    let p = to_virtual(P2::new(320.0 + 730.0 * 1.5, 619.0 * 1.5), 2560.0, 1080.0);
    assert!((p.x - 730.0).abs() < 1e-9 && (p.y - 619.0).abs() < 1e-9);
}

// ---------------------------------------------------------------------------------------
// The web folder (check 5).

/// SHA-256 of some bytes, as lower-case hex.
fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
        0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
        0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
        0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

fn sha_of(p: &Path) -> String {
    sha256(&std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display())))
}

fn files_under(dir: &Path, base: &Path, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            files_under(&p, base, out);
        } else {
            out.push(p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/"));
        }
    }
}

#[test]
fn sha256_of_known_strings() {
    assert_eq!(sha256(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn check5_assets_are_byte_same_to_materials() {
    let assets = repo("web/gold-and-gone/assets");
    let mut want: Vec<String> = asset_files().into_iter().map(|(a, _)| a).collect();
    want.sort();
    let mut have = Vec::new();
    files_under(&assets, &assets, &mut have);
    // The cover picture of G18 is no loaded file: byte-same to its file under materials/captures/.
    have.retain(|f| f != "cover.jpg");
    assert_eq!(sha_of(&assets.join("cover.jpg")), sha_of(&repo("materials/captures/ko/gold-keeper_cover.jpg")), "cover.jpg");
    have.sort();
    assert_eq!(have, want, "exactly the files the game loads and the three license texts");
    for (a, m) in asset_files() {
        assert_eq!(sha_of(&assets.join(&a)), sha_of(&repo("materials").join(&m)), "{a}");
    }
    println!("check5: {} files under web/gold-and-gone/assets/, each with the SHA-256 of its file under materials/", want.len());
}

#[test]
fn every_picture_the_game_loads_fits_the_texture_limit() {
    let limit = gold_keeper::render::MAX_TEXTURE_SIDE;
    let mut count = 0;
    let mut largest = (0, 0, String::new());
    for (_, m) in asset_files() {
        if !m.ends_with(".png") {
            continue;
        }
        let b = std::fs::read(repo("materials").join(&m)).unwrap();
        assert_eq!(&b[..8], b"\x89PNG\r\n\x1a\n", "{m}: a PNG");
        assert_eq!(&b[12..16], b"IHDR", "{m}: the header chunk first");
        let w = u32::from_be_bytes([b[16], b[17], b[18], b[19]]);
        let h = u32::from_be_bytes([b[20], b[21], b[22], b[23]]);
        assert!(w <= limit && h <= limit, "{m}: {w} x {h} is above {limit}");
        if w.max(h) > largest.0.max(largest.1) {
            largest = (w, h, m.clone());
        }
        count += 1;
    }
    assert!(count > 0);
    println!("texture limit: {count} pictures the game loads, each at most {limit} px on a side (from the PNG headers); largest {} x {} ({})", largest.0, largest.1, largest.2);
}

/// The version of a package in Cargo.lock.
fn locked(name: &str) -> String {
    let lock = std::fs::read_to_string(repo("Cargo.lock")).unwrap();
    let at = lock.find(&format!("name = \"{name}\"\n")).unwrap_or_else(|| panic!("{name} in Cargo.lock"));
    let rest = &lock[at..];
    let v = rest.lines().nth(1).unwrap();
    v.trim_start_matches("version = \"").trim_end_matches('"').to_string()
}

/// The folder of a crate in the local registry, at a version.
fn crate_dir(name: &str, version: &str) -> PathBuf {
    let home = std::env::var("CARGO_HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap()).join(".cargo"));
    let src = home.join("registry/src");
    for e in std::fs::read_dir(&src).unwrap() {
        let p = e.unwrap().path().join(format!("{name}-{version}"));
        if p.is_dir() {
            return p;
        }
    }
    panic!("{name} {version} not in the registry");
}

#[test]
fn check5_engine_loader_files_are_byte_same_and_listed() {
    let table = std::fs::read_to_string(repo("docs/third-party.tsv")).unwrap();
    let mut lines = table.lines();
    assert_eq!(lines.next(), Some("path\tsha256\tsource\tpath_in_crate\tlicense"));
    let rows: Vec<Vec<&str>> = lines.map(|l| l.split('\t').collect()).collect();
    assert_eq!(rows.iter().filter(|r| r[0].starts_with("web/shared/")).count(), 2);
    for (file, krate, inner) in [("gl.js", "miniquad", "js/gl.js"), ("audio.js", "quad-snd", "js/audio.js")] {
        let version = locked(krate);
        let ours = repo("web/shared").join(file);
        let theirs = crate_dir(krate, &version).join(inner);
        assert_eq!(std::fs::read(&ours).unwrap(), std::fs::read(&theirs).unwrap(), "{file} is byte-same to {krate} {version} {inner}");
        let row = rows.iter().find(|r| r[0] == format!("web/shared/{file}")).expect("a row");
        assert_eq!(row.len(), 5);
        assert_eq!(row[1], sha_of(&ours));
        assert_eq!(row[2], format!("{krate} {version}"));
        assert_eq!(row[3], inner);
        assert!(row[4].contains("MIT") && row[4].contains("Apache-2.0"));
        println!("check5: {file} = {krate} {version} {inner}, SHA-256 {}", row[1]);
    }
}

#[test]
fn page_file_follows_section_1() {
    let html = std::fs::read_to_string(repo("web/gold-and-gone/index.html")).unwrap();
    assert!(html.contains("<html lang=\"ko\">"));
    assert!(html.contains("<meta charset=\"utf-8\">"));
    assert!(html.contains("user-scalable=no") && html.contains("maximum-scale=1"));
    assert!(html.contains("overflow: hidden") && html.contains("user-select: none") && html.contains("touch-action: none"));
    let korean = Words::parse(KOREAN).unwrap();
    let title_line = format!("<title>{}</title>", korean.text("title", &[]));
    let hangul: Vec<&str> = html.lines().filter(|l| l.chars().any(gold_keeper::words::is_hangul)).collect();
    let page_words: Vec<String> = std::fs::read_to_string(repo("docs/spec/G12_words_ko.tsv")).unwrap().lines().skip(1).map(|l| l.split_once('\t').map(|(k, t)| format!("\"{k}\": \"{t}\"")).unwrap()).collect();
    assert_eq!(hangul[0], title_line.as_str(), "the title line is the first Hangul");
    assert!(hangul[1..].iter().all(|l| page_words.iter().any(|w| l.trim_end_matches(',') == w)), "the other Hangul lines are the words of G12_words_ko.tsv in the data block");
    // The page icon: no request for /favicon.ico, so no 404 in the console.
    let head = &html[html.find("<head>").expect("head")..html.find("</head>").expect("end of head")];
    assert!(head.lines().any(|l| l.trim() == "<link rel=\"icon\" href=\"data:,\">"), "the icon line in the head");
    let order = ["\"wasm\": \"gold_and_gone.wasm\"", "src=\"../shared/shell.js\"", "src=\"../shared/gl.js\"", "src=\"../shared/audio.js\"", "src=\"../shared/sound_wake.js\"", "src=\"../shared/local_store.js\""];
    let at: Vec<usize> = order.iter().map(|s| html.find(s).unwrap_or_else(|| panic!("{s}"))).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "script order {at:?}");
    for js in ["sound_wake.js", "local_store.js"] {
        let text = std::fs::read_to_string(repo("web/shared").join(js)).unwrap();
        assert!(text.starts_with("// ") && text.lines().next().unwrap().len() > 20, "{js}: a one-line header");
        assert!(text.is_ascii());
    }
    let store = std::fs::read_to_string(repo("web/shared/local_store.js")).unwrap();
    assert!(!store.contains("fetch(") && !store.contains("XMLHttpRequest") && !store.contains("sessionStorage") && !store.contains("indexedDB"), "no server, no other storage");
    let wake = std::fs::read_to_string(repo("web/shared/sound_wake.js")).unwrap();
    for e in ["touchend", "pointerup", "click", "keydown"] {
        assert!(wake.contains(&format!("\"{e}\"")), "{e}");
    }
    assert!(!wake.contains("\"touchstart\""), "a touch start is not yet a gesture");
    println!("page: lang ko, UTF-8, no zoom, no scroll or selection or touch gestures, script order kept, title line {title_line}, icon line data:, in the head");
}

// ---- G34 2.3 (docs/spec/G34_preview_rings_and_clean_result_screens.md): the panels ----

/// The panel shapes and panel words a frame draws, as the renderer takes them.
fn panels_of(f: &Frame) -> (Vec<PanelShape>, Vec<&'static str>) {
    (panel_shapes(f), f.panel_texts.iter().map(|t| t.key).filter(|k| PANEL_KEYS.contains(k)).collect())
}

/// What is drawn in every frame of a match, the preview and the start box: the hexagon, the
/// BANK button and the map with its circle, path, camp, base and scout dot, with the label and
/// number of the hexagon and the word, key hint and label of the button and the map.
const ALWAYS: [PanelShape; 8] = [
    PanelShape::Hexagon,
    PanelShape::BankButton,
    PanelShape::MapBox,
    PanelShape::MapCircle,
    PanelShape::MapPath,
    PanelShape::MapCamp,
    PanelShape::MapBase,
    PanelShape::MapScout,
];
const ALWAYS_WORDS: [&str; 5] = ["hud_kept", "score", "btn_bank", "btn_hint", "map_label"];

fn has_all_panels(f: &Frame) -> bool {
    let (shapes, words) = panels_of(f);
    ALWAYS.iter().all(|s| shapes.contains(s)) && ALWAYS_WORDS.iter().all(|k| words.contains(k))
}

#[test]
fn g34_2_3_the_result_screen_draws_no_panel() {
    let st = stage();
    let fm = FontMetrics::built_in();
    for (lang, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let words = Words::parse(file).unwrap();
        let mut p = Page::new(DEFAULT_SEED, MapStore::new());
        // The preview, then the match tick by tick; the last frame before the phase is Over.
        assert!(has_all_panels(&p.frame_state(&st, &words, &fm)), "{lang}: the preview draws the panels");
        while p.game().real().phase() == Phase::Ready {
            step(&mut p, &st, &press());
        }
        let mut last = None;
        let mut frames = 0;
        while !p.game().real().is_over() {
            let f = p.frame_state(&st, &words, &fm);
            assert!(has_all_panels(&f), "{lang}: clock {}: a frame of the match draws every panel", p.game().real().clock());
            last = Some((p.game().real().clock(), f));
            frames += 1;
            let pr = Autoplayer::Ideal.presses(p.game().real());
            step(&mut p, &st, &FrameInput { press: pr, ..Default::default() });
        }
        let (last_clock, last) = last.unwrap();
        let (shapes, panel_words) = panels_of(&last);
        assert!(has_all_panels(&last));
        println!("G34 2.3 {lang}: the last tick before the end (clock {last_clock}) draws {shapes:?} and {panel_words:?}");

        // The result screen, without and with the name keypad over it.
        let mut seen = Vec::new();
        let f = p.frame_state(&st, &words, &fm);
        seen.push(("the result screen", f));
        idle(&mut p, &st, RESULT_PRESS_DELAY);
        let f = p.frame_state(&st, &words, &fm);
        seen.push(("the result screen after 1 s", f));
        step(&mut p, &st, &press());
        assert!(p.keypad().is_some(), "{lang}: the keypad is open");
        let f = p.frame_state(&st, &words, &fm);
        seen.push(("the name keypad over the result screen", f));
        for (what, f) in &seen {
            let (shapes, panel_words) = panels_of(f);
            // No panel shape, and no panel word or number: the only `score` is the line of the
            // result box.
            assert!(shapes.is_empty(), "{lang}: {what} draws {shapes:?}");
            assert!(f.panel_texts.is_empty(), "{lang}: {what}: no panel word {:?}", f.panel_texts.iter().map(|t| t.key).collect::<Vec<_>>());
            assert!(f.texts.iter().all(|t| t.key == "score" || !PANEL_KEYS.contains(&t.key)), "{lang}: {what}: {panel_words:?}");
            if *what != "the name keypad over the result screen" {
                for key in ["res_title", "score"] {
                    let n = f.texts.iter().filter(|t| t.key == key).count();
                    assert_eq!(n, 1, "{lang}: {what}: {key} once in the result box");
                }
                let score = f.texts.iter().find(|t| t.key == "score").unwrap();
                assert_eq!(score.text, p.game().real().score().to_string());
            }
            println!("G34 2.3 {lang}: {what}: panel shapes {shapes:?}, panel words {panel_words:?}, texts {}", f.all_texts().count());
        }
        println!("G34 2.3 {lang}: {frames} frames of the match drew every panel");
    }
    // The start box from the second match on draws the panels too.
    let words = Words::parse(ENGLISH).unwrap();
    let mut p = Page::new(DEFAULT_SEED, MapStore::new());
    play(&mut p, &st, Autoplayer::Ideal);
    idle(&mut p, &st, RESULT_PRESS_DELAY);
    step(&mut p, &st, &press());
    idle(&mut p, &st, QUIET_TICKS);
    step(&mut p, &st, &keys(&"AB".chars().map(KeyIn::Char).collect::<Vec<_>>()));
    step(&mut p, &st, &keys(&[KeyIn::Accept]));
    assert!(p.keypad().is_none() && p.game().real().is_over());
    step(&mut p, &st, &press());
    assert_eq!(p.game().real().phase(), Phase::Ready, "the start box");
    assert!(has_all_panels(&p.frame_state(&st, &words, &fm)), "the start box draws the panels");
}

#[test]
fn g34_2_3_a_tap_where_the_bank_button_was_does_what_a_tap_elsewhere_does() {
    use gold_keeper::view::layout::BANK;
    let st = stage();
    let fm = FontMetrics::built_in();
    let words = Words::parse(ENGLISH).unwrap();
    let bank = P2::new(BANK.0 + BANK.2 / 2.0, BANK.1 + BANK.3 / 2.0);
    let elsewhere = P2::new(1100.0, 250.0);
    let mut pages = [bank, elsewhere].map(|_| Page::new(DEFAULT_SEED, MapStore::new()));
    for p in pages.iter_mut() {
        play(p, &st, Autoplayer::Ideal);
    }
    let state = |p: &Page<MapStore>| format!("{:?} {:?} {} {:?}", p.frame_state(&st, &words, &fm), p.keypad().is_some(), p.game().real().clock(), stored(p));
    assert_eq!(state(&pages[0]), state(&pages[1]));
    // Before 1.0 s: the tap does nothing, wherever it lands; then it opens the keypad.
    for (i, at) in [bank, elsewhere].into_iter().enumerate() {
        step(&mut pages[i], &st, &tap(at));
    }
    assert_eq!(state(&pages[0]), state(&pages[1]), "a tap before 1.0 s");
    assert!(pages.iter().all(|p| p.keypad().is_none()));
    for p in pages.iter_mut() {
        idle(p, &st, RESULT_PRESS_DELAY);
    }
    for (i, at) in [bank, elsewhere].into_iter().enumerate() {
        step(&mut pages[i], &st, &tap(at));
    }
    assert_eq!(state(&pages[0]), state(&pages[1]), "a tap from 1.0 s");
    assert!(pages.iter().all(|p| p.keypad().is_some()), "the keypad opens");
    println!("G34 2.3: a tap at x {}, y {} (where BANK was) and one at x {}, y {} do the same on the result screen: nothing before 1.0 s, the name keypad from then on", bank.x, bank.y, elsewhere.x, elsewhere.y);
}

/// The samples of a WAV file by its content: RIFF/WAVE, a `fmt ` chunk with PCM (format 1) at 16 bit,
/// and a `data` chunk. Anything else is an error.
fn wav_pcm16(bytes: &[u8]) -> Result<Vec<i16>, String> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("no RIFF/WAVE head".into());
    }
    let (mut at, mut format, mut samples) = (12usize, None, None);
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let size = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap()) as usize;
        let body = bytes.get(at + 8..at + 8 + size).ok_or("a chunk runs past the end")?;
        if id == b"fmt " {
            if body.len() < 16 {
                return Err("short fmt chunk".into());
            }
            format = Some((u16::from_le_bytes([body[0], body[1]]), u16::from_le_bytes([body[14], body[15]])));
        } else if id == b"data" {
            samples = Some(body.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>());
        }
        at += 8 + size + size % 2;
    }
    match (format, samples) {
        (Some((1, 16)), Some(s)) => Ok(s),
        (Some((f, b)), Some(_)) => Err(format!("format {f}, {b} bit")),
        _ => Err("no fmt or no data chunk".into()),
    }
}

#[test]
fn g30_check1_every_sound_is_wav_and_no_ogg_is_left() {
    // Every sound file the game loads, under materials/ and in both web sets.
    for f in SOUND_FILES {
        assert!(f.ends_with(".wav"), "{f}: the name ends in .wav");
        let mut places = vec![repo("materials").join(f)];
        for set in ["web", "web_en"] {
            places.push(repo(set).join("gold-and-gone/assets").join(f));
        }
        for p in places {
            let bytes = std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            let s = wav_pcm16(&bytes).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            assert!(!s.is_empty(), "{}: samples", p.display());
        }
    }
    // No file in the tree has a name that ends in .ogg (the tree holds the tracked files).
    let mut all = Vec::new();
    for top in std::fs::read_dir(repo("")).unwrap() {
        let p = top.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if name == ".git" || name == "target" {
            continue;
        }
        if p.is_dir() {
            files_under(&p, &repo(""), &mut all);
        } else {
            all.push(name);
        }
    }
    let ogg: Vec<&String> = all.iter().filter(|f| f.to_ascii_lowercase().ends_with(".ogg")).collect();
    assert!(ogg.is_empty(), "no .ogg file: {ogg:?}");
    // The two louder files of G30 2.5: no sample at the largest or the smallest 16 bit value.
    for f in ["sound/whoosh.wav", "sound/wind.wav"] {
        let s = wav_pcm16(&std::fs::read(repo("materials").join(f)).unwrap()).unwrap();
        let (lo, hi) = (s.iter().min().unwrap(), s.iter().max().unwrap());
        assert!(*lo > i16::MIN && *hi < i16::MAX, "{f}: samples from {lo} to {hi}");
        println!("G30 check 1: {f}: {} samples from {lo} to {hi}", s.len());
    }
    println!("G30 check 1: the {} sounds of Gold Keeper are 16 bit PCM WAV files with .wav names under materials/ and in both web sets; no .ogg among {} files in the tree", SOUND_FILES.len(), all.len());
}

#[test]
fn g30_check11a_no_translate_line_once_in_each_head() {
    const LINE: &str = "<meta name=\"google\" content=\"notranslate\">";
    let pages = ["index.html", "board.html", "gold-and-gone/index.html", "frontline-swap/index.html"];
    for set in ["web", "web_en"] {
        for page in pages {
            let html = std::fs::read_to_string(repo(set).join(page)).unwrap();
            assert_eq!(html.matches(LINE).count(), 1, "{set}/{page}: the line once");
            let head = html.split_once("<head>").unwrap().1.split_once("</head>").unwrap().0;
            assert!(head.contains(LINE), "{set}/{page}: inside the head");
            let charset = head.find("<meta charset=\"utf-8\">\n").unwrap();
            assert_eq!(head.find(LINE).unwrap(), charset + "<meta charset=\"utf-8\">\n".len(), "{set}/{page}: right after the charset line");
        }
        // Not in the licenses pages (G30 2.6).
        let lic = std::fs::read_to_string(repo(set).join("licenses.html")).unwrap();
        assert!(!lic.contains("notranslate"), "{set}/licenses.html: no line");
    }
    println!("G30 check 11 a: the line stands once, inside the head right after the charset line, in the 8 pages; not in the licenses pages");
}
