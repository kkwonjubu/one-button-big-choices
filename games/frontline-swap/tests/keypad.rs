//! Checks 3 and 4 of docs/spec/G10b_frontline_swap_web_board.md (section 7): the name keypad,
//! and the name flow of the page with scripted presses and no window. Also the pure part of
//! check 9: the page scenes of the picture check have every part inside 960 x 540, no two
//! parts overlapping and every glyph in the plan.

use std::sync::OnceLock;

use frontline_swap::board::keypad::{cells, key_at, keypad_layer, name_line, on_name_line, Key, KeyIn, Keypad, Physical, CELL, CELL_GAP, FIRST_CELL, NAME_LINE_BASELINE, NAME_LINE_BOX};
use frontline_swap::board::scores::{best3, part_problems, MapStore, Row, KEY, NO_NAME};
use frontline_swap::board::screen::{labels, page_scenes, page_screen};
use frontline_swap::board::view::{art_dir, load_art, outside_pictures, Art, Draw, Pictures, What};
use frontline_swap::board::words::{word_glyph_sheets, Words};
use frontline_swap::board::{SCREEN_H, SCREEN_W};
use frontline_swap::control::{KeypadFrom, Page, PageInput, Press};
use frontline_swap::{Autoplayer, Phase, DEFAULT_SEED};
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

fn centre(r: (f64, f64, f64, f64)) -> (f64, f64) {
    (r.0 + r.2 / 2.0, r.1 + r.3 / 2.0)
}

/// A keypad past its first 0.5 s.
fn ready_keypad(name: &str) -> Keypad {
    let mut k = Keypad::open(name);
    k.advance(500_000);
    k
}

fn char_keys(s: &str) -> Vec<KeyIn> {
    s.chars().map(|c| KeyIn::plain(Physical::Char(c))).collect()
}

#[test]
fn check3_every_cell_maps_to_its_key() {
    let all = cells();
    assert_eq!(all.len(), 38, "36 letters and digits, DEL and OK");
    for (key, r) in &all {
        for p in [centre(*r), (r.0, r.1), (r.0 + r.2 - 0.01, r.1 + r.3 - 0.01)] {
            assert_eq!(key_at(p), Some(*key), "{key:?} at {p:?}");
        }
    }
    // The first cell, the gaps and places outside the cells do nothing.
    assert_eq!(all[0], (Key::Char('1'), (FIRST_CELL.0, FIRST_CELL.1, CELL.0, CELL.1)));
    assert_eq!(key_at((FIRST_CELL.0 + CELL.0 + CELL_GAP / 2.0, FIRST_CELL.1 + 10.0)), None, "the gap between two cells");
    assert_eq!(key_at((FIRST_CELL.0 + 10.0, FIRST_CELL.1 + CELL.1 + CELL_GAP / 2.0)), None, "the gap between two rows");
    assert_eq!(key_at((10.0, 10.0)), None);
    assert_eq!(key_at((900.0, 500.0)), None);
    let del = all.iter().find(|(k, _)| *k == Key::Del).unwrap().1;
    let ok = all.iter().find(|(k, _)| *k == Key::Ok).unwrap().1;
    assert_eq!((del.2, del.3, ok.2, ok.3), (174.0, 66.0, 174.0, 66.0));
    assert_eq!(del.0, FIRST_CELL.0 + 6.0 * (CELL.0 + CELL_GAP));
    assert_eq!(ok.0, FIRST_CELL.0 + 8.0 * (CELL.0 + CELL_GAP));
    // A tap on a cell types it.
    let mut k = ready_keypad("");
    for c in ['A', '7', 'Z'] {
        let r = all.iter().find(|(key, _)| *key == Key::Char(c)).unwrap().1;
        k.input(&[centre(r)], &[]);
    }
    k.input(&[centre(del)], &[]);
    assert_eq!(k.name(), "A7");
    assert_eq!(k.input(&[centre(ok)], &[]), Some("A7".to_string()));
    println!("check3: 38 cells, each maps to its key at its centre and corners; gaps and outside do nothing; DEL and OK 174 x 66 from columns 6 and 8");
}

#[test]
fn check3_at_most_8_and_empty_refused() {
    let mut k = ready_keypad("");
    assert_eq!(k.input(&[], &[KeyIn::plain(Physical::Accept)]), None, "an empty name is refused");
    assert!(k.refused_now());
    k.advance(1_499_999);
    assert!(k.refused_now(), "steady for 1.5 s");
    k.advance(1);
    assert!(!k.refused_now());
    k.input(&[], &char_keys("ABCDEFGHIJ"));
    assert_eq!(k.name(), "ABCDEFGH", "at most 8");
    k.input(&[], &[KeyIn::plain(Physical::Backspace)]);
    assert_eq!(k.name(), "ABCDEFG");
    k.input(&[], &char_keys("x"));
    assert_eq!(k.name(), "ABCDEFGX", "a letter key by its place types the upper-case letter");
    assert_eq!(k.input(&[], &[KeyIn::plain(Physical::Accept)]), Some("ABCDEFGX".to_string()));
    println!("check3: at most 8 letters; an empty name is refused and the hint stays steady 1.5 s; Backspace removes the last");
}

#[test]
fn check3_quiet_first_half_second() {
    let mut k = Keypad::open("");
    k.advance(499_999);
    let one = key_at(centre(cells()[10].1)).unwrap();
    assert_eq!(one, Key::Char('A'));
    k.input(&[centre(cells()[10].1)], &char_keys("B"));
    assert_eq!(k.name(), "", "no input in the first 0.5 s");
    k.advance(1);
    k.input(&[centre(cells()[10].1)], &char_keys("B"));
    assert_eq!(k.name(), "AB", "taps first, then keys");
    println!("check3: nothing counts before 0.5 s after the keypad opens; at 0.5 s a tap and a key both count");
}

#[test]
fn check3_two_keys_in_one_frame_keep_their_order() {
    let mut k = ready_keypad("");
    k.input(&[], &char_keys("QZ"));
    k.input(&[], &char_keys("ZQ"));
    k.input(&[], &[KeyIn::plain(Physical::Char('5')), KeyIn::plain(Physical::Backspace), KeyIn::plain(Physical::Char('9'))]);
    assert_eq!(k.name(), "QZZQ9");
    println!("check3: two and three keys in one frame count in the order they were pressed: {}", k.name());
}

#[test]
fn check3_ctrl_alt_cmd_add_nothing() {
    let mut k = ready_keypad("AB");
    let held = |key| KeyIn { key, ctrl_alt_cmd: true };
    k.input(&[], &[held(Physical::Char('C')), held(Physical::Char('1')), held(Physical::Backspace)]);
    assert_eq!(k.name(), "AB");
    assert_eq!(k.input(&[], &[held(Physical::Accept)]), None);
    k.input(&[], &[held(Physical::Char('V')), KeyIn::plain(Physical::Char('D'))]);
    assert_eq!(k.name(), "ABD");
    println!("check3: keys held with Ctrl, Alt or Cmd type nothing, delete nothing and accept nothing");
}

/// The page around the default seed in a 960 x 540 window, with its own browser clock.
struct Script {
    page: Page<MapStore>,
    ms: u64,
}

impl Script {
    fn new(store: MapStore) -> Script {
        Script { page: Page::new(DEFAULT_SEED, store), ms: 1_800_000_000_000 }
    }

    fn frame(&mut self, seconds: f64, input: PageInput) {
        self.ms += (seconds * 1000.0) as u64;
        self.page.frame(seconds, SCREEN_W, SCREEN_H, &input, self.ms).expect("not upright");
    }

    fn idle(&mut self, frames: u32) {
        for _ in 0..frames {
            self.frame(0.1, PageInput::default());
        }
    }

    /// A press anywhere outside the name line (a click, which is also a tap there).
    fn press(&mut self) {
        self.frame(0.1, PageInput { presses: vec![Press::Pointer], taps: vec![(480.0, 520.0)], ..PageInput::default() });
    }

    fn keys(&mut self, keys: Vec<KeyIn>) {
        self.frame(0.1, PageInput { keys, ..PageInput::default() });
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
            self.frame(1.0 / 60.0, PageInput { presses, ..PageInput::default() });
        }
    }

    fn stored(&self) -> Vec<Row> {
        frontline_swap::board::scores::parse(self.page.store().value(KEY).unwrap())
    }
}

#[test]
fn check4_name_flow() {
    let mut s = Script::new(MapStore::new());
    s.play();
    let replays = s.page.control().replays();
    let first = s.stored();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].name, NO_NAME, "the first match is stored at once as ---");
    assert_eq!(first[0].mm, s.page.control().real().distance());
    assert_eq!(s.page.mine(), Some(&first[0]));
    // The result screen: from the end, 0.1 s frames; a press in the frame at 1.4 s does
    // nothing, at 1.5 s it opens the keypad.
    s.idle(13);
    s.press();
    assert!((s.page.control().over_seconds() - 1.4).abs() < 1e-9);
    assert!(s.page.keypad().is_none(), "nothing at 1.4 s");
    assert_eq!(s.page.control().real().phase(), Phase::Over);
    s.press();
    assert!((s.page.control().over_seconds() - 1.5).abs() < 1e-9);
    assert_eq!(s.page.keypad_from(), Some(KeypadFrom::Result), "the keypad opens at 1.5 s");
    assert_eq!(s.page.control().replays(), replays, "that press is not a match press");
    // The press that opened it does not type; then a name.
    s.keys(char_keys("A"));
    assert_eq!(s.page.keypad().unwrap().name(), "");
    s.idle(4);
    s.keys(char_keys("ANNA"));
    assert_eq!(s.page.keypad().unwrap().name(), "ANNA");
    // OK by a tap on its cell (a click: also a press, which is not a match press).
    let ok = cells().into_iter().find(|(k, _)| *k == Key::Ok).unwrap().1;
    s.frame(0.1, PageInput { presses: vec![Press::Pointer], taps: vec![centre(ok)], ..PageInput::default() });
    assert!(s.page.keypad().is_none());
    assert_eq!(s.page.name(), Some("ANNA"));
    let renamed = s.stored();
    assert_eq!(renamed, vec![Row { name: "ANNA".to_string(), ..first[0].clone() }], "the same row renamed");
    assert_eq!(s.page.mine(), Some(&renamed[0]));
    assert_eq!(s.page.control().real().phase(), Phase::Over, "the same result screen again");
    assert_eq!(s.page.control().over_seconds(), 0.0, "the 1.5 s start again from the OK");
    assert!(!s.page.control().replay_ready());
    // 1.4 s after the OK a press does nothing; 1.5 s after it, it goes to the start band.
    s.idle(13);
    s.press();
    assert_eq!(s.page.control().real().phase(), Phase::Over, "nothing 1.4 s after the OK");
    s.press();
    assert_eq!(s.page.control().real().phase(), Phase::Ready, "the start band 1.5 s after the OK");
    assert_eq!(s.page.control().replays(), replays + 1);
    assert!(s.page.on_start_band() && s.page.name_line_shown());
    assert_eq!(s.page.control().real().clock(), 0, "no match started");
    assert_eq!(s.stored().len(), 1);
    // A tap on the name line opens the keypad with the name and starts no match; OK goes back.
    s.frame(0.1, PageInput { presses: vec![Press::Pointer], taps: vec![centre(NAME_LINE_BOX)], ..PageInput::default() });
    assert_eq!(s.page.keypad_from(), Some(KeypadFrom::StartBand));
    assert_eq!(s.page.keypad().unwrap().name(), "ANNA");
    assert_eq!(s.page.control().real().phase(), Phase::Ready, "the tap on the name line starts no match");
    s.idle(5);
    s.keys(vec![KeyIn::plain(Physical::Backspace), KeyIn::plain(Physical::Char('E'))]);
    s.frame(0.1, PageInput { presses: vec![Press::Space], keys: vec![KeyIn::plain(Physical::Accept)], ..PageInput::default() });
    assert!(s.page.keypad().is_none());
    assert_eq!(s.page.name(), Some("ANNE"));
    assert_eq!(s.page.control().real().phase(), Phase::Ready, "OK goes back to the start band and starts no match");
    assert_eq!(s.stored().len(), 1, "a name from the start band renames no row");
    // Enter opens it too; OK on the same name.
    s.frame(0.1, PageInput { enter: true, keys: vec![KeyIn::plain(Physical::Accept)], ..PageInput::default() });
    assert_eq!(s.page.keypad_from(), Some(KeypadFrom::StartBand));
    s.idle(5);
    s.keys(vec![KeyIn::plain(Physical::Accept)]);
    assert!(s.page.keypad().is_none());
    assert_eq!(s.page.control().real().phase(), Phase::Ready);
    // A later match is stored with the name, and its result screen needs no name.
    s.play();
    let rows = s.stored();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].name, "ANNE", "a later match is stored with the name");
    assert_eq!(s.page.mine(), Some(&rows[1]));
    s.idle(14);
    s.press();
    assert!(s.page.keypad().is_none());
    assert_eq!(s.page.control().real().phase(), Phase::Ready, "with a name a press at 1.5 s goes to the start band");
    println!(
        "check4: first match stored as --- ({} mm); press at 1.4 s nothing, at 1.5 s keypad; ANNA + OK renamed that row; press 1.4 s after OK nothing, 1.5 s start band, no match started; name line tap and Enter open the keypad, no match; next match stored as {}",
        rows[0].mm, rows[1].name
    );
}

#[test]
fn check4_the_name_from_a_result_stays_in_memory_mode() {
    // The same flow when storage is blocked: the board shows the row with the name.
    #[derive(Clone, Debug, Default)]
    struct Blocked;
    impl frontline_swap::board::scores::Store for Blocked {
        fn get(&mut self, _: &str) -> frontline_swap::board::scores::Got {
            frontline_swap::board::scores::Got::Failed
        }
        fn set(&mut self, _: &str, _: &str) {}
    }
    let mut page = Page::new(DEFAULT_SEED, Blocked);
    let mut ms = 0;
    let mut frame = |page: &mut Page<Blocked>, seconds: f64, input: PageInput| {
        ms += 100;
        page.frame(seconds, SCREEN_W, SCREEN_H, &input, ms).unwrap();
    };
    while page.control().real().phase() != Phase::Over {
        let m = page.control().real();
        let press = m.phase() == Phase::Ready || (m.phase() == Phase::Walking && Autoplayer::Planner.presses(m));
        frame(&mut page, 1.0 / 60.0, PageInput { presses: if press { vec![Press::Pointer] } else { vec![] }, ..PageInput::default() });
    }
    for _ in 0..15 {
        frame(&mut page, 0.1, PageInput::default());
    }
    frame(&mut page, 0.1, PageInput { presses: vec![Press::Space], ..PageInput::default() });
    for _ in 0..5 {
        frame(&mut page, 0.1, PageInput::default());
    }
    frame(&mut page, 0.1, PageInput { keys: [char_keys("BO"), vec![KeyIn::plain(Physical::Accept)]].concat(), ..PageInput::default() });
    assert_eq!(page.board().rows().len(), 1);
    assert_eq!(page.board().rows()[0].name, "BO");
    assert_eq!(page.board().mode(), frontline_swap::board::scores::Mode::Memory);
    println!("check4: with storage blocked the page plays, and the board of the visit holds the renamed row (memory mode)");
}

fn all_glyphs_in_plan(p: &Pictures) -> usize {
    let mut n = 0;
    for l in labels(p) {
        let (_, missing) = l.quads(layout());
        assert!(missing.is_empty(), "{} {:?}: {missing:?} not in the plan", l.key, l.text);
        n += 1;
    }
    n
}

#[test]
fn check9_pure_page_scenes_fit_and_nothing_overlaps() {
    let w = Words::active();
    let scenes = page_scenes(DEFAULT_SEED);
    let names: Vec<&str> = scenes.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "result_0_other_rows",
            "keypad_empty",
            "keypad_refused_ok",
            "keypad_8_letters_w",
            "result_with_name",
            "start_band_name_line",
            "result_1_other_row_rank_1",
            "result_3_other_rows_rank_1",
            "result_3_other_rows_rank_4"
        ]
    );
    let mut lines = 0;
    for s in &scenes {
        let (p, parts) = page_screen(&s.page, &s.look, &s.talk, art(), layout(), &w);
        assert!(outside_pictures(layout(), &p).is_empty(), "{}: {:?}", s.name, outside_pictures(layout(), &p));
        assert!(part_problems(&parts).is_empty(), "{}: {:?}", s.name, part_problems(&parts));
        assert!(!parts.is_empty(), "{}", s.name);
        lines += all_glyphs_in_plan(&p);
        let keys: Vec<&str> = labels(&p).iter().map(|l| l.key).collect();
        let has = |k: &str| keys.contains(&k);
        match s.name.as_str() {
            "result_0_other_rows" => {
                assert!(has("res_enter_name") && !has("res_again") && has("board_title"));
                assert_eq!(s.page.board().rank(DEFAULT_SEED).len(), 1);
            }
            "keypad_empty" | "keypad_refused_ok" => {
                assert!(has("name_title") && has("name_sub_run") && has("name_empty") && !has("name_next"));
                assert_eq!(s.page.keypad().unwrap().name(), "");
                assert_eq!(s.page.keypad().unwrap().refused_now(), s.name == "keypad_refused_ok");
            }
            "keypad_8_letters_w" => {
                assert_eq!(s.page.keypad().unwrap().name(), "WWWWWWWW");
                assert!(has("name_next") && !has("name_empty"));
            }
            "result_with_name" => {
                assert!(has("res_again") && !has("res_enter_name"));
                assert_eq!(s.page.mine().unwrap().name, "WWWWWWWW");
            }
            "start_band_name_line" => {
                assert!(has("name_line") && s.page.name_line_shown());
                assert_eq!(s.page.control().real().phase(), Phase::Ready);
            }
            "result_1_other_row_rank_1" | "result_3_other_rows_rank_1" | "result_3_other_rows_rank_4" => {
                let others = if s.name.contains("_1_other") { 1 } else { 3 };
                assert_eq!(s.page.board().rank(DEFAULT_SEED).len(), others + 1, "{}", s.name);
                let place = s.page.board().place(s.page.mine().unwrap()).unwrap();
                assert_eq!(place, if s.name.ends_with("rank_4") { 4 } else { 1 }, "{}", s.name);
                assert_eq!(has("board_mine"), place > 3, "{}", s.name);
            }
            other => panic!("{other}"),
        }
    }
    println!(
        "check9 (pure part, {:?}): {} page scenes; every picture inside 960 x 540, no two parts of the keypad, the name line or the BEST 3 box overlap (with the result lines and the start band words), every glyph of {lines} lines in the plan",
        w.lang,
        scenes.len()
    );
}

#[test]
fn best3_rows_and_name_line_places() {
    let w = Words::active();
    let mut store = MapStore::new();
    let mut board = frontline_swap::board::scores::Board::open(&mut store);
    let mine = Row { name: NO_NAME.to_string(), mm: 12_345, seed: DEFAULT_SEED, ms: 3 };
    board.match_end(&mut store, Row { name: "ACE".to_string(), mm: 20_000, seed: DEFAULT_SEED, ms: 1 });
    board.match_end(&mut store, mine.clone());
    let layer = best3(&board, Some(&mine), DEFAULT_SEED, 0, &w, layout());
    let ls: Vec<_> = layer.items.iter().filter_map(|i| if let Draw::Label(l) = &i.draw { Some(l) } else { None }).collect();
    let find = |key: &str, text: &str| ls.iter().find(|l| l.key == key && l.text == text).copied();
    let title = ls.iter().find(|l| l.key == "board_title").unwrap();
    assert_eq!((title.x, title.baseline, title.size), (290.0, 194.0, 22.0));
    let seed = ls.iter().find(|l| l.key == "board_seed").unwrap();
    assert_eq!((seed.x, seed.baseline, seed.size), (380.0, 194.0, 16.0));
    let ace = find("board_name", "ACE").unwrap();
    assert_eq!((ace.x, ace.baseline, ace.size), (334.0, 224.0, 26.0));
    let me = find("board_name", NO_NAME).unwrap();
    assert_eq!(me.baseline, 252.0);
    assert_eq!(me.colour, [255, 200, 60, 255], "this match's row in gold, bright at the start");
    let d = find("board_distance", "12.3 m").unwrap();
    let b = d.glyph_box(layout()).unwrap();
    assert!((b.0 + b.2 - 670.0).abs() < 3.0, "right-aligned to 670: {b:?}");
    let empty = ls.iter().filter(|l| l.key == "board_name" && l.baseline == 280.0).collect::<Vec<_>>();
    assert_eq!(empty.len(), 1);
    assert_eq!(empty[0].text, NO_NAME);
    let band = layer.items.iter().find(|i| i.what == What::WordBox("board_mine_band")).unwrap();
    assert!(matches!(band.draw, Draw::Shape(frontline_swap::board::Shape::Rect { x, y, w, h, colour }) if (x, y, w, h) == (278.0, 230.0, 404.0, 28.0) && colour[3] == 36));
    // Half a second later the row is at 45%.
    let later = best3(&board, Some(&mine), DEFAULT_SEED, 30, &w, layout());
    let dim = later.items.iter().find_map(|i| if let Draw::Label(l) = &i.draw { (l.key == "board_name" && l.baseline == 252.0).then_some(l.colour) } else { None }).unwrap();
    assert_eq!(dim[3], 115);
    // Below rank 3: `board_mine` at base line 310; the whole box inside the space y 172..314.
    for (i, name) in ["B1", "B2", "B3"].iter().enumerate() {
        board.match_end(&mut store, Row { name: name.to_string(), mm: 30_000 + i as u64, seed: DEFAULT_SEED, ms: 10 + i as u64 });
    }
    let low = best3(&board, Some(&mine), DEFAULT_SEED, 0, &w, layout());
    assert_eq!(board.place(&mine), Some(5));
    let mine_line = low.items.iter().find_map(|i| if let Draw::Label(l) = &i.draw { (l.key == "board_mine").then_some(l) } else { None }).unwrap();
    assert_eq!((mine_line.baseline, mine_line.size, mine_line.colour), (310.0, 22.0, [255, 200, 60, 255]));
    // Centred as every centred line: the pen line (the sum of the advances) has its middle at 480.
    assert!(mine_line.centred && mine_line.x == 480.0);
    assert!((mine_line.pen_x(layout()) + mine_line.width(layout()) / 2.0 - 480.0).abs() < 1e-9);
    for item in &low.items {
        if let Draw::Label(l) = &item.draw {
            let b = l.glyph_box(layout()).unwrap();
            assert!(b.1 >= 172.0 && b.1 + b.3 <= 314.0, "{} {:?} {b:?} inside y 172..314", l.key, l.text);
        }
    }
    // The name line.
    let nl = name_line("ANNA", &w, layout());
    // The box and base line of G19 2.2 (they were y 222..262 and 250), moved by G24 2.1 to
    // y 199..233, base line 224 and 28 px; the tap area is the box.
    let (bx, by, bw, bh) = NAME_LINE_BOX;
    assert!(nl.items.iter().any(|i| matches!(&i.draw, Draw::Label(l) if l.key == "name_line" && l.baseline == NAME_LINE_BASELINE && l.size == 28.0)));
    assert!(on_name_line((bx, by)) && on_name_line((bx + bw - 1.0, by + bh - 1.0)) && !on_name_line((480.0, by + bh + 1.0)) && !on_name_line((bx - 1.0, by + bh / 2.0)));
    assert!(!on_name_line((480.0, by - 1.0)), "above the box is not the name line");
    let k = keypad_layer(&ready_keypad("AB"), Some(12_345), &w, layout());
    assert!(k.items.iter().any(|i| matches!(&i.draw, Draw::Label(l) if l.key == "name_title" && l.baseline == 50.0 && l.size == 44.0)));
    assert!(k.items.iter().any(|i| matches!(&i.draw, Draw::Label(l) if l.key == "name_next" && l.baseline == 488.0 && l.size == 24.0)));
    println!("best3: title 290/194, seed 380/194, rows at 224/252/280 with names at 334 and distances right-aligned to 670, the gold band 278..682 at 14%, 45% after 0.5 s, board_mine centred at 480 on base line 310, all inside y 172..314; name line box {bx}..{} x {by}..{}, base line {NAME_LINE_BASELINE}", bx + bw, by + bh);
}

// ---- G27 (docs/spec/G27_frontline_swap_down_time_and_seed.md) check 9 ----

#[test]
fn g27_check9_the_data_behind_the_result_screen_holds_seed_2287() {
    use frontline_swap::board::screen::Talk;
    use frontline_swap::board::view::Look;
    use frontline_swap::board::words::Lang;
    use frontline_swap::board::Shape;
    // One match without a press after the start, played to its end, then the result screen.
    let mut s = Script::new(MapStore::new());
    while s.page.control().real().phase() != Phase::Over {
        let presses = if s.page.control().real().phase() == Phase::Ready { vec![Press::Pointer] } else { Vec::new() };
        s.frame(1.0 / 60.0, PageInput { presses, ..PageInput::default() });
    }
    s.idle(16);
    let c = s.page.control();
    assert_eq!(c.real().counts().swaps, 1, "only the start press");
    assert!(!c.real().falls().is_empty(), "a unit falls in that match");
    // The match and the row saved for it hold seed 2287.
    assert_eq!((c.seed(), c.real().seed()), (2287, 2287));
    let mine = s.page.mine().expect("the row saved for this match");
    assert_eq!(mine.seed, 2287);
    let stored = s.stored();
    assert_eq!(stored.len(), 1);
    assert_eq!((stored[0].seed, stored[0].mm), (2287, c.real().distance()));
    assert_eq!(s.page.board().rank(2287).len(), 1);
    // The result screen shows no seed, in either word set.
    let mut shown = 0;
    for lang in Lang::BOTH {
        let w = Words::of(lang);
        let (p, _) = page_screen(&s.page, &Look::new(), &Talk::new(), art(), layout(), &w);
        let mut texts: Vec<String> = labels(&p).iter().map(|l| l.text.clone()).collect();
        texts.extend(p.items.iter().filter_map(|i| match &i.draw {
            Draw::Shape(Shape::Text { text, .. }) => Some(text.clone()),
            _ => None,
        }));
        assert!(texts.iter().any(|t| t == &w.text("board_seed", &[])), "{lang:?}: the BEST 3 box says the same match");
        for t in &texts {
            assert!(!t.contains("2287") && !t.to_lowercase().contains("seed") && !t.contains("\u{C528}\u{C557}"), "{lang:?}: {t:?}");
        }
        shown += texts.len();
    }
    println!(
        "G27 check 9: Idle after the start press: {} mm; match seed {}, saved row seed {}, stored row {:?}; {shown} texts on the two result screens, none with the seed",
        c.real().distance(),
        c.real().seed(),
        mine.seed,
        stored[0].line()
    );
}
