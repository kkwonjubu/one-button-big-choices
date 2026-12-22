//! G29 acceptance checks 1 to 5 (docs/spec/G29_gold_keeper_late_line.md): the number of the
//! late-press line, the words of the result screen, the whole line for seed 1207, the lines
//! that keep their words, and a scripted player that watches where the hunter is drawn.

use std::path::PathBuf;

use gold_keeper::font::{fit_size, FontMetrics};
use gold_keeper::screens::{best_text, fit_values, fix_text, result_lines, RESULT_MAX_WIDTH};
use gold_keeper::sheet::{Rig, P2};
use gold_keeper::view::{view_state, Stage};
use gold_keeper::words::{fill, Value, Words, ENGLISH, KOREAN};
use gold_keeper::{
    fix_line, gold_at, play, play_with, tenths, Autoplayer, Event, FixLine, Match, Phase, Plan, RECALL_TICKS,
};

/// The words the old result lines had for the seed, the wasted presses and the sortie, in
/// Korean.
const OLD_KOREAN: [&str; 3] = ["\u{C528}\u{C557}", "\u{D5DB}\u{B204}\u{B984}", "\u{CD9C}\u{ACA9}"];

/// The keys of the result screen (G5 section 6 and the booth's name line).
const RESULT_KEYS: [&str; 15] = [
    "res_title", "fix_expired", "fix_late", "fix_never", "fix_wasted", "fix_zero", "fix_best", "best_first",
    "best_new", "best_same", "best_below", "res_counts", "res_again", "res_enter_name", "lost_wait",
];

/// The shown seconds of 2.1, worked out here in whole numbers on their own: the ticks / 60 to
/// the nearest tenth, a half going up.
fn shown(ticks: u32) -> String {
    let t = (20 * ticks + 60) / 120;
    format!("{}.{}", t / 10, t % 10)
}

/// Presses to start; in the camp of the sorties named in `late` at that many ticks before the
/// arrival; in every other camp at camp timer 180 (before every warning), or at once when that
/// recall could no longer get home before the end. So only the named sorties can be lost.
fn late_in(late: &[(u32, u32)]) -> impl FnMut(&Match) -> bool + '_ {
    move |m: &Match| match m.phase() {
        Phase::Ready => true,
        Phase::Camp => {
            let plan = m.current_plan().expect("a plan in the camp");
            let t = m.camp_timer();
            if let Some(&(_, k)) = late.iter().find(|(s, _)| *s == m.sortie()) {
                return t == plan.arrival - k;
            }
            let camp_start = m.clock() - t;
            let too_late = camp_start + 180 + 78 > 2700;
            (too_late && t == 0) || (!too_late && t == 180)
        }
        _ => false,
    }
}

fn reached(m: &Match) -> Vec<(u32, u32)> {
    m.events()
        .iter()
        .filter_map(|(_, e)| match *e {
            Event::Reached { sortie, gold } => Some((sortie, gold)),
            _ => None,
        })
        .collect()
}

#[test]
fn check1_the_number_is_the_time_left_before_the_arrival() {
    let en = Words::parse(ENGLISH).unwrap();
    let first = Plan::new(1207, 1);
    let mut shown_all = Vec::new();
    for k in 1..=31u32 {
        let m = play_with(1207, late_in(&[(1, k)]));
        let lost = reached(&m);
        if k == 31 {
            // 31 ticks left: the scout is home before the hunter; nothing is lost.
            assert_eq!(lost, vec![], "k {k}");
            assert_eq!(m.worst_loss(), None);
            assert!(m.events().iter().any(|(_, e)| *e == Event::Kept { sortie: 1, gold: gold_at(first.arrival - 31) }));
            continue;
        }
        let gold = gold_at(first.arrival - k);
        assert_eq!(lost, vec![(1, gold)], "k {k}: only sortie 1 is lost");
        let w = m.worst_loss().unwrap();
        assert_eq!((w.sortie, w.gold), (1, gold));
        assert_eq!(
            fix_line(&m),
            FixLine::ReachedAfterLateRecall {
                gold,
                ticks_after_warning: i64::from(first.arrival - k) - i64::from(first.warning),
                to_arrival: k
            }
        );
        // The game's own rounding gives the same tenths.
        assert_eq!(fill("{s}", &[("s", Value::Tenths(tenths(k.into())))]), shown(k), "k {k}");
        let (key, line) = fix_text(&m, &en);
        assert_eq!(key, "fix_late");
        let want = format!("Biggest loss: trip 1, {gold} gold. Hunter {}s away; leaving needs over 0.5s.", shown(k));
        assert_eq!(line, want, "k {k}");
        shown_all.push(format!("{k}:{}", shown(k)));
    }
    // The examples of 2.1.
    assert_eq!([shown(30), shown(24), shown(3), shown(1)], ["0.5", "0.4", "0.1", "0.0"]);
    println!("check1: seed 1207 sortie 1, 31 ticks left: kept; ticks left -> shown seconds: {}", shown_all.join(" "));
}

#[test]
fn check1_the_line_names_the_worst_of_three_late_losses() {
    // Three sorties lost after a late recall, each with another number of ticks left. The
    // first seed on which the middle one is the worst, by more gold than the other two.
    let late = [(1, 5), (2, 20), (3, 12)];
    let en = Words::parse(ENGLISH).unwrap();
    for seed in 1..=2000u64 {
        let m = play_with(seed, late_in(&late));
        let lost = reached(&m);
        if lost.len() != 3 || lost[1].1 <= lost[0].1.max(lost[2].1) {
            continue;
        }
        assert_eq!(lost.iter().map(|l| l.0).collect::<Vec<_>>(), vec![1, 2, 3]);
        let w = m.worst_loss().unwrap();
        assert_eq!((w.sortie, w.gold), lost[1]);
        let (key, line) = fix_text(&m, &en);
        assert_eq!(key, "fix_late");
        let want = format!("Biggest loss: trip 2, {} gold. Hunter {}s away; leaving needs over 0.5s.", lost[1].1, shown(20));
        assert_eq!(line, want);
        assert_eq!(shown(20), "0.3");
        println!(
            "check1: seed {seed}, sorties 1, 2, 3 lost with 5, 20 and 12 ticks left and {}, {} and {} gold; the line: {line}",
            lost[0].1, lost[1].1, lost[2].1
        );
        return;
    }
    panic!("no seed in 1..=2000 where the middle of three late losses is the worst");
}

#[test]
fn check2_the_half_second_is_the_time_of_recall() {
    let half = fill("{secs}", &[("secs", Value::Tenths(tenths(RECALL_TICKS.into())))]);
    assert_eq!(RECALL_TICKS, 30);
    assert_eq!(half, "0.5");
    for (name, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let raw = Words::parse(file).unwrap().raw("fix_late").to_string();
        assert_eq!(raw.matches(&*half).count(), 1, "{name}: {raw}");
        // The only number in the words is that one.
        let digits: String = raw.replace(&*half, "").chars().filter(|c| c.is_ascii_digit()).collect();
        assert_eq!(digits, "", "{name}");
    }
    println!("check2: fix_late in both languages has {half} once, the {RECALL_TICKS} ticks of Recall");
}

#[test]
fn check2_no_result_line_names_the_seed_wasted_presses_or_a_sortie() {
    let old_english = ["seed", "wasted", "sortie"];
    // Every result line with every placeholder filled, and the lines of real matches with
    // every fix line and every best line.
    let players = [
        Autoplayer::Never,
        Autoplayer::LateThenIdeal,
        Autoplayer::Mash,
        Autoplayer::Ideal,
        Autoplayer::Early,
        Autoplayer::React,
    ];
    let mut kinds = std::collections::BTreeSet::new();
    for (name, file, old) in [("English", ENGLISH, &old_english[..]), ("Korean", KOREAN, &OLD_KOREAN[..])] {
        let w = Words::parse(file).unwrap();
        let mut lines: Vec<String> = RESULT_KEYS.iter().map(|k| w.text(k, &fit_values())).collect();
        for p in players {
            for seed in [1, 1207, 4242] {
                let m = play(seed, p);
                for best in [None, Some(0), Some(m.score()), Some(m.score() + 50)] {
                    for l in result_lines(&m, best, &w) {
                        kinds.insert(l.0);
                        lines.push(l.1);
                    }
                }
            }
        }
        // The zero-score line: one press in each camp at once.
        let m = play_with(1207, |m: &Match| matches!(m.phase(), Phase::Ready) || (m.phase() == Phase::Camp && m.camp_timer() == 0));
        for l in result_lines(&m, None, &w) {
            kinds.insert(l.0);
            lines.push(l.1);
        }
        for l in &lines {
            let low = l.to_lowercase();
            for word in old {
                assert!(!low.contains(word), "{name}: {l:?} has an old word");
            }
        }
        println!("check2: {name}: {} result lines, none with the old words", lines.len());
    }
    for k in ["fix_expired", "fix_late", "fix_never", "fix_wasted", "fix_zero", "fix_best", "best_first", "best_new", "best_same", "best_below"] {
        assert!(kinds.contains(k), "no real match showed {k}");
    }
}

#[test]
fn check3_the_whole_line_for_seed_1207() {
    let m = play(1207, Autoplayer::LateThenIdeal);
    let en = Words::parse(ENGLISH).unwrap();
    let ko = Words::parse(KOREAN).unwrap();
    assert_eq!(
        fix_text(&m, &en),
        ("fix_late", "Biggest loss: trip 1, 63 gold. Hunter 0.4s away; leaving needs over 0.5s.".to_string())
    );
    let values = [("sortie", Value::Whole(1)), ("gold", Value::Whole(63)), ("secs", Value::Tenths(4))];
    assert_eq!(fix_text(&m, &ko), ("fix_late", ko.text("fix_late", &values)));
    for (name, w) in [("English", &en), ("Korean", &ko)] {
        println!("check3: {name}: {}", fix_text(&m, w).1);
        println!("check3: {name}: {}", best_text(m.score(), None, w).1);
        for l in result_lines(&m, None, w).iter().filter(|l| l.0 == "res_counts" || l.0 == "res_again") {
            println!("check3: {name}: {}", l.1);
        }
    }
}

#[test]
fn section2_3_widths_with_the_values_of_the_fit_check() {
    // Of the six lines of 2.2 only the English fix_never is shrunk, in either language.
    let fm = FontMetrics::built_in();
    let six = [("fix_late", 22.0), ("fix_never", 22.0), ("fix_best", 22.0), ("best_first", 22.0), ("res_counts", 18.0), ("res_again", 20.0)];
    for (name, file) in [("English", ENGLISH), ("Korean", KOREAN)] {
        let w = Words::parse(file).unwrap();
        let mut widths = Vec::new();
        for (key, size) in six {
            let text = w.text(key, &fit_values());
            let width = fm.width(&text, size);
            let shrunk = fit_size(&fm, &text, size, RESULT_MAX_WIDTH) < size;
            assert_eq!(shrunk, name == "English" && key == "fix_never", "{name} {key}: {width:.1} px");
            widths.push(format!("{key} {width:.1}"));
        }
        println!("section2.3: {name}: widths before the shrink at the sizes drawn: {}", widths.join(", "));
    }
}

#[test]
fn check4_the_other_lines_keep_their_words() {
    let en = Words::parse(ENGLISH).unwrap();
    assert_eq!(en.raw("fix_expired"), "Biggest loss: {gold} gold still held when time ran out.");
    assert_eq!(en.raw("fix_wasted"), "{count} presses outside the camp. One press banks.");
    assert_eq!(en.raw("fix_zero"), "No gold kept. Gold piles up while you stay in the camp.");
    assert_eq!(
        en.raw("fix_never").replace("trip", "sortie"),
        "Biggest loss: sortie {sortie}, {gold} gold. You never banked; the hunter came {secs}s after the warning."
    );
    assert_eq!(en.raw("fix_best").replace("trip", "sortie"), "No loss. Best sortie: {sortie}, {gold} gold kept.");
}

/// The player of 2.5. It gets the phase and the place where the hunter is drawn on this tick,
/// nothing else; it keeps the fixed place, the direction the hunter runs in and its own count.
struct Watcher {
    place: P2,
    dir: P2,
    since: Option<u32>,
}

/// Ticks before the arrival at which G4 draws the hunter at the fixed place.
const WATCH_TICKS: f64 = 72.0;
/// Ticks from reaching the place to the press.
const WATCH_DELAY: u32 = 18;

impl Watcher {
    fn new(stage: &Stage) -> Watcher {
        // Where G4 section 4 draws the hunter 72 ticks before it arrives.
        Watcher {
            place: stage.hunter_stop.sub(stage.hunter_dir.scale(stage.hunter_pace * WATCH_TICKS)),
            dir: stage.hunter_dir,
            since: None,
        }
    }

    fn press(&mut self, phase: Phase, hunter: Option<P2>) -> bool {
        match phase {
            Phase::Ready => true,
            Phase::Camp => {
                self.since = match (self.since, hunter) {
                    (Some(n), _) => Some(n + 1),
                    (None, Some(at)) if {
                        let d = at.sub(self.place);
                        d.x * self.dir.x + d.y * self.dir.y >= 0.0
                    } =>
                    {
                        Some(0)
                    }
                    (None, _) => None,
                };
                self.since == Some(WATCH_DELAY)
            }
            _ => {
                self.since = None;
                false
            }
        }
    }
}

fn stage() -> Stage {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../materials/gold-keeper/art");
    Stage::new(Rig::load(&dir).unwrap())
}

fn watch(seed: u64, stage: &Stage) -> Match {
    let mut w = Watcher::new(stage);
    play_with(seed, |m: &Match| {
        let hunter = view_state(m, stage).hunter.map(|h| h.at);
        w.press(m.phase(), hunter)
    })
}

#[test]
fn check5_the_player_that_watches_the_hunter() {
    let stage = stage();
    let w = Watcher::new(&stage);
    println!(
        "check5: the fixed place ({:.2}, {:.2}): the stop point ({:.2}, {:.2}) less 72 ticks at {:.4} px a tick along ({:.4}, {:.4})",
        w.place.x, w.place.y, stage.hunter_stop.x, stage.hunter_stop.y, stage.hunter_pace, w.dir.x, w.dir.y
    );
    // It presses 54 ticks before the arrival in every sortie it reaches the place in.
    let m = watch(1207, &stage);
    for r in m.recalls() {
        assert_eq!(r.to_arrival, 72 - WATCH_DELAY, "sortie {}", r.sortie);
    }
    let sum = |range: std::ops::RangeInclusive<u64>, f: &dyn Fn(u64) -> Match| {
        let (mut gold, mut lost, mut sorties, mut n) = (0u64, 0u64, 0u64, 0u64);
        for seed in range {
            let m = f(seed);
            gold += u64::from(m.score());
            lost += u64::from(m.counts().reached);
            sorties += u64::from(m.counts().sorties);
            n += 1;
        }
        (gold as f64 / n as f64, lost, sorties)
    };
    let watcher = |s| watch(s, &stage);
    let react = |s| play(s, Autoplayer::React);
    let (w_avg, w_lost, w_sorties) = sum(1..=200, &watcher);
    let (r_avg, r_lost, r_sorties) = sum(1..=200, &react);
    let (w_1207, r_1207) = (watch(1207, &stage).score(), play(1207, Autoplayer::React).score());
    let (w_avg2, w_lost2, w_sorties2) = sum(201..=1200, &watcher);
    let (r_avg2, r_lost2, r_sorties2) = sum(201..=1200, &react);
    println!("check5: seeds 1-200: average gold {w_avg:.2} watching the hunter, {r_avg:.2} React");
    println!("check5: seed 1207: {w_1207} gold watching the hunter, {r_1207} React");
    println!("check5: seeds 201-1200: average gold {w_avg2:.2} watching the hunter, {r_avg2:.2} React");
    println!(
        "check5: the hunter reached the watching player in {w_lost} of {w_sorties} sorties (seeds 1-200) and {w_lost2} of {w_sorties2} (201-1200); React {r_lost} of {r_sorties} (1-200) and {r_lost2} of {r_sorties2} (201-1200)"
    );
    assert!(w_avg > r_avg, "average over 1-200: {w_avg:.2} is not above React's {r_avg:.2}");
    assert!(w_1207 > r_1207, "seed 1207: {w_1207} is not above React's {r_1207}");
}
