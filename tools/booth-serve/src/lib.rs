//! The booth server of G15: gives out the files of one web set over HTTP on this computer.
//!
//! - Which file an address means: [`map_path`] and [`resolve`] (section 2).
//! - Answers: [`content_type`], [`parse_range`] and the answer of one request (section 3).
//! - Connections: one request for each, side by side, a wait limit while the request comes in
//!   (section 4), and exactly one line for each connection (section 5).
//!
//! It only reads files. It never writes to the folder and never connects anywhere.

use std::fs::File;
use std::io::{self, BufWriter, ErrorKind, Read, Seek, SeekFrom, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

/// The wait limit of section 4: no new byte of the request for this long closes the connection.
pub const WAIT_LIMIT: Duration = Duration::from_secs(10);

/// The pause after a failure to take in a new connection (section 4).
pub const ACCEPT_PAUSE: Duration = Duration::from_millis(100);

/// The address used when none is given (section 1).
pub const DEFAULT_ADDRESS: &str = "127.0.0.1:8080";

/// A request head (first line and headers) longer than this is not read further and gets 404.
const HEAD_LIMIT: usize = 64 * 1024;

/// After an answer, what the other side still sends is read and dropped for at most this long,
/// so that closing does not cut the answer short.
const DRAIN_TIME: Duration = Duration::from_secs(1);
const DRAIN_LIMIT: usize = 64 * 1024;

/// How many characters of an unanswered request the line shows (section 5).
const LINE_START: usize = 80;

/// Where the one line of each connection goes. The program prints it to standard output; tests
/// keep it.
pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

/// The English web set of this repository, found whatever folder the program is started from.
pub fn default_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("web_en")
}

/// The content type of a file name, by its extension in any letter case (section 3).
pub fn content_type(name: &str) -> &'static str {
    let file = name.rsplit('/').next().unwrap_or(name);
    let ext = match file.rfind('.') {
        Some(dot) => file[dot + 1..].to_ascii_lowercase(),
        None => String::new(),
    };
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        "json" => "application/json",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "svg" => "image/svg+xml",
        "mp4" => "video/mp4",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "otf" => "font/otf",
        _ => "application/octet-stream",
    }
}

/// The path, relative to the served folder, that an address means, or `None` when the address
/// is refused (section 2). No percent decoding.
pub fn map_path(target: &str) -> Option<String> {
    let cut = match target.find(['?', '#']) {
        Some(at) => &target[..at],
        None => target,
    };
    let cut = if cut.is_empty() { "/" } else { cut };
    let mut rel = cut.strip_prefix('/')?.to_string();
    if rel.is_empty() || rel.ends_with('/') {
        rel.push_str("index.html");
    }
    for part in rel.split('/') {
        if part.is_empty() || part.starts_with('.') || part.contains(['\\', '%', ':']) {
            return None;
        }
    }
    Some(rel)
}

/// The file in `root` that an address means, if the address is not refused and that file
/// exists. A folder is not a file.
pub fn resolve(root: &Path, target: &str) -> Option<PathBuf> {
    let rel = map_path(target)?;
    let path = rel.split('/').fold(root.to_path_buf(), |path, part| path.join(part));
    path.is_file().then_some(path)
}

/// What a range header asks of a file of `len` bytes (section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Range {
    /// 200, the whole file.
    Whole,
    /// 206, the bytes from the first to the last, both included.
    Part(u64, u64),
    /// 416.
    Unsatisfiable,
}

/// The range table of section 3. `header` is the value of the range header, if there is one.
pub fn parse_range(header: Option<&str>, len: u64) -> Range {
    let Some(value) = header else { return Range::Whole };
    if len == 0 {
        return Range::Whole;
    }
    let Some((unit, spec)) = value.trim().split_once('=') else { return Range::Whole };
    if !unit.trim().eq_ignore_ascii_case("bytes") || spec.contains(',') {
        return Range::Whole;
    }
    let number = |text: &str| {
        if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
            text.parse::<u64>().ok()
        } else {
            None
        }
    };
    let Some((first, last)) = spec.trim().split_once('-') else { return Range::Unsatisfiable };
    if first.is_empty() {
        return match number(last) {
            Some(n) if n > 0 => Range::Part(len.saturating_sub(n), len - 1),
            _ => Range::Unsatisfiable,
        };
    }
    let Some(a) = number(first) else { return Range::Unsatisfiable };
    if a >= len {
        return Range::Unsatisfiable;
    }
    if last.is_empty() {
        return Range::Part(a, len - 1);
    }
    match number(last) {
        Some(b) if b >= a => Range::Part(a, b.min(len - 1)),
        _ => Range::Unsatisfiable,
    }
}

/// Text that goes into a line of the window: anything outside printable ASCII becomes `?`.
pub fn printable(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| if (0x20..=0x7e).contains(&b) { b as char } else { '?' }).collect()
}

/// How the reading of a request head ended.
enum Head {
    /// The empty line came; the head without it.
    Whole(Vec<u8>),
    /// The other side ended the connection first.
    Closed(Vec<u8>),
    /// No new byte within the wait limit.
    Waited(Vec<u8>),
    /// Longer than the head limit without the empty line.
    TooLong(Vec<u8>),
}

fn head_end(buf: &[u8]) -> Option<usize> {
    let crlf = buf.windows(4).position(|w| w == b"\r\n\r\n");
    let lf = buf.windows(2).position(|w| w == b"\n\n");
    match (crlf, lf) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

fn read_head(stream: &mut TcpStream, wait: Duration) -> Head {
    if stream.set_read_timeout(Some(wait)).is_err() {
        return Head::Closed(Vec::new());
    }
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        if let Some(end) = head_end(&buf) {
            buf.truncate(end);
            return Head::Whole(buf);
        }
        if buf.len() > HEAD_LIMIT {
            return Head::TooLong(buf);
        }
        match stream.read(&mut chunk) {
            Ok(0) => return Head::Closed(buf),
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Head::Waited(buf)
            }
            Err(_) => return Head::Closed(buf),
        }
    }
}

/// The method, the address as asked and the value of the range header of a request head.
fn parse_head(head: &[u8]) -> (String, String, Option<String>) {
    let text = String::from_utf8_lossy(head);
    let mut lines = text.split('\n').map(|line| line.trim_end_matches('\r'));
    let mut first = lines.next().unwrap_or("").split(' ').filter(|part| !part.is_empty());
    let method = first.next().unwrap_or("").to_string();
    let target = first.next().unwrap_or("").to_string();
    let range = lines.find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim().eq_ignore_ascii_case("range").then(|| value.trim().to_string())
    });
    (method, target, range)
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        206 => "Partial Content",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Range Not Satisfiable",
    }
}

fn write_head(out: &mut impl Write, status: u16, ctype: &str, len: u64, extra: Option<&str>) -> io::Result<()> {
    write!(out, "HTTP/1.1 {status} {}\r\n", reason(status))?;
    write!(out, "Content-Type: {ctype}\r\nContent-Length: {len}\r\n")?;
    write!(out, "Accept-Ranges: bytes\r\nConnection: close\r\n")?;
    if let Some(extra) = extra {
        write!(out, "{extra}\r\n")?;
    }
    write!(out, "\r\n")
}

/// An answer with an empty body: 404, 405 or 416.
fn send_empty(stream: &TcpStream, status: u16, extra: Option<&str>) {
    let mut out = BufWriter::new(stream);
    let _ = write_head(&mut out, status, "text/plain; charset=utf-8", 0, extra);
    let _ = out.flush();
}

/// Answers one whole request and gives its status.
fn answer(stream: &TcpStream, root: &Path, method: &str, target: &str, range: Option<&str>) -> u16 {
    if method != "GET" && method != "HEAD" {
        send_empty(stream, 405, Some("Allow: GET, HEAD"));
        return 405;
    }
    let opened = resolve(root, target).and_then(|path| {
        let file = File::open(&path).ok()?;
        let meta = file.metadata().ok()?;
        meta.is_file().then(|| (path, file, meta.len()))
    });
    let Some((path, mut file, len)) = opened else {
        send_empty(stream, 404, None);
        return 404;
    };
    let ctype = content_type(&path.to_string_lossy());
    let range = if method == "GET" { parse_range(range, len) } else { Range::Whole };
    let (status, first, count, extra) = match range {
        Range::Unsatisfiable => {
            send_empty(stream, 416, Some(&format!("Content-Range: bytes */{len}")));
            return 416;
        }
        Range::Whole => (200, 0, len, None),
        Range::Part(a, b) => (206, a, b - a + 1, Some(format!("Content-Range: bytes {a}-{b}/{len}"))),
    };
    let mut out = BufWriter::with_capacity(64 * 1024, stream);
    if write_head(&mut out, status, ctype, count, extra.as_deref()).is_ok() && method == "GET" {
        if first > 0 && file.seek(SeekFrom::Start(first)).is_err() {
            return status;
        }
        let _ = io::copy(&mut (&mut file).take(count), &mut out);
    }
    let _ = out.flush();
    status
}

/// After an answer: end the sending side, then read and drop what the other side still sends
/// for a short time, so the answer is not cut short by closing.
fn finish(stream: &mut TcpStream) {
    let _ = stream.shutdown(Shutdown::Write);
    let _ = stream.set_read_timeout(Some(DRAIN_TIME));
    let mut chunk = [0u8; 4096];
    let mut dropped = 0;
    while dropped < DRAIN_LIMIT {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => dropped += n,
        }
    }
}

fn unanswered(word: &str, got: &[u8]) -> String {
    if got.is_empty() {
        format!("--- {word}")
    } else {
        format!("--- {word} {}", printable(&got[..got.len().min(LINE_START)]))
    }
}

/// Serves one connection: one request, one answer or none, and exactly one line.
fn handle(mut stream: TcpStream, root: &Path, wait: Duration, log: &Log) {
    let line = match read_head(&mut stream, wait) {
        Head::Whole(head) => {
            let (method, target, range) = parse_head(&head);
            let status = answer(&stream, root, &method, &target, range.as_deref());
            format!("{status} {} {}", printable(method.as_bytes()), printable(target.as_bytes()))
        }
        Head::TooLong(head) => {
            let (method, target, _) = parse_head(&head);
            send_empty(&stream, 404, None);
            format!("404 {} {}", printable(method.as_bytes()), printable(target.as_bytes()))
        }
        Head::Closed(got) => {
            log(&unanswered("closed", &got));
            return;
        }
        Head::Waited(got) => {
            log(&unanswered("waited", &got));
            return;
        }
    };
    log(&line);
    finish(&mut stream);
}

/// Takes in connections for ever and serves each one in its own thread.
pub fn serve(listener: TcpListener, root: PathBuf, wait: Duration, log: Log) -> ! {
    let root = Arc::new(root);
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                let (root, log) = (Arc::clone(&root), Arc::clone(&log));
                let _ = thread::Builder::new().spawn(move || handle(stream, &root, wait, &log));
            }
            Err(_) => thread::sleep(ACCEPT_PAUSE),
        }
    }
}

/// Listens on `address` and serves `root` in a thread of its own; gives the address listened on.
/// For tests, which may give a shorter wait limit.
pub fn start(address: &str, root: PathBuf, wait: Duration, log: Log) -> io::Result<SocketAddr> {
    let listener = TcpListener::bind(address)?;
    let local = listener.local_addr()?;
    thread::Builder::new().spawn(move || serve(listener, root, wait, log))?;
    Ok(local)
}
