//! `licenses-page write` writes `licenses.html` of both web sets; `licenses-page check` checks
//! that the committed pages equal what it would write, and that both copies of
//! `licenses-rust-std.html` are byte-same to the toolchain's notice file (G16 section 1).

use std::path::Path;
use std::process::exit;

fn main() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let result = match std::env::args().nth(1).as_deref() {
        Some("write") => licenses_page::write_pages(&repo),
        Some("check") => licenses_page::check_pages(&repo),
        _ => {
            eprintln!("licenses-page: give write or check");
            exit(2);
        }
    };
    match result {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
        }
        Err(e) => {
            eprintln!("licenses-page: {e}");
            exit(1);
        }
    }
}
