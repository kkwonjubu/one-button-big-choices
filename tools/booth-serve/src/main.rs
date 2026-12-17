//! `booth-serve [address] [folder]`: serves one web set from the booth computer (G15 section 1).
//!
//! The address defaults to 127.0.0.1:8080 and the folder to the English web set of this
//! repository. It serves until the window is closed.

use std::io::Write;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::exit;
use std::sync::Arc;

use booth_serve::{default_folder, serve, Log, DEFAULT_ADDRESS, WAIT_LIMIT};

fn main() {
    let mut args = std::env::args().skip(1);
    let address = args.next().unwrap_or_else(|| DEFAULT_ADDRESS.to_string());
    let folder = args.next().map(PathBuf::from).unwrap_or_else(default_folder);

    if !folder.join("index.html").is_file() {
        eprintln!("booth-serve: no index.html in the folder {}", folder.display());
        exit(2);
    }
    let folder = std::fs::canonicalize(&folder).unwrap_or(folder);
    let listener = match TcpListener::bind(&address) {
        Ok(listener) => listener,
        Err(e) => {
            eprintln!("booth-serve: cannot listen on {address}: {e}");
            exit(1);
        }
    };
    let shown = listener.local_addr().map(|a| a.to_string()).unwrap_or(address);
    println!("Serving {} at http://{shown}/", folder.display());

    let log: Log = Arc::new(|line: &str| {
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
    });
    serve(listener, folder, WAIT_LIMIT, log)
}
