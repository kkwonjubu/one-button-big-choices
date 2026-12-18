//! `repo-check [--words FILE]`: the repository check of G17 section 5, run at the top of the
//! repository (or anywhere inside it). `--words` gives the private word list, a file outside the
//! repository; without it, check 4 is SKIPPED. Exit code 0 when no check FAILs, 1 when one does,
//! 2 when the repository cannot be read.
//!
//! Every line the program writes, to the standard output and to the standard error, goes through
//! `say`, the one place that writes. It puts each line through `repo_check::mask` right before it
//! is written, so that no listed word, home path, mail address or key comes out, whatever made
//! the line.

use std::path::PathBuf;
use std::process::{exit, Command};

/// Where a line goes.
enum To {
    Out,
    Err,
}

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
    // The listed words, for the marks. Check 4 reads the list again and says what is wrong with
    // it; a list that cannot be read gives no words to mark.
    let listed = words.as_deref().and_then(|p| repo_check::read_word_list(p).ok()).unwrap_or_default();
    let top = match Command::new("git").args(["rev-parse", "--show-toplevel"]).output() {
        Ok(out) if out.status.success() => PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()),
        _ => {
            say(&listed, To::Err, "repo-check: not inside a git repository");
            exit(2);
        }
    };
    let opts = repo_check::Options { repo: top, words, ..Default::default() };
    match repo_check::run(&opts) {
        Ok(lines) => {
            say(&listed, To::Out, &repo_check::report(&lines));
            if lines.iter().any(|l| l.status == repo_check::Status::Fail) {
                exit(1);
            }
        }
        Err(e) => {
            say(&listed, To::Err, &format!("repo-check: {e}"));
            exit(2);
        }
    }
}

fn usage() -> ! {
    say(&[], To::Err, "usage: repo-check [--words FILE]");
    exit(2);
}

/// The one place where the program writes. Each line of `text` goes through `repo_check::mask`
/// right before it is written, and ends with a line end.
fn say(listed: &[Vec<u8>], to: To, text: &str) {
    let mut out = String::new();
    for line in text.strip_suffix('\n').unwrap_or(text).split('\n') {
        out.push_str(&repo_check::mask(line, listed));
        out.push('\n');
    }
    match to {
        To::Out => print!("{out}"),
        To::Err => eprint!("{out}"),
    }
}
