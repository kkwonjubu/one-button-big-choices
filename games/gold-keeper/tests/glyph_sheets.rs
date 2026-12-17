//! Session 05 part 8: the glyph sheets of Gold Keeper (`glyph_sheet`), checks 1 to 5. No
//! window is needed.

use glyph_sheet::fontdue::{Font, FontSettings};
use glyph_sheet::{build, Layout, SheetError, GAP, MAX_SHEET_HEIGHT, SHEET_WIDTH};
use gold_keeper::font::{FONT_BYTES, KOREAN_STEPS, LADDER};
use gold_keeper::render::bake_plan;
use gold_keeper::words::{has_hangul, Words, ENGLISH, KOREAN};

fn font() -> Font {
    Font::from_bytes(FONT_BYTES, FontSettings::default()).expect("the font loads")
}

/// Check 1: the same layout, pixels and layout value in 50 builds in one process, with the
/// plan as it is, reversed, rotated, and with every step and character twice.
#[test]
fn check1_the_layout_is_the_same_in_50_builds() {
    let plan = bake_plan();
    let first = build(FONT_BYTES, &plan).expect("the sheets build");
    let value = first.layout.value();
    for i in 0..50 {
        let mut p = plan.clone();
        match i % 4 {
            0 => {}
            1 => p.reverse(),
            2 => {
                let n = p.len();
                p.rotate_left(i % n);
            }
            _ => {
                let twice: Vec<(u16, Vec<char>)> = p
                    .iter()
                    .map(|(s, cs)| (*s, cs.iter().rev().chain(cs.iter()).copied().collect()))
                    .collect();
                p = twice.iter().cloned().chain(twice.iter().rev().cloned()).collect();
            }
        }
        let again = build(FONT_BYTES, &p).expect("the sheets build");
        assert_eq!(again.layout, first.layout, "build {i}: another layout");
        assert_eq!(again.layout.value(), value, "build {i}: another layout value");
        assert!(again.pixels == first.pixels, "build {i}: other pixels");
    }
    println!(
        "check 1: 50 builds (plan as it is, reversed, rotated, every entry twice): one layout; layout value {value:016x}"
    );
}

/// The rectangles (sheet, x, y, w, h) of all glyphs with pixels.
fn rects(layout: &Layout) -> Vec<(u32, u32, u32, u32, u32)> {
    layout
        .glyphs()
        .iter()
        .filter_map(|g| g.place.map(|p| (p.sheet, p.x, p.y, g.width, g.height)))
        .collect()
}

/// Check 2: with the plan of Gold Keeper every glyph is there once, every place lies inside
/// its sheet with the gap to every edge, no two places are closer than the gap, and every
/// sheet is 2048 wide and at most 2048 high.
#[test]
fn check2_every_glyph_once_inside_its_sheet_and_apart() {
    let plan = bake_plan();
    let sheets = build(FONT_BYTES, &plan).expect("the sheets build");
    let layout = &sheets.layout;
    let mut pairs: Vec<(u16, char)> = plan.iter().flat_map(|(s, cs)| cs.iter().map(move |&c| (*s, c))).collect();
    pairs.sort_unstable();
    pairs.dedup();
    assert_eq!(layout.glyphs().len(), pairs.len(), "one glyph per pair of the plan");
    for &(s, c) in &pairs {
        let n = layout.glyphs().iter().filter(|g| g.step == s && g.ch == c).count();
        assert_eq!(n, 1, "{c:?} at {s}: {n} times");
    }
    for (i, &(w, h)) in layout.sheets().iter().enumerate() {
        assert_eq!(w, SHEET_WIDTH, "sheet {i} width");
        assert!(h <= MAX_SHEET_HEIGHT && h.is_power_of_two(), "sheet {i} height {h}");
    }
    let r = rects(layout);
    for &(s, x, y, w, h) in &r {
        let (sw, sh) = layout.sheets()[s as usize];
        assert!(x >= GAP && y >= GAP && x + w + GAP <= sw && y + h + GAP <= sh, "place {x},{y} {w}x{h} in sheet {s}");
    }
    let mut closest = u32::MAX;
    for (i, a) in r.iter().enumerate() {
        for b in &r[i + 1..] {
            if a.0 != b.0 {
                continue;
            }
            // The empty px between the two boxes along x and along y (0 when they overlap).
            let dx = if a.1 + a.3 <= b.1 { b.1 - (a.1 + a.3) } else if b.1 + b.3 <= a.1 { a.1 - (b.1 + b.3) } else { 0 };
            let dy = if a.2 + a.4 <= b.2 { b.2 - (a.2 + a.4) } else if b.2 + b.4 <= a.2 { a.2 - (b.2 + b.4) } else { 0 };
            let apart = dx.max(dy);
            closest = closest.min(apart);
            assert!(apart >= GAP, "places {a:?} and {b:?} are {apart} px apart");
        }
    }
    let sizes: Vec<String> = layout.sheets().iter().map(|(w, h)| format!("{w} x {h}")).collect();
    println!(
        "check 2: {} sheets ({}), {} glyphs ({} with pixels), {} steps; closest two places {closest} px apart",
        layout.sheets().len(),
        sizes.join(", "),
        layout.glyphs().len(),
        r.len(),
        plan.len()
    );
}

/// Check 3: the pixels of every place are the coverage that fontdue gives, as (255, 255, 255,
/// coverage); everything outside the places is (0, 0, 0, 0).
#[test]
fn check3_the_pixels_are_the_coverage_of_fontdue() {
    let sheets = build(FONT_BYTES, &bake_plan()).expect("the sheets build");
    let font = font();
    let mut inside: Vec<Vec<bool>> = sheets
        .layout
        .sheets()
        .iter()
        .map(|&(w, h)| vec![false; (w * h) as usize])
        .collect();
    let mut checked = 0usize;
    for g in sheets.layout.glyphs() {
        let (m, coverage) = font.rasterize(g.ch, f32::from(g.step));
        assert_eq!((m.width as u32, m.height as u32), (g.width, g.height), "{:?} at {}", g.ch, g.step);
        assert_eq!((m.xmin, m.ymin, m.advance_width), (g.xmin, g.ymin, g.advance), "{:?} at {}", g.ch, g.step);
        let Some(p) = g.place else {
            assert!(m.width == 0 || m.height == 0, "{:?} at {} has pixels but no place", g.ch, g.step);
            continue;
        };
        let sw = sheets.layout.sheets()[p.sheet as usize].0;
        let bytes = &sheets.pixels[p.sheet as usize];
        for row in 0..g.height {
            for col in 0..g.width {
                let at = ((p.y + row) * sw + p.x + col) as usize;
                inside[p.sheet as usize][at] = true;
                let want = [255, 255, 255, coverage[(row * g.width + col) as usize]];
                assert_eq!(bytes[at * 4..at * 4 + 4], want, "{:?} at {}, pixel {col},{row}", g.ch, g.step);
                checked += 1;
            }
        }
    }
    let mut empty = 0usize;
    for (s, bytes) in sheets.pixels.iter().enumerate() {
        for (i, px) in bytes.chunks_exact(4).enumerate() {
            if !inside[s][i] {
                assert_eq!(px, [0, 0, 0, 0], "sheet {s}, pixel {i} outside the places");
                empty += 1;
            }
        }
    }
    println!("check 3: {checked} pixels inside the places equal the coverage of fontdue; {empty} pixels outside are (0, 0, 0, 0)");
}

/// Check 4: a step so large that one glyph cannot fit gives the error value with the
/// character and the step; a character that is not in the plan is counted and takes no width.
#[test]
fn check4_errors_and_missing_characters() {
    let mut plan = bake_plan();
    plan.push((3000, vec!['W']));
    match build(FONT_BYTES, &plan) {
        Err(SheetError::TooLarge { ch, step, width, height }) => {
            assert_eq!((ch, step), ('W', 3000));
            println!("check 4: step 3000, 'W': error value TooLarge, {width} x {height} px");
        }
        other => panic!("not the error value: {:?}", other.map(|s| s.layout.sheets().to_vec())),
    }
    assert!(matches!(
        build(b"not a font", &bake_plan()),
        Err(SheetError::Font(_))
    ));
    let sheets = build(FONT_BYTES, &bake_plan()).expect("the sheets build");
    let missing_char = '\u{20AC}';
    assert!(sheets.layout.glyph(48, missing_char).is_none(), "the euro sign is not in the plan");
    let (with, missing) = sheets.layout.quads(48, "A\u{20AC}B", 100.0, 200.0, 1.25);
    let (without, none) = sheets.layout.quads(48, "AB", 100.0, 200.0, 1.25);
    assert_eq!(missing, vec![missing_char]);
    assert!(none.is_empty());
    assert_eq!(with, without, "the missing character takes no width and is not drawn");
    println!("check 4: 'A\u{20AC}B' at 48: 1 character counted, the quads equal those of 'AB'");
}

/// Check 5: for every word of both word files, at every step it can be drawn from and at three
/// scales, each glyph lies where today's rule puts it: the sum of the advances before it plus
/// its left offset, its bottom its bottom offset above the baseline, all times the scale;
/// worked out here from fontdue alone, within 0.01 px.
#[test]
fn check5_every_word_is_drawn_at_the_places_of_today() {
    let sheets = build(FONT_BYTES, &bake_plan()).expect("the sheets build");
    let font = font();
    let (x0, base) = (37.5f64, 411.25f64);
    let mut glyphs = 0usize;
    let mut worst = 0f64;
    let mut words = 0usize;
    for file in [ENGLISH, KOREAN] {
        for text in Words::parse(file).expect("word file parses").visible_with_digits() {
            words += 1;
            let steps: &[u16] = if has_hangul(&text) { &KOREAN_STEPS } else { &LADDER };
            for &step in steps {
                for scale in [1.0f64, 0.8125, 1.3] {
                    let (quads, missing) = sheets.layout.quads(step, &text, x0 as f32, base as f32, scale as f32);
                    assert!(missing.is_empty(), "{text:?} at {step}: missing {missing:?}");
                    let mut pen = 0.0f64;
                    let mut expected = Vec::new();
                    for ch in text.chars() {
                        let m = font.metrics(ch, f32::from(step));
                        if m.width > 0 && m.height > 0 {
                            let h = m.height as f64 * scale;
                            expected.push((
                                ch,
                                x0 + pen + f64::from(m.xmin) * scale,
                                base - f64::from(m.ymin) * scale - h,
                                m.width as f64 * scale,
                                h,
                            ));
                        }
                        pen += f64::from(m.advance_width) * scale;
                    }
                    assert_eq!(quads.len(), expected.len(), "{text:?} at {step}");
                    for (q, e) in quads.iter().zip(&expected) {
                        assert_eq!(q.ch, e.0);
                        let d = [
                            (f64::from(q.dest.0) - e.1).abs(),
                            (f64::from(q.dest.1) - e.2).abs(),
                            (f64::from(q.dest.2) - e.3).abs(),
                            (f64::from(q.dest.3) - e.4).abs(),
                        ];
                        let d = d.into_iter().fold(0.0, f64::max);
                        worst = worst.max(d);
                        assert!(d <= 0.01, "{text:?} at {step} x{scale}: {:?} is {d} px from {e:?}", q.dest);
                        glyphs += 1;
                    }
                }
            }
        }
    }
    println!("check 5: {words} words, {glyphs} glyphs drawn at the places of today; largest difference {worst:.5} px");
}
