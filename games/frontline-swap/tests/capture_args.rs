//! The capture command of docs/spec/G18_captures.md (section 2), run as a program: a missing
//! folder, the other language, a folder that is not empty and a wrong cover step end it with exit
//! code 1 and the reason in stderr, before a window opens, and the folder stays as it was.

use std::path::PathBuf;
use std::process::Command;

const PROGRAM: &str = env!("CARGO_BIN_EXE_frontline_swap_capture");

fn own_language() -> &'static str {
    if cfg!(feature = "korean") {
        "ko"
    } else {
        "en"
    }
}

fn other_language() -> &'static str {
    if cfg!(feature = "korean") {
        "en"
    } else {
        "ko"
    }
}

/// A new empty folder outside the repository.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("frontline_swap_capture_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn names(dir: &PathBuf) -> Vec<String> {
    let mut n: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    n.sort();
    n
}

/// Runs the command; it must end with exit code 1, nothing in stdout and the reason and the
/// usage line in stderr. Returns stderr.
fn refused(args: &[&str]) -> String {
    let out = Command::new(PROGRAM).args(args).output().unwrap();
    assert_eq!(out.status.code(), Some(1), "exit code of {args:?}");
    assert!(out.stdout.is_empty(), "stdout of {args:?}");
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.starts_with("frontline_swap_capture: "), "{err}");
    assert!(err.contains("usage: frontline_swap_capture <en|ko> <empty-folder>"), "{err}");
    err
}

#[test]
fn without_a_folder() {
    refused(&[]);
    let err = refused(&[own_language()]);
    assert!(err.contains("give the language and the folder"), "{err}");
}

#[test]
fn in_the_other_language() {
    let dir = scratch("other");
    let err = refused(&[other_language(), dir.to_str().unwrap()]);
    assert!(err.contains(&format!("this build draws the {} words", own_language())), "{err}");
    assert!(names(&dir).is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn into_a_folder_that_is_not_empty() {
    let dir = scratch("full");
    std::fs::write(dir.join("frame_001.png"), b"earlier").unwrap();
    let err = refused(&[own_language(), dir.to_str().unwrap(), "-1280", "600"]);
    assert!(err.contains("is not empty"), "{err}");
    assert_eq!(names(&dir), ["frame_001.png"]);
    assert_eq!(std::fs::read(dir.join("frame_001.png")).unwrap(), b"earlier");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn with_a_wrong_cover_step_or_window_place() {
    let dir = scratch("step");
    let d = dir.to_str().unwrap();
    for args in [
        vec![own_language(), d, "--cover-step", "2700"],
        vec![own_language(), d, "--cover-step", "late"],
        vec![own_language(), d, "-1280"],
        vec![own_language(), d, "left", "600"],
    ] {
        refused(&args);
    }
    assert!(names(&dir).is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}
