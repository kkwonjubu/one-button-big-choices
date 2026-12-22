//! The acceptance checks 1 to 11 of the G7 spec (docs/spec/G7_frontline_swap_rules.md,
//! section 9), and the reports of sections 7 and 8.

use frontline_swap::autoplay::{Autoplayer, ALL};
use frontline_swap::{
    best_line, fix_line, hits_for_seed, play, BestLine, Event, Fall, FixLine, Hit, HitSize, Match, Phase, Unit,
    DEFAULT_SEED, DOWN_STEPS, MATCH_STEPS,
};

fn hit(clock: u32, size: HitSize) -> Hit {
    Hit { clock, size }
}

/// Step until the clock is `clock`.
fn run_to(m: &mut Match, clock: u32) {
    while m.clock() < clock {
        m.step();
    }
}

/// The events of the log that came at `clock`.
fn at(m: &Match, clock: u32) -> Vec<Event> {
    m.log().iter().filter(|(c, _)| *c == clock).map(|(_, e)| *e).collect()
}

fn landed_at(m: &Match, clock: u32) -> Vec<(Unit, bool)> {
    at(m, clock)
        .into_iter()
        .filter_map(|e| match e {
            Event::Landed { unit, crossing, .. } => Some((unit, crossing)),
            _ => None,
        })
        .collect()
}

/// The result that check 1 compares.
fn result(m: &Match) -> (u64, Vec<Fall>, frontline_swap::Counts, Vec<Hit>) {
    (m.distance(), m.falls().to_vec(), m.counts(), m.hits().to_vec())
}

#[test]
fn check1_same_seed_same_hits_and_result() {
    // G27 2.2: the new default seed too, beside the four seeds of G7.
    for seed in [2026, 1, 42, 99999, DEFAULT_SEED] {
        assert_eq!(hits_for_seed(seed), hits_for_seed(seed), "seed {seed}");
        for p in ALL {
            let (a, b) = (play(seed, p), play(seed, p));
            assert_eq!(result(&a), result(&b), "seed {seed} {}", p.name());
            assert_eq!(a.hits(), hits_for_seed(seed).as_slice(), "the hits do not depend on the player");
        }
    }
    assert_ne!(hits_for_seed(1), hits_for_seed(2));
}

#[test]
fn check2_hit_list_rules_for_seeds_0_to_2000() {
    let mut extra = 0;
    let mut hits_total = 0;
    for seed in 0..=2000u64 {
        let h = hits_for_seed(seed);
        assert_eq!(h[0], hit(90, HitSize::Medium), "seed {seed}");
        assert!(h.windows(2).all(|w| w[0].clock < w[1].clock), "seed {seed}: rising");
        assert!(h.iter().all(|x| x.clock < MATCH_STEPS), "seed {seed}: inside the match");
        assert!(
            h.iter().any(|x| x.size == HitSize::Big && (480..=600).contains(&x.clock)),
            "seed {seed}: a big hit in 480..=600"
        );
        if h.iter().any(|x| x.clock == 540 && x.size == HitSize::Big) {
            extra += 1;
        }
        hits_total += h.len();
    }
    println!("check 2: seeds 0..=2000: {hits_total} hits; seeds with a big hit at 540: {extra}");
}

#[test]
fn check3_every_match_ends_over_at_2700_and_a_hit_at_2699_counts() {
    for seed in 1..=500u64 {
        for p in ALL {
            let m = play(seed, p);
            assert_eq!((m.phase(), m.clock(), m.steps_left()), (Phase::Over, 2700, 0), "seed {seed} {}", p.name());
            assert_eq!(m.log().last().map(|(_, e)| *e), Some(Event::MatchOver));
        }
    }
    let m = frontline_swap::play_with(Match::with_hits(0, vec![hit(2699, HitSize::Big)]), Autoplayer::Idle);
    assert_eq!(landed_at(&m, 2699), vec![(Unit::Big, false)]);
    assert_eq!(m.hp(Unit::Big), 1200 - 380);
    assert_eq!(m.counts().blocked, 1);
}

#[test]
fn check4_the_start_press() {
    let mut m = Match::new(DEFAULT_SEED);
    assert_eq!((m.phase(), m.front(), m.clock()), (Phase::Ready, Unit::Small, 0));
    assert_eq!((m.hp(Unit::Big), m.hp(Unit::Small)), (1200, 800));
    assert_eq!(m.hits_in_view(), &[hit(90, HitSize::Medium)], "the first hit is in view in Ready");
    m.step();
    assert_eq!((m.phase(), m.clock()), (Phase::Ready, 0), "nothing moves in Ready");
    m.press();
    assert_eq!(m.phase(), Phase::Walking);
    assert_eq!(m.front(), Unit::Big);
    assert_eq!(m.counts().swaps, 1);
    assert_eq!(m.counts().wasted, 0);
    assert_eq!(m.clock(), 0);
    assert_eq!(m.crossing(), 18);
    assert_eq!(m.events(), &[Event::Swapped]);
}

/// A match with one medium hit at `l`, started, with a swap before the step at `press_at`.
fn crossing_case(l: u32, press_at: u32) -> Match {
    let mut m = Match::with_hits(0, vec![hit(l, HitSize::Medium)]);
    m.press();
    run_to(&mut m, press_at);
    assert!(m.both_stand() && m.crossing() == 0);
    m.press();
    run_to(&mut m, l + 1);
    m
}

#[test]
fn check5_swap_before_the_step_at_l_minus_18_strikes_only_the_front() {
    let m = crossing_case(100, 82);
    assert_eq!(landed_at(&m, 100), vec![(Unit::Small, false)]);
    assert_eq!((m.hp(Unit::Small), m.hp(Unit::Big)), (640, 1200));
}

#[test]
fn check5_swap_before_the_step_at_l_minus_17_strikes_both() {
    let m = crossing_case(100, 83);
    assert_eq!(landed_at(&m, 100), vec![(Unit::Big, true), (Unit::Small, true)]);
}

#[test]
fn check5_swap_before_the_step_at_l_strikes_both() {
    let m = crossing_case(100, 100);
    assert_eq!(landed_at(&m, 100), vec![(Unit::Big, true), (Unit::Small, true)]);
}

#[test]
fn check5_two_presses_before_one_step() {
    let mut m = Match::new(DEFAULT_SEED);
    m.press();
    run_to(&mut m, 30);
    let (front, swaps) = (m.front(), m.counts().swaps);
    m.press();
    m.press();
    assert_eq!(m.front(), front);
    assert_eq!(m.counts().swaps, swaps + 2);
    assert_eq!(m.crossing(), 18);
}

#[test]
fn check5_a_press_during_a_crossing_swaps_back_and_starts_18_again() {
    let mut m = Match::new(DEFAULT_SEED);
    m.press();
    run_to(&mut m, 5);
    assert_eq!((m.front(), m.crossing()), (Unit::Big, 13));
    m.press();
    assert_eq!((m.front(), m.crossing(), m.counts().swaps), (Unit::Small, 18, 2));
}

#[test]
fn check6_no_distance_while_a_unit_is_down() {
    let mut falls_seen = 0;
    for seed in [DEFAULT_SEED, 1, 42, 4242] {
        for p in ALL {
            // Play by hand to see the distance of every step.
            let mut m = Match::new(seed);
            m.press();
            let mut gained = Vec::new();
            while m.phase() != Phase::Over {
                if p.presses(&m) {
                    m.press();
                }
                let d = m.distance();
                m.step();
                gained.push(m.distance() - d);
            }
            for f in m.falls() {
                // G27 2.1: the steps f to f + 239.
                for c in f.clock..(f.clock + 240).min(MATCH_STEPS) {
                    assert_eq!(gained[c as usize], 0, "seed {seed} {} fall at {} clock {c}", p.name(), f.clock);
                }
                falls_seen += 1;
            }
        }
    }
    assert!(falls_seen > 0);
    assert_eq!(DOWN_STEPS, 240);
    println!("check 6: {falls_seen} falls, no distance in the 240 steps of each");
}

#[test]
fn check6_front_falls_outside_a_crossing_and_the_one_behind_takes_the_front() {
    let hits = vec![
        hit(40, HitSize::Big),
        hit(41, HitSize::Big),
        hit(50, HitSize::Small),
        hit(51, HitSize::Small),
    ];
    let mut m = Match::with_hits(0, hits);
    m.press();
    run_to(&mut m, 18);
    m.press(); // SMALL in front, crossing 18..35
    run_to(&mut m, 51);
    let f = m.falls()[0];
    assert_eq!((f.clock, f.unit, f.crossing), (50, Unit::Small, false));
    assert_eq!(m.front(), Unit::Small, "at f the fallen unit is still the front unit");
    m.step();
    assert_eq!(m.front(), Unit::Big);
    assert_eq!(landed_at(&m, 51), vec![(Unit::Big, false)]);
    assert_eq!(m.counts().swaps, 2, "no swap counted");
    assert_eq!(m.crossing(), 0, "no crossing started");
    assert!(!at(&m, 51).contains(&Event::Swapped));
    // A press while one is down is wasted.
    m.press();
    assert_eq!((m.front(), m.counts().swaps, m.counts().wasted), (Unit::Big, 2, 1));
}

#[test]
fn check6_front_falls_in_a_crossing_and_the_crossing_goes_on() {
    let hits = vec![
        hit(40, HitSize::Big),
        hit(41, HitSize::Big),
        hit(44, HitSize::Small),
        hit(45, HitSize::Small),
    ];
    let mut m = Match::with_hits(0, hits);
    m.press();
    run_to(&mut m, 18);
    m.press(); // SMALL in front
    run_to(&mut m, 42);
    assert_eq!(m.hp(Unit::Small), 40);
    m.press(); // BIG in front
    m.step();
    m.press(); // SMALL in front again, crossing 18 before the step at 43
    run_to(&mut m, 45);
    let f = m.falls()[0];
    assert_eq!((f.clock, f.unit, f.crossing, f.other_hp), (44, Unit::Small, true, Some(1140)));
    assert_eq!(m.crossing(), 16);
    m.step();
    assert_eq!(m.front(), Unit::Big, "the one behind takes the front at f + 1");
    assert_eq!(landed_at(&m, 45), vec![(Unit::Big, true)]);
    assert_eq!(m.crossing(), 15, "the crossing keeps its remaining steps");
    m.step();
    assert_eq!(m.crossing(), 14, "and goes on counting down by 1 a step");
    assert_eq!(m.counts().swaps, 4, "no swap counted");
}

#[test]
fn check6_only_the_unit_behind_falls_in_a_crossing() {
    let hits = vec![
        hit(20, HitSize::Big),
        hit(21, HitSize::Big),
        hit(22, HitSize::Big),
        hit(24, HitSize::Medium),
    ];
    let mut m = Match::with_hits(0, hits);
    m.press();
    run_to(&mut m, 23);
    assert_eq!((m.front(), m.hp(Unit::Big)), (Unit::Big, 60));
    m.press(); // SMALL in front, BIG behind, crossing 23..40
    run_to(&mut m, 26);
    let f = m.falls()[0];
    assert_eq!((f.clock, f.unit, f.crossing), (24, Unit::Big, true));
    assert_eq!(m.falls().len(), 1);
    assert_eq!(m.front(), Unit::Small, "the front unit stays in front");
    assert_eq!(m.hp(Unit::Small), 640);
}

#[test]
fn check6_both_fall_to_one_hit_in_a_crossing() {
    let hits = vec![
        hit(20, HitSize::Big),
        hit(21, HitSize::Big),
        hit(22, HitSize::Big),
        hit(45, HitSize::Big),
        hit(46, HitSize::Big),
        hit(48, HitSize::Medium),
        hit(48 + 239, HitSize::Small),
        hit(48 + 240, HitSize::Small),
    ];
    let mut m = Match::with_hits(0, hits);
    m.press();
    run_to(&mut m, 23);
    m.press(); // SMALL in front, crossing 23..40; BIG heals from 41 on
    run_to(&mut m, 47);
    assert_eq!((m.hp(Unit::Small), m.hp(Unit::Big)), (40, 72));
    m.press(); // BIG in front, crossing 47..64
    run_to(&mut m, 49);
    let falls = m.falls();
    assert_eq!(falls.len(), 2);
    assert_eq!((falls[0].clock, falls[0].unit, falls[0].other_hp), (48, Unit::Big, Some(40)));
    assert_eq!((falls[1].clock, falls[1].unit, falls[1].other_hp), (48, Unit::Small, None));
    assert_eq!(m.front(), Unit::Big);
    m.step();
    assert_eq!(m.front(), Unit::Big, "nobody takes the front at f + 1");
    // Presses while both are down are wasted.
    m.press();
    assert_eq!((m.front(), m.counts().wasted, m.counts().swaps), (Unit::Big, 1, 3));
    run_to(&mut m, 48 + 241);
    assert!(landed_at(&m, 48 + 239).is_empty(), "a hit at f + 239 lands on nobody");
    assert_eq!(landed_at(&m, 48 + 240), vec![(Unit::Big, false)], "at f + 240 it strikes the front unit");
    assert_eq!(at(&m, 48 + 240)[..2], [Event::StoodUp { unit: Unit::Big }, Event::StoodUp { unit: Unit::Small }]);
    assert_eq!(m.hp(Unit::Big), 480 - 60);
}

/// Checks 7 to 10 need every autoplayer match of seeds 1..=500.
struct Totals {
    mm: [u64; 5],
    falls: [u64; 5],
    planner_big: [u64; 2],
}

fn index(p: Autoplayer) -> usize {
    ALL.iter().position(|x| *x == p).unwrap()
}

#[test]
fn check7_distance_is_60_per_step_with_both_standing_and_no_crossing() {
    let mut largest = 0;
    for seed in 1..=500u64 {
        for p in ALL {
            let mut m = Match::new(seed);
            m.press();
            let mut walking = 0u64;
            while m.phase() != Phase::Over {
                if p.presses(&m) {
                    m.press();
                }
                let no_crossing = m.crossing() == 0;
                m.step();
                if no_crossing && m.both_stand() {
                    walking += 1;
                }
            }
            assert_eq!(m.distance(), 60 * walking, "seed {seed} {}", p.name());
            assert!(m.distance() <= 160_920, "seed {seed} {}", p.name());
            largest = largest.max(m.distance());
        }
    }
    println!("check 7: 2500 matches; the largest distance {largest} mm (at most 160920)");
}

fn totals() -> Totals {
    let mut t = Totals {
        mm: [0; 5],
        falls: [0; 5],
        planner_big: [0; 2],
    };
    for seed in 1..=500u64 {
        for p in ALL {
            let m = play(seed, p);
            t.mm[index(p)] += m.distance();
            t.falls[index(p)] += m.falls().len() as u64;
            if p == Autoplayer::Planner {
                t.planner_big[0] += u64::from(m.counts().big_taken[0]);
                t.planner_big[1] += u64::from(m.counts().big_taken[1]);
            }
        }
    }
    t
}

#[test]
fn check8_mashing_loses_and_planning_wins() {
    let t = totals();
    let (idle, mash, slow, planner) = (t.mm[0], t.mm[1], t.mm[2], t.mm[3]);
    let pct = |x: u64, of: u64| x as f64 * 100.0 / of as f64;
    println!(
        "check 8: seeds 1..=500 mean distance Idle {:.1} m, Mash {:.1} m, SlowMash {:.1} m, Planner {:.1} m, EarlyFall {:.1} m; Mash {:.2}% and SlowMash {:.2}% of Idle; Planner {:.1}% of Idle; falls per match Idle {:.2}, Planner {:.2} ({:.1}% of Idle)",
        idle as f64 / 500_000.0,
        mash as f64 / 500_000.0,
        slow as f64 / 500_000.0,
        planner as f64 / 500_000.0,
        t.mm[4] as f64 / 500_000.0,
        pct(mash, idle),
        pct(slow, idle),
        pct(planner, idle),
        t.falls[0] as f64 / 500.0,
        t.falls[3] as f64 / 500.0,
        pct(t.falls[3], t.falls[0]),
    );
    assert!(mash * 100 < idle * 5, "Mash walks less than 5% of Idle");
    assert!(slow * 100 < idle * 5, "SlowMash walks less than 5% of Idle");
    assert!(planner * 100 >= idle * 115, "Planner walks at least 115% of Idle");
    assert!(t.falls[3] * 100 < t.falls[0] * 60, "Planner has fewer than 60% of Idle's falls");
}

#[test]
fn check9_small_takes_between_30_and_60_percent_of_planners_big_hits() {
    let t = totals();
    let [big, small] = t.planner_big;
    assert!(big + small > 0, "the SMALL share is divided by the big hits taken, which must be above 0");
    let share = small as f64 * 100.0 / (big + small) as f64;
    println!("check 9: Planner big hits taken in front with no crossing: BIG {big}, SMALL {small}; SMALL share {share:.1}%");
    assert!(small * 100 >= (big + small) * 30, "at least 30%");
    assert!(small * 100 <= (big + small) * 60, "at most 60%");
}

#[test]
fn check10_a_fall_does_not_end_the_match() {
    let mut early = 0;
    let mut recovered = 0;
    for seed in 1..=500u64 {
        let m = play(seed, Autoplayer::EarlyFall);
        let Some(first) = m.falls().first() else { continue };
        if first.clock >= 720 {
            continue;
        }
        early += 1;
        let after = |want: fn(&Event) -> bool| m.log().iter().any(|(c, e)| *c > first.clock && want(e));
        if after(|e| *e == Event::Swapped) && after(|e| matches!(e, Event::Blocked { .. })) {
            recovered += 1;
        }
    }
    println!(
        "check 10: EarlyFall falls before clock 720 on {early} of 500 seeds; it swaps again and blocks a big hit after the fall on {recovered} of them ({:.1}%)",
        recovered as f64 * 100.0 / early as f64
    );
    assert!(early >= 300);
    assert!(recovered * 100 >= early * 99);
}

#[test]
fn check11_the_inequality_on_the_default_seed() {
    // G27 2.2: the seed now comes from the rule (the test `seed_rule_gives_the_default_seed`);
    // the inequality of G7 check 11 stays as a test of its own.
    let d = |p| play(DEFAULT_SEED, p).distance();
    let (idle, mash, planner) = (d(Autoplayer::Idle), d(Autoplayer::Mash), d(Autoplayer::Planner));
    println!("check 11: default seed {DEFAULT_SEED}: Idle {idle} mm, Mash {mash} mm, Planner {planner} mm");
    assert!(10 * mash < idle && idle < planner, "10 x Mash < Idle < Planner");
}

/// One decimal of a share in per cent, from whole numbers (rounded half up).
fn per_cent_tenths(part: u64, whole: u64) -> String {
    let tenths = (part * 2000 + whole) / (2 * whole);
    format!("{}.{}", tenths / 10, tenths % 10)
}

#[test]
fn seed_rule_gives_the_default_seed() {
    use frontline_swap::{play_with_longest_stop, seed_rule, SEED_RULE_MEAN_SEEDS};
    let started = std::time::Instant::now();
    let rule = seed_rule();
    let took = started.elapsed();
    println!(
        "seed rule (G27 2.2): seeds left after point 1: {}, point 2: {} (smallest longest stop {:?} steps), point 3: {} (first big hit later than clock {}), point 4: {}; the seed: {:?}",
        rule.left[0], rule.left[1], rule.longest_stop, rule.left[2], rule.earlier_first_big, rule.left[3], rule.seed
    );
    let seed = rule.seed.expect("the rule gives a seed");
    let mut line = format!("seed {seed}:");
    for p in ALL {
        let (m, stop) = play_with_longest_stop(seed, p);
        line += &format!(" {} {} mm (falls {}, longest stop {stop})", p.name(), m.distance(), m.falls().len());
    }
    println!("{line}");
    let (idle, planner) = (play(seed, Autoplayer::Idle).distance(), play(seed, Autoplayer::Planner).distance());
    let idle_total: u64 = SEED_RULE_MEAN_SEEDS.map(|s| play(s, Autoplayer::Idle).distance()).sum();
    assert!(idle_total > 0 && rule.planner_total > 0);
    println!(
        "the two percentages of G27 2.5: A = {}% (Idle / Planner on seed {seed}); B = {}% (totals over seeds 1 to 500: Idle {idle_total} mm, Planner {} mm)",
        per_cent_tenths(idle, planner),
        per_cent_tenths(idle_total, rule.planner_total),
        rule.planner_total
    );
    println!("the rule took {:.1} s", took.as_secs_f64());
    assert_eq!(rule.seed, Some(DEFAULT_SEED), "the rule gives the default seed");
}

#[test]
fn g27_2_1_a_fall_costs_240_steps_and_the_unit_stands_up_at_f_plus_240() {
    use frontline_swap::HandSetUp;
    // BIG in front with 1 HP left falls to a big hit at f = 100; SMALL takes the front at f + 1.
    let mut m = Match::by_hand(HandSetUp {
        seed: 1,
        clock: 90,
        front: Unit::Big,
        hp: [10, Unit::Small.full_hp()],
        hits: vec![hit(100, HitSize::Big)],
    });
    run_to(&mut m, 100);
    let walked = m.distance();
    m.step();
    let f = m.falls()[0];
    assert_eq!((f.clock, f.unit, f.crossing), (100, Unit::Big, false));
    assert_eq!(m.down_time(Unit::Big), 240);
    // No distance in the steps f to f + 239.
    run_to(&mut m, 100 + 240);
    assert_eq!(m.distance(), walked, "no distance in the 240 steps");
    assert!(!m.stands(Unit::Big) && m.down_time(Unit::Big) == 1);
    assert!(at(&m, 100 + 239).is_empty());
    // In the step at f + 240 it stands up first, with the HP of G7 section 2, and the line walks.
    m.step();
    assert_eq!(at(&m, 100 + 240), vec![Event::StoodUp { unit: Unit::Big }]);
    assert!(m.both_stand());
    assert_eq!(m.distance(), walked + 60, "walking in the step at f + 240");
    assert_eq!(m.front(), Unit::Small, "the one that took the front stays in front");
    assert_eq!(m.hp(Unit::Big), 480 + 2, "stands up with 480 and heals behind in the same step");
    println!("G27 2.1: a fall at clock 100 is down for the steps 100 to 339; it stands up, heals and walks in the step at 340");
}

#[test]
fn seed_rule_parts_on_small_cases() {
    use frontline_swap::{first_big_hit, play_with_longest_stop};
    // The longest stop of a match without hits: the 18 steps of the start crossing.
    let mut m = Match::with_hits(0, vec![]);
    m.press();
    let mut run = 0;
    while m.phase() != Phase::Over {
        let d = m.distance();
        m.step();
        run = if m.distance() == d { run + 1 } else { 0 };
        if m.clock() == 18 {
            assert_eq!(run, 18);
        }
    }
    // On a real match the longest stop is at least the 240 steps of a fall that ends inside it.
    for seed in [1, 42, DEFAULT_SEED] {
        for p in ALL {
            let (m, stop) = play_with_longest_stop(seed, p);
            assert_eq!(m.distance(), play(seed, p).distance(), "seed {seed} {}", p.name());
            assert!(stop >= 18, "seed {seed} {}: the start crossing", p.name());
            if m.falls().iter().any(|f| f.clock + DOWN_STEPS <= MATCH_STEPS) {
                assert!(stop >= DOWN_STEPS, "seed {seed} {}: {stop}", p.name());
            }
        }
    }
    // The first big hit lies in 480..=600 or earlier.
    for seed in [1, 2026, DEFAULT_SEED] {
        let first = first_big_hit(seed).unwrap();
        assert!(first <= 600, "seed {seed}: {first}");
        assert_eq!(Some(first), hits_for_seed(seed).iter().find(|h| h.size == HitSize::Big).map(|h| h.clock));
    }
}

#[test]
fn section3_wasted_presses_and_presses_in_over() {
    let mut m = Match::with_hits(0, vec![]);
    m.press();
    run_to(&mut m, MATCH_STEPS);
    assert_eq!(m.phase(), Phase::Over);
    let before = (m.front(), m.counts());
    m.press();
    m.step();
    assert_eq!((m.front(), m.counts()), before, "presses in Over change nothing and are not counted");
    assert_eq!(m.clock(), MATCH_STEPS);
    assert_eq!(m.distance(), 60 * (2700 - 18));
}

#[test]
fn section4_the_behind_unit_heals_up_to_full_hp_only_outside_a_crossing() {
    let mut m = Match::with_hits(0, vec![hit(20, HitSize::Big)]);
    m.press();
    run_to(&mut m, 21);
    assert_eq!(m.hp(Unit::Big), 820);
    m.press(); // SMALL in front, BIG behind, crossing 21..38
    run_to(&mut m, 39);
    assert_eq!(m.hp(Unit::Big), 820, "no healing in a crossing");
    m.step();
    assert_eq!(m.hp(Unit::Big), 822);
    run_to(&mut m, 1000);
    assert_eq!(m.hp(Unit::Big), 1200, "never above full HP");
}

#[test]
fn section7_hits_in_view_and_events_since_the_last_step() {
    let mut m = Match::new(DEFAULT_SEED);
    m.press();
    for _ in 0..400 {
        let view = m.hits_in_view().to_vec();
        assert!(view.windows(2).all(|w| w[0].clock < w[1].clock), "nearest first");
        assert!(view.iter().all(|h| h.clock >= m.clock() && h.clock <= m.clock() + 96));
        let shown = m.hits().iter().filter(|h| h.clock >= m.clock() && h.clock <= m.clock() + 96).count();
        assert_eq!(view.len(), shown);
        m.step();
    }
    // Events since the last step: the presses before it and the step.
    let mut m = Match::with_hits(0, vec![hit(30, HitSize::Big)]);
    m.press();
    m.step();
    assert_eq!(m.events(), &[Event::Swapped], "the start press comes with the first step");
    run_to(&mut m, 30);
    m.press();
    m.step();
    assert_eq!(
        m.events(),
        &[
            Event::Swapped,
            Event::Landed { unit: Unit::Big, damage: 380, crossing: true },
            Event::Landed { unit: Unit::Small, damage: 380, crossing: true },
        ]
    );
    m.step();
    assert!(m.events().is_empty());
}

fn fall(clock: u32, unit: Unit, damage: i32, other_hp: Option<i32>, crossing: bool) -> Fall {
    Fall { clock, unit, damage, hp_before: 100, other_hp, crossing }
}

#[test]
fn section8_the_fall_to_show_and_its_line() {
    let mut m = Match::with_hits(0, vec![]);
    m.press();
    run_to(&mut m, MATCH_STEPS);
    assert_eq!(fix_line(&m), FixLine::NoFall);
    assert_eq!(fix_line(&m).code(), "none:-:0:0");

    use frontline_swap::shown_fall;
    let a = fall(100, Unit::Big, 380, Some(500), false); // spare 120
    let b = fall(200, Unit::Small, 160, Some(400), false); // spare 240
    let c = fall(300, Unit::Small, 160, Some(400), true); // spare 240, later
    let d = fall(400, Unit::Big, 380, None, false); // no spare
    let e = fall(500, Unit::Big, 380, Some(300), false); // no spare
    assert_eq!(shown_fall(&[a, b, c]), Some(b), "the largest spare, the earlier on a tie");
    assert_eq!(shown_fall(&[d, e]), Some(d), "no spare: the earlier");
    assert_eq!(shown_fall(&[d, a]), Some(a));
    assert_eq!(shown_fall(&[]), None);
}

#[test]
fn section8_fix_kinds_from_real_matches() {
    let mut kinds = [0; 4];
    for seed in 1..=200u64 {
        for p in ALL {
            let m = play(seed, p);
            match fix_line(&m) {
                FixLine::Crossing(f) => {
                    assert!(f.crossing);
                    kinds[0] += 1;
                }
                FixLine::Other(f) => {
                    assert!(!f.crossing && f.spare().is_some());
                    kinds[1] += 1;
                }
                FixLine::Nobody(f) => {
                    assert!(!f.crossing && f.spare().is_none());
                    kinds[2] += 1;
                }
                FixLine::NoFall => {
                    assert!(m.falls().is_empty());
                    kinds[3] += 1;
                }
            }
        }
    }
    println!("fix kinds over seeds 1..=200, all players: crossing {}, other {}, nobody {}, none {}", kinds[0], kinds[1], kinds[2], kinds[3]);
}

#[test]
fn section8_the_best_line() {
    assert_eq!(best_line(5000, None), BestLine::FirstMatch);
    assert_eq!(best_line(5000, Some(4000)), BestLine::NewBest { by: 1000 });
    assert_eq!(best_line(5000, Some(5000)), BestLine::Same);
    assert_eq!(best_line(5000, Some(7000)), BestLine::Below { by: 2000 });
}

#[test]
fn section9_mash_and_slowmash_press_twice_at_clock_0() {
    for p in [Autoplayer::Mash, Autoplayer::SlowMash] {
        let mut m = Match::new(DEFAULT_SEED);
        m.press();
        assert!(p.presses(&m));
        m.press();
        assert_eq!((m.front(), m.counts().swaps, m.crossing(), m.clock()), (Unit::Small, 2, 18, 0));
    }
}
