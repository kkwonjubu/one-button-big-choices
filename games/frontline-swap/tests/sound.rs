//! Check 7 of docs/spec/G10a_frontline_swap_words_sound.md (section 8): the pure sound function
//! of section 7, row by row, the footsteps, the silent cases, and the order of the files. No
//! sound is loaded or played.

use frontline_swap::board::sound::{footstep_volume, sounds, Cue, File, Player, Sound, FALL_CLICK_DELAY, FILES};
use frontline_swap::board::view::{art_dir, load_art, Clip, ClipData};
use frontline_swap::control::Control;
use frontline_swap::{HandSetUp, Hit, HitSize, Match, Phase, Unit, DOWN_STEPS, VIEW_STEPS};

fn run() -> ClipData {
    let loaded = load_art(&art_dir());
    assert!(loaded.problems.is_empty(), "every file loads: {:?}", loaded.problems);
    *loaded.art.clip(Clip::HunterRun).expect("hunter_run")
}

/// A match in Walking at clock 300 with BIG in front, the HP given (BIG, SMALL) and one hit.
fn walking(hp: [i32; 2], hit: Hit) -> Match {
    Match::by_hand(HandSetUp { seed: 1, clock: 300, front: Unit::Big, hp, hits: vec![hit] })
}

const FULL: [i32; 2] = [1200, 800];

/// The sounds (without footsteps) of a press or step.
fn of(m: &mut Match, what: impl FnOnce(&mut Match)) -> Vec<(Sound, f64, u64)> {
    let before = m.clone();
    what(m);
    sounds(&before, m, None).iter().map(|c| (c.sound, c.volume, c.delay)).collect()
}

fn step_until(m: &mut Match, clock: u32) -> Vec<(Sound, f64, u64)> {
    let mut all = Vec::new();
    while m.clock() <= clock {
        all.extend(of(m, Match::step));
    }
    all
}

#[test]
fn check7_a_swap_and_the_start_press_whoosh() {
    let mut m = Match::new(1);
    assert_eq!(of(&mut m, Match::press), vec![(Sound::Whoosh, 0.8, 0)], "the start press");
    step_until(&mut m, 30);
    assert_eq!(of(&mut m, Match::press), vec![(Sound::Whoosh, 0.8, 0)], "a swap");
    println!("check 7: a swap (the start press too) -> whoosh 0.8");
}

#[test]
fn check7_small_and_medium_hits_click() {
    for size in [HitSize::Small, HitSize::Medium] {
        let mut m = walking(FULL, Hit { clock: 305, size });
        assert_eq!(step_until(&mut m, 305), vec![(Sound::Click, 0.4, 0)], "{size:?}");
    }
    println!("check 7: a small or medium hit that lands on a unit -> click 0.4");
}

#[test]
fn check7_a_blocked_big_hit_latches() {
    let mut m = walking(FULL, Hit { clock: 305, size: HitSize::Big });
    assert_eq!(step_until(&mut m, 305), vec![(Sound::Latch, 0.6, 0)]);
    assert_eq!(m.counts().blocked, 1);
    println!("check 7: a blocked big hit -> latch 0.6");
}

#[test]
fn check7_a_fall_latches_then_clicks_21_ticks_later() {
    let mut m = walking([300, 800], Hit { clock: 305, size: HitSize::Big });
    assert_eq!(step_until(&mut m, 305), vec![(Sound::Latch, 0.6, 0), (Sound::Click, 0.6, FALL_CLICK_DELAY)]);
    assert!(!m.stands(Unit::Big));
    println!("check 7: a unit falls (big hit) -> latch 0.6, then click 0.6 after {FALL_CLICK_DELAY} ticks");
}

#[test]
fn g27_2_3_the_click_of_standing_up_comes_240_steps_after_the_fall() {
    // A fall at 305: no sound in the steps 306 to 544, the click in the step at 545.
    let mut m = walking([300, 800], Hit { clock: 305, size: HitSize::Big });
    step_until(&mut m, 305);
    assert_eq!(m.down_time(Unit::Big), 240);
    let quiet = step_until(&mut m, 305 + 239);
    assert!(quiet.is_empty(), "{quiet:?}");
    assert!(!m.stands(Unit::Big));
    assert_eq!(of(&mut m, Match::step), vec![(Sound::Click, 0.4, 0)]);
    assert!(m.stands(Unit::Big));
    println!("G27 2.3: a fall at clock 305; the click of standing up in the step at 545, 4.0 s later");
}

#[test]
fn check7_a_unit_that_stands_up_clicks() {
    let mut m = walking([300, 800], Hit { clock: 305, size: HitSize::Big });
    step_until(&mut m, 305);
    let mut heard = Vec::new();
    for _ in 0..DOWN_STEPS {
        heard.extend(of(&mut m, Match::step));
    }
    assert!(m.stands(Unit::Big));
    assert_eq!(heard, vec![(Sound::Click, 0.4, 0)]);
    println!("check 7: a unit stands up -> click 0.4");
}

#[test]
fn check7_a_medium_hit_that_fells_gives_click_latch_and_a_late_click() {
    let mut m = walking([100, 800], Hit { clock: 305, size: HitSize::Medium });
    let heard = step_until(&mut m, 305);
    assert_eq!(heard, vec![(Sound::Click, 0.4, 0), (Sound::Latch, 0.6, 0), (Sound::Click, 0.6, 21)]);
    println!("check 7: a medium hit that makes a unit fall -> {heard:?}");
}

#[test]
fn check7_a_hit_in_a_crossing_clicks_once() {
    let mut m = walking(FULL, Hit { clock: 305, size: HitSize::Medium });
    of(&mut m, Match::press);
    let heard = step_until(&mut m, 305);
    let landed = m.log().iter().filter(|(_, e)| matches!(e, frontline_swap::Event::Landed { crossing: true, .. })).count();
    assert_eq!(landed, 2, "the hit strikes both units");
    assert_eq!(heard, vec![(Sound::Click, 0.4, 0)]);
    println!("check 7: a medium hit in a crossing strikes both units and clicks once");
}

#[test]
fn check7_no_sound_from_a_big_hit_in_a_crossing_without_a_fall_or_a_wasted_press() {
    let mut m = walking(FULL, Hit { clock: 305, size: HitSize::Big });
    of(&mut m, Match::press);
    assert!(step_until(&mut m, 305).is_empty(), "a big hit in a crossing without a fall");
    assert!(m.both_stand());

    let mut m = walking([300, 800], Hit { clock: 305, size: HitSize::Big });
    step_until(&mut m, 305);
    let heard = of(&mut m, Match::press);
    assert_eq!(m.counts().wasted, 1);
    assert!(heard.is_empty(), "a wasted press");
    println!("check 7: no sound from a big hit in a crossing without a fall, nor from a wasted press");
}

#[test]
fn check7_no_sound_from_the_preview() {
    let run = run();
    let mut c = Control::new(1);
    let mut loops = 0;
    for _ in 0..600 {
        let before = c.real().clone();
        c.frame(1.0 / 60.0, &[]);
        assert!(sounds(&before, c.real(), Some(&run)).is_empty());
        loops = c.preview().unwrap().loops();
    }
    assert!(loops >= 4, "the preview looped with its own press and its blocked big hit");
    println!("check 7: 600 frames of the preview ({loops} loops, each with a swap and a blocked big hit) -> no sound");
}

/// The e (96 - steps before landing) of every footstep of a match with only `hit`, from the
/// start press to the landing, and their volumes.
fn footsteps(size: HitSize, run: &ClipData) -> Vec<(u32, f64)> {
    let hit = Hit { clock: 200, size };
    let mut m = Match::with_hits(1, vec![hit]);
    let mut steps = Vec::new();
    let mut take = |before: &Match, after: &Match| {
        for c in sounds(before, after, Some(run)).into_iter().filter(|c: &Cue| c.sound == Sound::Step) {
            steps.push((VIEW_STEPS - (hit.clock - c.clock), c.volume));
        }
    };
    let before = m.clone();
    m.press();
    take(&before, &m);
    while m.phase() == Phase::Walking && m.clock() <= hit.clock {
        let before = m.clone();
        m.step();
        take(&before, &m);
    }
    steps
}

#[test]
fn check7_footsteps_of_a_hit_that_is_the_nearest_all_the_way() {
    let run = run();
    let want: [(HitSize, &[u32]); 3] = [
        (HitSize::Big, &[0, 31, 61, 91]),
        (HitSize::Medium, &[0, 16, 32, 48, 63, 79, 95]),
        (HitSize::Small, &[0, 10, 20, 29, 39, 48, 58, 67, 77, 86]),
    ];
    for (size, es) in want {
        let got = footsteps(size, &run);
        let got_e: Vec<u32> = got.iter().map(|(e, _)| *e).collect();
        assert_eq!(got_e, es.to_vec(), "{size:?}");
        for (e, v) in &got {
            let p = f64::from(*e) / 96.0;
            assert!((v - (0.45 + 0.55 * p)).abs() < 1e-12, "{size:?} e {e}: volume {v}");
        }
        println!("check 7: {size:?} hit, the nearest all the way: footsteps at e = {got_e:?}, volumes {:.3}..{:.3}", got[0].1, got[got.len() - 1].1);
    }
    assert!((footstep_volume(96) - 0.45).abs() < 1e-12 && (footstep_volume(0) - 1.0).abs() < 1e-12);
    // Without hunters (the plain board of G8) there are none.
    let mut m = Match::with_hits(1, vec![Hit { clock: 200, size: HitSize::Big }]);
    let before = m.clone();
    m.press();
    for _ in 0..200 {
        m.step();
    }
    assert!(sounds(&before, &m, None).iter().all(|c| c.sound != Sound::Step));
}

#[test]
fn check7_a_frame_of_several_steps_hears_what_its_steps_hear() {
    // One call over a frame of six steps gives the same sounds as six calls of one step.
    let run = run();
    let mut m = Match::new(2026);
    m.press();
    let mut one_by_one = Vec::new();
    let mut by_frames = Vec::new();
    let mut frame_start = m.clone();
    while m.phase() == Phase::Walking {
        let before = m.clone();
        m.step();
        one_by_one.extend(sounds(&before, &m, Some(&run)));
        if m.clock() % 6 == 0 || m.phase() != Phase::Walking {
            by_frames.extend(sounds(&frame_start, &m, Some(&run)));
            frame_start = m.clone();
        }
    }
    // A frame lists its events before its footsteps; compare in the order of the clock.
    for list in [&mut one_by_one, &mut by_frames] {
        list.sort_by(|a, b| (a.clock, format!("{:?}", a.sound), a.delay).cmp(&(b.clock, format!("{:?}", b.sound), b.delay)));
    }
    assert_eq!(one_by_one, by_frames);
    let steps = one_by_one.iter().filter(|c| c.sound == Sound::Step).count();
    println!("check 7: seed 2026 with no press after the start: {} sounds, {steps} footsteps, the same in frames of 6 steps", one_by_one.len());
}

#[test]
fn check7_the_player_turns_the_footstep_files_and_waits_for_late_sounds() {
    let mut p = Player::new();
    let step = Cue { sound: Sound::Step, volume: 0.5, delay: 0, clock: 0 };
    let files: Vec<File> = (0..7).flat_map(|t| p.due(t, &[step])).map(|(f, _)| f).collect();
    assert_eq!(files, [0, 1, 2, 3, 4, 0, 1].map(File::Step).to_vec());
    let late = Cue { sound: Sound::Click, volume: 0.6, delay: 21, clock: 0 };
    let now = Cue { sound: Sound::Latch, volume: 0.6, delay: 0, clock: 0 };
    assert_eq!(p.due(100, &[now, late]), vec![(File::Latch, 0.6)]);
    assert!(p.due(120, &[]).is_empty());
    assert_eq!(p.due(121, &[]), vec![(File::Click, 0.6)]);
    assert_eq!(File::Step(4).index(), 7);
    println!("check 7: footsteps play step_0 .. step_4 in turn; the late click plays 21 ticks after its latch");
}

/// The number of 16 bit samples of a WAV file by its content: RIFF/WAVE, a `fmt ` chunk with PCM
/// (format 1) at 16 bit, and a `data` chunk. Anything else is an error.
fn wav_pcm16_samples(bytes: &[u8]) -> Result<usize, String> {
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
            samples = Some(body.len() / 2);
        }
        at += 8 + size + size % 2;
    }
    match (format, samples) {
        (Some((1, 16)), Some(n)) => Ok(n),
        (Some((f, b)), Some(_)) => Err(format!("format {f}, {b} bit")),
        _ => Err("no fmt or no data chunk".into()),
    }
}

#[test]
fn g30_check1_every_sound_is_a_wav_file() {
    let repo = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    for f in FILES {
        assert!(f.ends_with(".wav"), "{f}: the name ends in .wav");
        let mut places = vec![repo.join("materials/sound").join(f)];
        for set in ["web", "web_en"] {
            places.push(repo.join(set).join("frontline-swap/assets/sound").join(f));
        }
        for p in places {
            let bytes = std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            let n = wav_pcm16_samples(&bytes).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            assert!(n > 0, "{}: samples", p.display());
        }
    }
    println!("G30 check 1: the {} sounds of Frontline Swap are 16 bit PCM WAV files with .wav names under materials/sound/ and in both web sets", FILES.len());
}
