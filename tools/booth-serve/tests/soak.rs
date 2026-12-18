//! G15 section 8: the booth soak. Asked for by name, not part of the normal test run:
//!
//! `cargo test --release --offline --locked -p booth-serve --test soak`
//!
//! It starts the release program twice on free ports of 127.0.0.1, for the English and the Korean
//! set. Three clients stand for three phones, two on the English set and one on the Korean set.
//! Every 20 s each client starts a pass over every file of its set, a new connection for each,
//! asking to keep the connection open as Chrome does; 30 passes. Each answer is compared byte for
//! byte with the file in the repository and timed from the start of connecting to the last byte.
//! Every 60 s the soak notes the resident memory of both programs. It ends with one summary line
//! for each client and each program, and fails if any row of the table of section 8 is missed.
//!
//! A memory reading that cannot be used (`ps` cannot start or ends with an error, or what it gives
//! is not a number) is never taken as 0: the soak goes on to its end and then fails, and the line
//! of that program gives the reason. `tests/soak_memory.rs` takes in this file as a module and
//! tests that part in the normal test run, without the ten-minute soak.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const PASSES: u32 = 30;
const EVERY: Duration = Duration::from_secs(20);
const MEMORY_EVERY: Duration = Duration::from_secs(60);
const LENGTH: Duration = Duration::from_secs(600);
const NO_ANSWER: Duration = Duration::from_secs(10);
const SLOW_REQUEST: Duration = Duration::from_secs(1);
const SLOW_PASS: Duration = Duration::from_secs(5);
const MEMORY_END_KB: u64 = 32 * 1024;
const MEMORY_GROWTH_KB: u64 = 2 * 1024;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Every file of a set, as (address path, bytes), sorted; hidden files left out.
fn set_files(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(dir: &Path, rel: &str, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let path = entry.path();
            let rel = format!("{rel}/{name}");
            if path.is_dir() {
                walk(&path, &rel, out);
            } else {
                out.push((rel, std::fs::read(&path).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, "", &mut out);
    out.sort();
    out
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

/// One program under the soak: the child, and the lines of its window.
struct Program {
    name: &'static str,
    child: Child,
    addr: SocketAddr,
    lines: mpsc::Receiver<(bool, String)>,
}

fn start_program(exe: &str, name: &'static str, folder: &Path) -> Program {
    let addr: SocketAddr = format!("127.0.0.1:{}", free_port()).parse().unwrap();
    let mut child = Command::new(exe)
        .arg(addr.to_string())
        .arg(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start booth-serve");
    let (tx, rx) = mpsc::channel();
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    let tx_err = tx.clone();
    thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            let _ = tx.send((true, line));
        }
    });
    thread::spawn(move || {
        for line in BufReader::new(err).lines().map_while(Result::ok) {
            let _ = tx_err.send((false, line));
        }
    });
    let (is_out, first) = rx.recv_timeout(Duration::from_secs(10)).expect("a start line within 10 s");
    assert!(is_out && first.starts_with("Serving ") && first.ends_with(&format!("http://{addr}/")), "start line of {name}: {first}");
    Program { name, child, addr, lines: rx }
}

/// Resident memory of a process in KB, read with `ps`; the reason when the reading cannot be used.
pub(crate) fn resident_kb(pid: u32) -> Result<u64, String> {
    match Command::new("ps").args(["-o", "rss=", "-p", &pid.to_string()]).output() {
        Ok(out) => memory_reading(out.status.success(), &out.stdout),
        Err(e) => Err(format!("ps could not be started: {e}")),
    }
}

/// What `ps` gave for one process, as a whole number of KB. When `ps` ended with an error, or what
/// it gave is not a whole number, the reading cannot be used: the reason, never 0.
pub(crate) fn memory_reading(ps_ok: bool, stdout: &[u8]) -> Result<u64, String> {
    let text = String::from_utf8_lossy(stdout);
    let text = text.trim();
    if !ps_ok {
        return Err(format!("ps ended with an error (it gave {text:?})"));
    }
    text.parse().map_err(|_| format!("ps gave {text:?}, not a number"))
}

/// The memory at minute 5 and at the end, from the readings of one program, one for each minute
/// from minute 1 to the end. The first reading that cannot be used fails the soak with its reason.
pub(crate) fn memory_at_5_and_end(readings: &[Result<u64, String>]) -> Result<(u64, u64), String> {
    for (i, reading) in readings.iter().enumerate() {
        if let Err(reason) = reading {
            return Err(format!("the memory reading of minute {} cannot be used: {reason}", i + 1));
        }
    }
    match (readings.get(4), readings.last()) {
        (Some(Ok(at_5)), Some(Ok(end))) => Ok((*at_5, *end)),
        _ => Err(format!("{} memory readings, fewer than 5", readings.len())),
    }
}

/// One reading as the minute lines show it.
fn shown(reading: &Result<u64, String>) -> String {
    match reading {
        Ok(kb) => mb(*kb),
        Err(reason) => format!("not read ({reason})"),
    }
}

#[derive(Default)]
struct ClientResult {
    passes: u32,
    requests: u64,
    wrong: u64,
    no_answer: u64,
    slow: u64,
    slow_passes: u64,
    largest: Duration,
    largest_pass: Duration,
}

enum Outcome {
    Right,
    Wrong,
    NoAnswer,
}

/// One request on a new connection, as Chrome asks it; the answer checked against the file.
fn fetch(addr: SocketAddr, path: &str, want: &[u8]) -> (Outcome, Duration) {
    let started = Instant::now();
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, NO_ANSWER) else {
        return (Outcome::NoAnswer, started.elapsed());
    };
    let _ = stream.set_read_timeout(Some(NO_ANSWER));
    let ask = format!(
        "GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: keep-alive\r\nUser-Agent: booth-soak\r\nAccept: */*\r\nAccept-Encoding: gzip, deflate, br\r\n\r\n"
    );
    if stream.write_all(ask.as_bytes()).is_err() {
        return (Outcome::NoAnswer, started.elapsed());
    }
    let mut got = Vec::with_capacity(want.len() + 512);
    let read = stream.read_to_end(&mut got);
    let took = started.elapsed();
    if read.is_err() || took > NO_ANSWER {
        return (Outcome::NoAnswer, took);
    }
    let Some(end) = got.windows(4).position(|w| w == b"\r\n\r\n") else { return (Outcome::Wrong, took) };
    let head = String::from_utf8_lossy(&got[..end]).to_string();
    let body = &got[end + 4..];
    let status_ok = head.starts_with("HTTP/1.1 200 ");
    let length_ok = head
        .split("\r\n")
        .filter_map(|l| l.split_once(':'))
        .any(|(n, v)| n.eq_ignore_ascii_case("content-length") && v.trim() == want.len().to_string());
    if status_ok && length_ok && body == want {
        (Outcome::Right, took)
    } else {
        (Outcome::Wrong, took)
    }
}

fn client(addr: SocketAddr, files: Arc<Vec<(String, Vec<u8>)>>, start: Instant) -> ClientResult {
    let mut result = ClientResult::default();
    for pass in 0..PASSES {
        let at = start + EVERY * pass;
        if let Some(wait) = at.checked_duration_since(Instant::now()) {
            thread::sleep(wait);
        }
        let pass_started = Instant::now();
        for (path, want) in files.iter() {
            let (outcome, took) = fetch(addr, path, want);
            result.requests += 1;
            match outcome {
                Outcome::Right => {}
                Outcome::Wrong => result.wrong += 1,
                Outcome::NoAnswer => result.no_answer += 1,
            }
            if took > SLOW_REQUEST {
                result.slow += 1;
            }
            result.largest = result.largest.max(took);
        }
        let pass_took = pass_started.elapsed();
        if pass_took > SLOW_PASS {
            result.slow_passes += 1;
        }
        result.largest_pass = result.largest_pass.max(pass_took);
        result.passes += 1;
    }
    result
}

fn mb(kb: u64) -> String {
    format!("{:.1} MB", kb as f64 / 1024.0)
}

fn main() {
    let exe = env!("CARGO_BIN_EXE_booth-serve");
    let release = Path::new(exe).parent().and_then(|p| p.file_name()).is_some_and(|n| n == "release");
    if !release {
        eprintln!("soak: run it on the release build: cargo test --release --offline --locked -p booth-serve --test soak");
        std::process::exit(1);
    }
    let english = Arc::new(set_files(&repo().join("web_en")));
    let korean = Arc::new(set_files(&repo().join("web")));
    let expected = u64::from(PASSES) * (2 * english.len() as u64 + korean.len() as u64);
    println!(
        "soak: {} files in the English set, {} in the Korean set, {PASSES} passes every {} s: {expected} requests",
        english.len(),
        korean.len(),
        EVERY.as_secs()
    );

    let mut programs = [
        start_program(exe, "English set", &repo().join("web_en")),
        start_program(exe, "Korean set", &repo().join("web")),
    ];
    let start = Instant::now();
    let clients: Vec<_> = [("1", 0usize, Arc::clone(&english)), ("2", 0, Arc::clone(&english)), ("3", 1, Arc::clone(&korean))]
        .into_iter()
        .map(|(name, program, files)| {
            let addr = programs[program].addr;
            let set = programs[program].name;
            let handle = thread::spawn(move || client(addr, files, start));
            (name, set, handle)
        })
        .collect();

    // Memory every 60 s; minute 10 is taken once all clients are done.
    let pids: Vec<u32> = programs.iter().map(|p| p.child.id()).collect();
    let mut memory: Vec<Vec<Result<u64, String>>> = vec![Vec::new(); programs.len()];
    let minutes = (LENGTH.as_secs() / MEMORY_EVERY.as_secs()) as u32;
    for minute in 1..minutes {
        if let Some(wait) = (start + MEMORY_EVERY * minute).checked_duration_since(Instant::now()) {
            thread::sleep(wait);
        }
        for (i, pid) in pids.iter().enumerate() {
            memory[i].push(resident_kb(*pid));
        }
        println!("soak: minute {minute}: memory {}", memory.iter().map(|m| shown(m.last().unwrap())).collect::<Vec<_>>().join(", "));
    }
    let results: Vec<_> = clients.into_iter().map(|(name, set, h)| (name, set, h.join().unwrap())).collect();
    if let Some(wait) = (start + LENGTH).checked_duration_since(Instant::now()) {
        thread::sleep(wait);
    }
    for (i, pid) in pids.iter().enumerate() {
        memory[i].push(resident_kb(*pid));
    }
    println!("soak: minute {minutes} (end): memory {}", memory.iter().map(|m| shown(m.last().unwrap())).collect::<Vec<_>>().join(", "));

    // The lines of both windows, then end both programs by their own process id.
    thread::sleep(Duration::from_secs(1));
    let mut window_lines = Vec::new();
    for program in programs.iter_mut() {
        let _ = program.child.kill();
        let _ = program.child.wait();
        let (mut ok, mut other, mut first_other) = (0u64, 0u64, None);
        while let Ok((is_out, line)) = program.lines.recv_timeout(Duration::from_secs(2)) {
            if is_out && line.starts_with("200 GET ") {
                ok += 1;
            } else {
                other += 1;
                first_other.get_or_insert(line);
            }
        }
        window_lines.push((ok, other, first_other));
    }

    let mut pass = true;
    let mut largest = Duration::ZERO;
    for (name, set, r) in &results {
        largest = largest.max(r.largest);
        println!(
            "soak client {name} ({set}): passes {}, requests {}, wrong {}, no answer within 10 s {}, slower than 1 s {}, passes slower than 5 s {}, largest request {:.1} ms, largest pass {:.0} ms",
            r.passes,
            r.requests,
            r.wrong,
            r.no_answer,
            r.slow,
            r.slow_passes,
            r.largest.as_secs_f64() * 1000.0,
            r.largest_pass.as_secs_f64() * 1000.0
        );
        pass &= r.passes == PASSES && r.wrong == 0 && r.no_answer == 0 && r.slow == 0 && r.slow_passes == 0;
    }
    let requests: u64 = results.iter().map(|(_, _, r)| r.requests).sum();
    let mut ok_lines = 0;
    for (i, program) in programs.iter().enumerate() {
        let (ok, other, first_other) = &window_lines[i];
        let first = first_other.as_ref().map(|l| format!(" (first: {l})")).unwrap_or_default();
        ok_lines += ok;
        pass &= *other == 0;
        match memory_at_5_and_end(&memory[i]) {
            Ok((at_5, end)) => {
                let growth = end.saturating_sub(at_5);
                println!(
                    "soak program {}: 200 lines {ok}, other lines {other}{first}, memory at minute 5 {} ({at_5} KB), at the end {} ({end} KB), growth {} KB",
                    program.name,
                    mb(at_5),
                    mb(end),
                    end as i64 - at_5 as i64
                );
                pass &= end <= MEMORY_END_KB && growth <= MEMORY_GROWTH_KB;
            }
            Err(reason) => {
                println!("soak program {}: 200 lines {ok}, other lines {other}{first}, memory FAIL: {reason}", program.name);
                pass = false;
            }
        }
    }
    pass &= requests == expected && ok_lines == requests;
    println!(
        "soak: {}: requests {requests} of {expected}, 200 lines {ok_lines}, largest request {:.1} ms, {:.0} s",
        if pass { "pass" } else { "FAIL" },
        largest.as_secs_f64() * 1000.0,
        start.elapsed().as_secs_f64()
    );
    std::process::exit(if pass { 0 } else { 1 });
}
