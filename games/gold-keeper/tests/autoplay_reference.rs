//! The autoplay reference file of the G3 spec (docs/spec/G3_gold_keeper_reference.md):
//! 12 lines of autoplayer results that the rules must produce byte for byte.
//!
//! The file is written only by the ignored test `write_reference_file`:
//! `cargo test --offline --locked -p gold_keeper --test autoplay_reference -- --ignored write_reference_file`

use std::path::PathBuf;

use gold_keeper::autoplay::ALL;
use gold_keeper::{fix_line, gold_at, play, Autoplayer, Event, Match, Phase, DEFAULT_SEED};

/// The seeds of the file, in order: the default seed chosen in G2, then 4242.
const SEEDS: [u64; 2] = [DEFAULT_SEED, 4242];

/// The field names of one line, in order.
const FIELDS: [&str; 9] = [
    "seed", "player", "score", "sorties", "kept", "reached", "expired", "wasted", "fix",
];

fn reference_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join("gold_keeper_autoplay.txt")
}

fn line(seed: u64, player: Autoplayer, m: &Match) -> String {
    let c = m.counts();
    let (kind, a, b) = fix_line(m).code();
    format!(
        "seed={seed} player={} score={} sorties={} kept={} reached={} expired={} wasted={} fix={kind}:{a}:{b}\n",
        player.name(),
        m.score(),
        c.sorties,
        c.kept,
        c.reached,
        c.expired,
        c.wasted,
    )
}

/// The 12 lines, built from the rules part.
fn build() -> String {
    let mut out = String::new();
    for seed in SEEDS {
        for player in ALL {
            out.push_str(&line(seed, player, &play(seed, player)));
        }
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

/// One parsed line: the field values in the order of `FIELDS`.
fn fields(line: &str) -> Vec<(String, String)> {
    line.split(' ')
        .map(|f| {
            let (k, v) = f.split_once('=').expect("key=value");
            (k.to_string(), v.to_string())
        })
        .collect()
}

fn num(fs: &[(String, String)], key: &str) -> u64 {
    fs.iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.parse().expect("a number"))
        .expect("the field")
}

#[test]
#[ignore = "writes the reference file; run it only on purpose"]
fn write_reference_file() {
    let path = reference_path();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, build()).unwrap();
}

#[test]
fn check1_reference_file_matches() {
    let file = read_file();
    if let Err(e) = compare(&build(), &file) {
        panic!("the autoplay reference file does not match the rules\n{e}");
    }
}

#[test]
fn check2_twelve_ascii_lines_in_field_order() {
    let bytes = std::fs::read(reference_path()).unwrap();
    assert!(bytes.iter().all(|b| b.is_ascii()), "pure ASCII");
    assert!(!bytes.contains(&b'\r'), "LF endings only");
    assert_eq!(bytes.last(), Some(&b'\n'), "ends with LF");
    let text = String::from_utf8(bytes).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 12);
    for l in &lines {
        let fs = fields(l);
        let keys: Vec<&str> = fs.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, FIELDS, "field order of {l:?}");
        for key in ["seed", "score", "sorties", "kept", "reached", "expired", "wasted"] {
            num(&fs, key);
        }
        let fix = &fs[8].1;
        let parts: Vec<&str> = fix.split(':').collect();
        assert_eq!(parts.len(), 3, "fix of {l:?}");
        assert!(
            ["expired", "late", "norecall", "wasted", "empty", "best"].contains(&parts[0]),
            "fix kind of {l:?}"
        );
        parts[1].parse::<i64>().unwrap();
        parts[2].parse::<i64>().unwrap();
    }
}

#[test]
fn check3_seed_and_player_order() {
    let text = read_file();
    let got: Vec<(String, String)> = text
        .lines()
        .map(|l| {
            let fs = fields(l);
            (fs[0].1.clone(), fs[1].1.clone())
        })
        .collect();
    let want: Vec<(String, String)> = SEEDS
        .iter()
        .flat_map(|s| ALL.iter().map(move |p| (s.to_string(), p.name().to_string())))
        .collect();
    assert_eq!(got, want);
    assert_eq!(SEEDS, [1207, 4242]);
    let names: Vec<&str> = ALL.iter().map(|p| p.name()).collect();
    assert_eq!(
        names,
        ["Mash", "React", "Ideal", "LateThenIdeal", "Early", "Never"]
    );
}

#[test]
fn check4_cross_checks_from_the_file() {
    let text = read_file();
    let rows: Vec<Vec<(String, String)>> = text.lines().map(fields).collect();
    let player = |fs: &[(String, String)]| fs[1].1.clone();
    for fs in &rows {
        let seed = num(fs, "seed");
        let name = player(fs);
        let p = *ALL.iter().find(|p| p.name() == name).unwrap();
        let m = play(seed, p);
        let expired = num(fs, "expired");
        // expired is 0 or 1 and matches whether an expired event is in the match.
        assert!(expired <= 1);
        let has_event = m
            .events()
            .iter()
            .any(|(_, e)| matches!(e, Event::Expired { .. }));
        assert_eq!(expired == 1, has_event, "{name} seed {seed}");
        if p == Autoplayer::Never {
            assert_eq!(num(fs, "score"), 0);
            assert_eq!(num(fs, "kept"), 0);
            // 1 exactly when gold was carried in Camp at clock 2700.
            let carried_in_camp =
                m.end_phase() == Some(Phase::Camp) && gold_at(m.camp_timer()) > 0;
            assert_eq!(expired == 1, carried_in_camp, "Never seed {seed}");
        }
        if p == Autoplayer::LateThenIdeal {
            assert_eq!(num(fs, "reached"), 1, "LateThenIdeal seed {seed}");
        }
    }
    for seed in SEEDS {
        let score = |name: &str| {
            let fs = rows
                .iter()
                .find(|fs| num(fs, "seed") == seed && fs[1].1 == name)
                .unwrap();
            num(fs, "score")
        };
        let (mash, react, ideal) = (score("Mash"), score("React"), score("Ideal"));
        assert!(mash * 5 < react, "seed {seed}: Mash {mash}, React {react}");
        assert!(mash * 5 < ideal, "seed {seed}: Mash {mash}, Ideal {ideal}");
    }
}

#[test]
fn check5_any_changed_number_fails() {
    // Work on an in-memory duplicate of the file text; the committed file is never edited.
    let file = read_file();
    let built = build();
    assert!(compare(&built, &file).is_ok());
    let bytes = file.as_bytes();
    let mut changed = 0;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let n: u64 = file[start..i].parse().unwrap();
            let dup = format!("{}{}{}", &file[..start], n + 1, &file[i..]);
            let err = compare(&built, &dup).expect_err("a changed number must fail");
            if changed == 0 {
                println!("check5 example, first number changed in a duplicate:\n{err}");
            }
            changed += 1;
        } else {
            i += 1;
        }
    }
    println!("check5: {changed} numbers changed one at a time, every one fails");
    // Nine numbers per line: seed, score, sorties, kept, reached, expired, wasted and the two
    // numbers of fix.
    assert_eq!(changed, 12 * 9);
}
