//! The frame sheets of the nine Gold Keeper clips (G4 spec, section 2): the load test, the
//! data defaults and the hunter marks.

use std::path::PathBuf;

use gold_keeper::render::built_in_rig;
use gold_keeper::sheet::{find_marks, png_size, ClipId, Rig, HUNTER_ORIGIN, HUNTER_STEP, SCOUT_ORIGIN};
use macroquad::prelude::{Image, ImageFormat};

fn art_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../materials/gold-keeper/art")
}

fn expected(id: ClipId) -> (usize, usize) {
    match id {
        ClipId::ScoutIdle => (96, 8),
        ClipId::ScoutLook => (12, 8),
        ClipId::ScoutPick => (90, 8),
        ClipId::ScoutRun => (48, 8),
        ClipId::ScoutStop => (12, 8),
        ClipId::HunterRun => (64, 8),
        ClipId::HunterStop => (10, 8),
        ClipId::HunterReach => (1, 1),
        ClipId::HunterLost => (54, 8),
    }
}

#[test]
fn load_test_all_nine_clips() {
    let rig = Rig::load(&art_dir()).expect("all nine data files");
    for id in ClipId::ALL {
        let d = rig.clip(id);
        let (n, cols) = expected(id);
        assert_eq!((d.frames, d.cols), (n, cols), "{}", id.file_stem());
        assert_eq!(d.frame_lines, n, "{}: one frame line per frame", id.file_stem());
        let png = std::fs::read(art_dir().join(format!("{}.png", id.file_stem()))).unwrap();
        let (w, h) = png_size(&png).expect("a PNG header");
        assert!(d.fits(w, h), "{}: {n} frames of {:?} in {w}x{h}", id.file_stem(), d.cell);
        if id.is_scout() {
            assert_eq!(d.feet.len(), n, "{}: feet of every frame", id.file_stem());
            assert!((d.board - 0.8).abs() < 1e-9);
        } else {
            assert!(d.feet.is_empty());
            assert!((d.board - 0.6624).abs() < 1e-9);
        }
    }
    // The data built into the program equals the files.
    assert_eq!(built_in_rig(), rig);
}

#[test]
fn defaults_of_origin_and_step() {
    let rig = Rig::load(&art_dir()).unwrap();
    for id in ClipId::ALL {
        if id.is_scout() {
            assert_eq!(rig.origin(id), SCOUT_ORIGIN, "{}", id.file_stem());
        } else {
            assert_eq!(rig.origin(id), HUNTER_ORIGIN, "{}", id.file_stem());
            assert_eq!(rig.step(id), HUNTER_STEP, "{}", id.file_stem());
        }
    }
    // The look and stop clips have no STEP line: the run clip's step is the default.
    assert_eq!(rig.step(ClipId::ScoutLook), rig.step(ClipId::ScoutRun));
    let stop = rig.clip(ClipId::ScoutStop);
    assert_eq!(stop.push.len(), 11);
    assert_eq!(stop.run_step, rig.clip(ClipId::ScoutRun).step);
}

#[test]
fn hunter_marks_are_found_in_every_frame() {
    let rig = Rig::load(&art_dir()).unwrap();
    for id in [
        ClipId::HunterRun,
        ClipId::HunterStop,
        ClipId::HunterReach,
        ClipId::HunterLost,
    ] {
        let bytes = std::fs::read(art_dir().join(format!("{}.png", id.file_stem()))).unwrap();
        let img = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).unwrap();
        let d = rig.clip(id);
        let (mut eyes, mut lanterns) = (0, 0);
        for k in 0..d.frames {
            let m = find_marks(&img.bytes, u32::from(img.width), d.cell_rect(k));
            if let Some(e) = m.eye {
                eyes += 1;
                assert!(e.y < f64::from(d.cell.1) * 0.3);
            }
            if let Some(l) = m.lantern {
                lanterns += 1;
                assert!(l.x >= 0.0 && l.x < f64::from(d.cell.0));
                assert!(l.y >= 0.0 && l.y < f64::from(d.cell.1));
            }
        }
        println!("marks {}: eye in {eyes}/{n}, lantern in {lanterns}/{n}", id.file_stem(), n = d.frames);
        assert_eq!(eyes, d.frames, "{}: an eye slit in every frame", id.file_stem());
    }
}
