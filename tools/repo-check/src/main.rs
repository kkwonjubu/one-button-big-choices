//! `repo-check [--words FILE]`: the repository check of G17 section 5, run at the top of the
//! repository (or anywhere inside it). `--words` gives the private word list, a file outside the
//! repository; without it, check 4 is SKIPPED. Exit code 0 when no check FAILs, 1 when one does,
//! 2 when the repository cannot be read.

use std::path::PathBuf;
use std::process::{exit, Command};

fn main() {
    let mut words = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--words" => match args.next() {
                Some(path) => words = Some(PathBuf::from(path)),
                None => usage(),
            },
            _ => usage(),
        }
    }
    let top = match Command::new("git").args(["rev-parse", "--show-toplevel"]).output() {
        Ok(out) if out.status.success() => PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()),
        _ => {
            eprintln!("repo-check: not inside a git repository");
            exit(2);
        }
    };
    let opts = repo_check::Options { repo: top, words, ..Default::default() };
    match repo_check::run(&opts) {
        Ok(lines) => {
            print!("{}", repo_check::report(&lines));
            if lines.iter().any(|l| l.status == repo_check::Status::Fail) {
                exit(1);
            }
        }
        Err(e) => {
            eprintln!("repo-check: {e}");
            exit(2);
        }
    }
}

fn usage() -> ! {
    eprintln!("usage: repo-check [--words FILE]");
    exit(2);
}
