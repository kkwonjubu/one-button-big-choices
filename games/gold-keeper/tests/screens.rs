//! G5 acceptance checks 5 and 6a (docs/spec/G5_gold_keeper_words_screens.md): the preview
//! start screen, the start box after one match, the result screen, and the pop-up words.

use std::path::PathBuf;

use gold_keeper::font::FontMetrics;
use gold_keeper::screens::{
    find_preview_seed, frame, picture_scenes, Game, Preview, PREVIEW_PAUSE, PREVIEW_SEED,
    RESULT_PRESS_DELAY,
};
use gold_keeper::sheet::Rig;
use gold_keeper::view::{Stage, SCREEN_H, SCREEN_W};
use gold_keeper::words::{Words, ENGLISH, KOREAN};
use gold_keeper::{Autoplayer, Event, Match, Phase, Plan, DEFAULT_SEED};

fn stage() -> Stage {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../materials/gold-keeper/art");
    Stage::new(Rig::load(&dir).unwrap())
}

fn inside(b: (f64, f64, f64, f64)) -> bool {
    b.0 >= 0.0 && b.1 >= 0.0 && b.0 + b.2 <= SCREEN_W && b.1 + b.3 <= SCREEN_H
}

#[test]
fn check5_preview_seed_rule() {
    let found = find_preview_seed().expect("a seed in 1..=1000 has approach 122..=140");
    assert_eq!(found, PREVIEW_SEED, "the preview seed is fixed in the source");
    let a = Plan::new(PREVIEW_SEED, 1).approach;
    assert!((122..=140).contains(&a));
    for s in 1..PREVIEW_SEED {
        assert!(!(122..=140).contains(&Plan::new(s, 1).approach));
    }
    println!("check5: preview seed {PREVIEW_SEED}, first sortie approach {a} ticks");
}

#[test]
fn check5_preview_loops_keep_gold_and_leave_the_real_match() {
    let st = stage();
    let mut g = Game::new(DEFAULT_SEED);
    let real_before = format!("{:?}", g.real());
    let mut ticks = 0u32;
    let mut loop_ticks = Vec::new();
    let mut last_start = 0u32;
    let mut kept_per_loop = vec![0u32];
    let mut sounds = 0;
    let mut pause_clock_checked = 0;
    while g.preview().unwrap().loops() < 5 {
        let p = g.preview().unwrap().clone();
        let kept_before = p.rules().events().len();
        sounds += g.tick(false, &st).len();
        ticks += 1;
        let q = g.preview().unwrap();
        if p.paused() {
            assert_eq!(q.clock(), p.clock(), "the preview rules clock does not move in the pause");
            assert_eq!(q.rules().clock(), p.rules().clock());
            pause_clock_checked += 1;
        }
        if q.loops() > p.loops() {
            loop_ticks.push(ticks - last_start);
            last_start = ticks;
            kept_per_loop.push(0);
        } else {
            for (_, e) in &q.rules().events()[kept_before..] {
                assert!(!matches!(e, Event::Reached { .. }), "the preview never loses gold");
                if let Event::Kept { gold, .. } = e {
                    *kept_per_loop.last_mut().unwrap() += gold;
                }
            }
        }
        assert!(ticks < 10_000, "the preview loops");
    }
    kept_per_loop.pop();
    assert_eq!(kept_per_loop.len(), 5);
    assert!(kept_per_loop.iter().all(|&k| k > 0), "gold kept every loop: {kept_per_loop:?}");
    assert!(loop_ticks.windows(2).all(|w| w[0] == w[1]), "every loop as long: {loop_ticks:?}");
    assert_eq!(pause_clock_checked, 5 * PREVIEW_PAUSE as usize);
    assert_eq!(format!("{:?}", g.real()), real_before, "the real match is unchanged");
    assert_eq!(g.real().phase(), Phase::Ready);
    assert_eq!(sounds, 0, "the preview makes no sound");
    println!(
        "check5: 5 loops of {} ticks = {:.2} s each, gold kept per loop {kept_per_loop:?}, press at preview clock {}, real match unchanged",
        loop_ticks[0],
        f64::from(loop_ticks[0]) / 60.0,
        Preview::press_at()
    );
}

#[test]
fn check5_after_one_match_the_start_box_shows_and_no_preview_runs() {
    let st = stage();
    let words = Words::parse(ENGLISH).unwrap();
    let fm = FontMetrics::built_in();
    let mut g = Game::new(DEFAULT_SEED);
    assert!(g.preview().is_some());
    let f = frame(&g, &st, &words, &fm);
    assert!(f.texts.iter().any(|t| t.key == "tag_preview") && !f.show_time);
    g.tick(true, &st);
    assert!(g.preview().is_none(), "the start press ends the preview");
    assert_ne!(g.real().phase(), Phase::Ready);
    while !g.real().is_over() {
        let p = Autoplayer::Ideal.presses(g.real());
        g.tick(p, &st);
    }
    // A press before 1.0 s does nothing.
    for _ in 0..RESULT_PRESS_DELAY - 1 {
        g.tick(true, &st);
        assert!(g.real().is_over());
    }
    g.tick(true, &st);
    assert_eq!(g.real().phase(), Phase::Ready, "a press from 1.0 s on goes to the start screen");
    assert_eq!(g.real().seed(), DEFAULT_SEED);
    assert!(g.preview().is_none(), "no preview after the first match");
    for _ in 0..600 {
        g.tick(false, &st);
    }
    assert!(g.preview().is_none());
    assert_eq!(g.real().phase(), Phase::Ready);
    let f = frame(&g, &st, &words, &fm);
    let keys: Vec<&str> = f.texts.iter().map(|t| t.key).collect();
    assert_eq!(keys, ["start_1", "start_2", "start_line"]);
    println!("check5: after one match the start screen is the start box; no preview ran in 600 ticks");
}

#[test]
fn result_screen_best_line_uses_the_best_before_this_match() {
    let st = stage();
    let mut g = Game::new(DEFAULT_SEED);
    let mut scores = Vec::new();
    let mut befores = Vec::new();
    for player in [Autoplayer::Ideal, Autoplayer::Never, Autoplayer::Ideal] {
        while g.real().phase() == Phase::Ready {
            g.tick(true, &st);
        }
        while !g.real().is_over() {
            let p = player.presses(g.real());
            g.tick(p, &st);
        }
        scores.push(g.real().score());
        befores.push(g.best_before());
        for _ in 0..RESULT_PRESS_DELAY {
            g.tick(false, &st);
        }
        g.tick(true, &st);
    }
    assert_eq!(befores[0], None);
    assert_eq!(befores[1], Some(scores[0]));
    assert_eq!(befores[2], Some(scores[0].max(scores[1])));
    println!("result: scores {scores:?}, best before each {befores:?}");
}

#[test]
fn check6a_mash_never_shows_more_than_four_pop_ups_and_all_stay_inside() {
    let st = stage();
    let fm = FontMetrics::built_in();
    for (name, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let words = Words::parse(file).unwrap();
        let mut g = Game::new(DEFAULT_SEED);
        let mut most = 0;
        let mut seen = 0;
        while !g.real().is_over() {
            let p = Autoplayer::Mash.presses(g.real());
            g.tick(p, &st);
            assert!(g.pops().len() <= 4);
            most = most.max(g.pops().len());
            let f = frame(&g, &st, &words, &fm);
            for t in f.texts.iter().filter(|t| t.key.starts_with("pop_")) {
                seen += 1;
                assert!(inside(t.bounds(&fm)), "{name}: {} at {:?}", t.key, t.bounds(&fm));
            }
        }
        assert_eq!(most, 4, "{name}: Mash reaches the limit");
        assert!(g.pops().is_empty(), "pop-ups are cleared when the match is over");
        println!("check6a: {name}: Mash match, at most {most} pop-up words at once, {seen} drawn words all inside 1280x720");
    }
}

#[test]
fn expired_end_makes_no_pop_up() {
    let st = stage();
    let mut g = Game::new(DEFAULT_SEED);
    while !g.real().is_over() {
        let before = g.real().events().len();
        let p = Autoplayer::Never.presses(g.real());
        g.tick(p, &st);
        let expired = g.real().events()[before..]
            .iter()
            .any(|(_, e)| matches!(e, Event::Expired { .. }));
        if expired {
            assert!(g.pops().is_empty());
        }
    }
}

#[test]
fn check3_every_drawn_glyph_is_baked() {
    let st = stage();
    let fm = FontMetrics::built_in();
    let plan = gold_keeper::render::bake_plan();
    let scenes = picture_scenes(&st);
    let mut texts = 0;
    let mut missing = std::collections::BTreeSet::new();
    for file in [ENGLISH, KOREAN] {
        let words = Words::parse(file).unwrap();
        for (name, g) in &scenes {
            for t in frame(g, &st, &words, &fm).all_texts() {
                texts += 1;
                for m in gold_keeper::render::missing_glyphs(&plan, t) {
                    missing.insert((name.clone(), t.key, m));
                }
            }
        }
        // A whole Mash match and a whole Never match, every frame.
        for player in [Autoplayer::Mash, Autoplayer::Never] {
            let mut g = Game::new(DEFAULT_SEED);
            while !g.real().is_over() {
                let p = g.real().phase() == Phase::Ready || player.presses(g.real());
                g.tick(p, &st);
                for t in frame(&g, &st, &words, &fm).all_texts() {
                    texts += 1;
                    for m in gold_keeper::render::missing_glyphs(&plan, t) {
                        missing.insert((format!("{player:?}"), t.key, m));
                    }
                }
            }
        }
    }
    assert!(missing.is_empty(), "glyphs drawn but not baked: {missing:?}");
    println!("check3: {texts} drawn texts of the scenes and of whole Mash and Never matches, both languages: every glyph baked");
}

#[test]
fn check7_scene_texts_stay_inside_in_both_languages() {
    let st = stage();
    let fm = FontMetrics::built_in();
    let scenes = picture_scenes(&st);
    let names: Vec<&str> = scenes.iter().map(|(n, _)| n.as_str()).collect();
    for want in [
        "preview_loop_start", "preview_press_dot", "preview_pause", "start_box", "pop_kept",
        "pop_lost", "pop_wasted", "recall_one_third", "recall_two_thirds", "homeward_tick_12",
        "lost_first_tick", "never_most_carried", "result_expired", "result_late",
        "result_norecall", "result_wasted", "result_empty", "result_best",
    ] {
        assert!(names.contains(&want), "scene {want} is made; scenes: {names:?}");
    }
    for (lang, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let words = Words::parse(file).unwrap();
        let mut count = 0;
        for (name, g) in &scenes {
            let f = frame(g, &st, &words, &fm);
            if let Some(key) = name.strip_prefix("pop_").map(|k| format!("pop_{k}")) {
                assert!(f.texts.iter().any(|t| t.key == key), "{name}: shows {key}");
            }
            if let Some(kind) = name.strip_prefix("result_") {
                let fix = f.texts.iter().find(|t| t.key.starts_with("fix_")).unwrap();
                let want = match kind {
                    "norecall" => "fix_never",
                    "empty" => "fix_zero",
                    k => &format!("fix_{k}"),
                };
                assert_eq!(fix.key, want, "{name}");
            }
            for t in f.all_texts() {
                count += 1;
                assert!(inside(t.bounds(&fm)), "{lang} {name} {}: {:?}", t.key, t.bounds(&fm));
                assert!(!t.text.contains('{'), "{lang} {name} {}: {}", t.key, t.text);
            }
        }
        println!("check7: {lang}: {} scenes, {count} text boxes, all inside 1280x720", scenes.len());
    }
    let m: &Match = scenes[0].1.real();
    assert_eq!(m.phase(), Phase::Ready);
    for (name, g) in &scenes {
        println!("scene {name}: phase {:?} clock {} seed {}", g.real().phase(), g.real().clock(), g.real().seed());
    }
}
