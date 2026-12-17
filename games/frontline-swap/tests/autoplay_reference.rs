//! The reference file of the G7 spec, section 10: 15 lines of autoplayer results that the
//! rules must produce byte for byte (check 12).
//!
//! The file is written only by the ignored test `write_reference_file`:
//! `cargo test --offline --locked -p frontline_swap --test autoplay_reference -- --ignored write_reference_file`

use std::path::PathBuf;

use frontline_swap::autoplay::{Autoplayer, ALL};
use frontline_swap::{fix_line, play, Match, DEFAULT_SEED};

/// The seeds of lines 1 to 10: the default seed, then 4242.
const SEEDS: [u64; 2] = [DEFAULT_SEED, 4242];

/// The field names of lines 1 to 10 and of lines 11 to 15.
const MATCH_FIELDS: [&str; 8] = ["seed", "player", "mm", "swaps", "wasted", "falls", "blocked", "fix"];
const TOTAL_FIELDS: [&str; 10] = [
    "seeds", "player", "mm", "min", "max", "swaps", "wasted", "falls", "blocked", "bigtaken",
];

fn reference_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join("frontline_swap_autoplay.txt")
}

fn match_line(seed: u64, player: Autoplayer, m: &Match) -> String {
    let c = m.counts();
    format!(
        "seed={seed} player={} mm={} swaps={} wasted={} falls={} blocked={} fix={}\n",
        player.name(),
        m.distance(),
        c.swaps,
        c.wasted,
        m.falls().len(),
        c.blocked,
        fix_line(m).code(),
    )
}

fn total_line(player: Autoplayer) -> String {
    let (mut mm, mut min, mut max) = (0u64, u64::MAX, 0u64);
    let (mut swaps, mut wasted, mut falls, mut blocked) = (0u64, 0u64, 0u64, 0u64);
    let mut big = [0u64; 2];
    for seed in 1..=500u64 {
        let m = play(seed, player);
        let c = m.counts();
        mm += m.distance();
        min = min.min(m.distance());
        max = max.max(m.distance());
        swaps += u64::from(c.swaps);
        wasted += u64::from(c.wasted);
        falls += m.falls().len() as u64;
        blocked += u64::from(c.blocked);
        big[0] += u64::from(c.big_taken[0]);
        big[1] += u64::from(c.big_taken[1]);
    }
    format!(
        "seeds=1..500 player={} mm={mm} min={min} max={max} swaps={swaps} wasted={wasted} falls={falls} blocked={blocked} bigtaken={}:{}\n",
        player.name(),
        big[0],
        big[1]
    )
}

/// The 15 lines, built from the rules part.
fn build() -> String {
    let mut out = String::new();
    for seed in SEEDS {
        for player in ALL {
            out.push_str(&match_line(seed, player, &play(seed, player)));
        }
    }
    for player in ALL {
        out.push_str(&total_line(player));
    }
    out
}

/// Compare a built text with the file text; on a mismatch give the first differing line
/// from both sides.
fn compare(built: &str, file: &str) -> Result<(), String> {
    if built == file {
        return Ok(());
    }
    let b: Vec<&str> = built.split_inclusive('\n').collect();
    let f: Vec<&str> = file.split_inclusive('\n').collect();
    for i in 0..b.len().max(f.len()) {
        let (x, y) = (b.get(i).copied(), f.get(i).copied());
        if x != y {
            return Err(format!(
                "first difference at line {}:\n  built: {:?}\n  file:  {:?}",
                i + 1,
                x.unwrap_or("<none>"),
                y.unwrap_or("<none>")
            ));
        }
    }
    Err("the texts differ".to_string())
}

fn read_file() -> String {
    std::fs::read_to_string(reference_path()).expect("the reference file exists")
}

/// The keys of one line, in order.
fn keys(line: &str) -> Vec<String> {
    line.split(' ')
        .map(|f| f.split_once('=').expect("key=value").0.to_string())
        .collect()
}

/// The form of section 10: 15 ASCII lines, one space between fields, LF after every line,
/// the fields in order, the seeds and players in order.
fn check_form(text: &str) {
    assert!(text.is_ascii(), "pure ASCII");
    assert!(!text.contains('\r'), "LF endings only");
    assert!(text.ends_with('\n'), "LF after the last line");
    assert!(!text.contains("  ") && !text.contains('\t'), "one space between fields");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 15);
    let mut i = 0;
    for seed in SEEDS {
        for p in ALL {
            let l = lines[i];
            assert_eq!(keys(l), MATCH_FIELDS, "line {}", i + 1);
            assert!(l.starts_with(&format!("seed={seed} player={} ", p.name())), "line {}", i + 1);
            let fix = l.rsplit_once("fix=").unwrap().1;
            let parts: Vec<&str> = fix.split(':').collect();
            assert_eq!(parts.len(), 4, "fix of line {}", i + 1);
            assert!(["crossing", "other", "nobody", "none"].contains(&parts[0]));
            if parts[0] == "none" {
                assert_eq!(fix, "none:-:0:0");
            } else {
                assert!(["BIG", "SMALL"].contains(&parts[1]));
                parts[2].parse::<i32>().unwrap();
                parts[3].parse::<u32>().unwrap();
            }
            i += 1;
        }
    }
    for p in ALL {
        let l = lines[i];
        assert_eq!(keys(l), TOTAL_FIELDS, "line {}", i + 1);
        assert!(l.starts_with(&format!("seeds=1..500 player={} ", p.name())), "line {}", i + 1);
        i += 1;
    }
}

#[test]
#[ignore = "writes the reference file; run it only on purpose"]
fn write_reference_file() {
    let path = reference_path();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, build()).unwrap();
}

#[test]
fn built_lines_have_the_form_of_section_10() {
    let a = build();
    check_form(&a);
    assert_eq!(a, build(), "two builds give the same text");
    assert_eq!(SEEDS, [DEFAULT_SEED, 4242]);
    let names: Vec<&str> = ALL.iter().map(|p| p.name()).collect();
    assert_eq!(names, ["Idle", "Mash", "SlowMash", "Planner", "EarlyFall"]);
}

#[test]
fn check12_reference_file_matches() {
    let file = read_file();
    check_form(&file);
    if let Err(e) = compare(&build(), &file) {
        panic!("the autoplay reference file does not match the rules\n{e}");
    }
}

#[test]
fn check12_a_changed_number_in_a_duplicate_fails() {
    let file = read_file();
    // A temporary duplicate of the file with one number changed (the mm of line 1).
    let line1 = file.lines().next().unwrap();
    let mm: u64 = line1.split(' ').find_map(|f| f.strip_prefix("mm=")).unwrap().parse().unwrap();
    let changed = file.replacen(&format!(" mm={mm} "), &format!(" mm={} ", mm + 1), 1);
    assert_ne!(changed, file);
    let dir = std::env::temp_dir().join(format!("frontline_swap_check12_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let copy = dir.join("frontline_swap_autoplay.txt");
    std::fs::write(&copy, &changed).unwrap();
    let read_back = std::fs::read_to_string(&copy).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    match compare(&build(), &read_back) {
        Ok(()) => panic!("the changed duplicate was accepted"),
        Err(e) => println!("check 12: the duplicate with mm={} in line 1 fails as it should:\n{e}", mm + 1),
    }
    assert!(compare(&build(), &file).is_ok());
}
