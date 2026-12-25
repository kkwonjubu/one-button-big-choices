//! G15 section 7: the tests of the booth server, part of the normal test run.
//!
//! Files come from the two web set folders as they are in the repository. The tests list the
//! folders themselves and hold no fixed file count. Every server here listens on 127.0.0.1 on a
//! free port.

use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use booth_serve::{content_type, map_path, parse_range, printable, resolve, start, Log, Range, WAIT_LIMIT};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Every file of a folder, as (address path, file path), sorted. Hidden files are left out:
/// the server refuses them.
fn files_under(root: &Path) -> Vec<(String, PathBuf)> {
    fn walk(dir: &Path, rel: &str, out: &mut Vec<(String, PathBuf)>) {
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
                out.push((rel, path));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, "", &mut out);
    out.sort();
    out
}

/// Starts a server on a free port that keeps its lines.
fn server(root: PathBuf, wait: Duration) -> (SocketAddr, Arc<Mutex<Vec<String>>>) {
    let lines = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&lines);
    let log: Log = Arc::new(move |line: &str| kept.lock().unwrap().push(line.to_string()));
    (start("127.0.0.1:0", root, wait, log).unwrap(), lines)
}

struct Answer {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Answer {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }

    /// The headers that every answer to a GET carries (section 3); the length is that of the body.
    fn check_common(&self, what: &str) {
        assert_eq!(self.header("Content-Length"), Some(self.body.len().to_string().as_str()), "{what}: length");
        assert_eq!(self.header("Accept-Ranges"), Some("bytes"), "{what}");
        assert_eq!(self.header("Connection"), Some("close"), "{what}");
        assert!(self.header("Content-Type").is_some(), "{what}: type");
        for name in ["Cache-Control", "Expires", "ETag", "Last-Modified"] {
            assert!(self.header(name).is_none(), "{what}: no caching header {name}");
        }
    }
}

/// Sends `raw` on a new connection and reads the whole answer.
fn send(addr: SocketAddr, raw: &[u8]) -> Answer {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    stream.write_all(raw).unwrap();
    let mut got = Vec::new();
    stream.read_to_end(&mut got).unwrap();
    let end = got.windows(4).position(|w| w == b"\r\n\r\n").expect("a whole answer head");
    let head = String::from_utf8(got[..end].to_vec()).unwrap();
    let mut lines = head.split("\r\n");
    let status = lines.next().unwrap().split(' ').nth(1).unwrap().parse().unwrap();
    let headers = lines
        .map(|l| {
            let (n, v) = l.split_once(':').unwrap();
            (n.trim().to_string(), v.trim().to_string())
        })
        .collect();
    Answer { status, headers, body: got[end + 4..].to_vec() }
}

fn request(addr: SocketAddr, method: &str, path: &str, extra: &[&str]) -> Answer {
    let mut raw = format!("{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: keep-alive\r\n");
    for line in extra {
        raw.push_str(line);
        raw.push_str("\r\n");
    }
    raw.push_str("\r\n");
    send(addr, raw.as_bytes())
}

/// A GET of a whole file: status 200, the right type and length, every byte right.
fn check_file(addr: SocketAddr, path: &str, file: &Path, ctype: &str) {
    let want = std::fs::read(file).unwrap();
    let got = request(addr, "GET", path, &[]);
    assert_eq!(got.status, 200, "{path}");
    got.check_common(path);
    assert_eq!(got.header("Content-Type"), Some(ctype), "{path}");
    assert_eq!(got.header("Content-Length"), Some(want.len().to_string().as_str()), "{path}");
    assert!(got.body == want, "{path}: the bytes differ");
}

/// Waits until the server has printed `count` lines.
fn wait_lines(lines: &Arc<Mutex<Vec<String>>>, count: usize) -> Vec<String> {
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        let now = lines.lock().unwrap().clone();
        if now.len() >= count || Instant::now() > until {
            return now;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn check1_content_types() {
    let table = [
        ("a.html", "text/html; charset=utf-8"),
        ("a.htm", "text/html; charset=utf-8"),
        ("a.js", "text/javascript; charset=utf-8"),
        ("a.css", "text/css; charset=utf-8"),
        ("a.txt", "text/plain; charset=utf-8"),
        ("a.json", "application/json"),
        ("a.wasm", "application/wasm"),
        ("a.png", "image/png"),
        ("a.jpg", "image/jpeg"),
        ("a.jpeg", "image/jpeg"),
        ("a.svg", "image/svg+xml"),
        ("a.mp4", "video/mp4"),
        ("a.wav", "audio/wav"),
        ("a.ogg", "audio/ogg"),
        ("a.otf", "font/otf"),
        ("dir.x/A.PNG", "image/png"),
        ("a.abc", "application/octet-stream"),
        ("dir.png/README", "application/octet-stream"),
    ];
    for (name, want) in table {
        assert_eq!(content_type(name), want, "{name}");
    }
    println!("check1: {} names, every row of the table, one upper-case extension, one unknown, one without", table.len());
}

#[test]
fn check2_paths() {
    for refused in ["/../README.md", "/.git/HEAD", "/a//b.png", "/a%2e%2e/b", "/a\\b", "/..\\x", "/C:/Windows/win.ini"] {
        assert_eq!(map_path(refused), None, "{refused} is refused");
    }
    assert_eq!(map_path("/").as_deref(), Some("index.html"));
    assert_eq!(map_path("/gold-and-gone/").as_deref(), Some("gold-and-gone/index.html"));
    assert_eq!(map_path("/board.html?t=1#x").as_deref(), Some("board.html"));
    assert_eq!(map_path("/gold-and-gone/?t=1#x").as_deref(), Some("gold-and-gone/index.html"));

    // On the English set: a refused path and a missing file give the same answer, and a folder
    // name without the last slash is not a file.
    let web_en = repo().join("web_en");
    assert_eq!(resolve(&web_en, "/"), Some(web_en.join("index.html")));
    assert_eq!(resolve(&web_en, "/gold-and-gone/"), Some(web_en.join("gold-and-gone").join("index.html")));
    assert_eq!(resolve(&web_en, "/board.html?t=1#x"), Some(web_en.join("board.html")));
    assert_eq!(resolve(&web_en, "/gold-and-gone"), None);
    assert_eq!(resolve(&web_en, "/../README.md"), None);
    let (addr, _) = server(web_en, WAIT_LIMIT);
    for path in ["/../README.md", "/.git/HEAD", "/a%2e%2e/b", "/C:/Windows/win.ini", "/gold-and-gone", "/no_such_file.png"] {
        let got = request(addr, "GET", path, &[]);
        assert_eq!((got.status, got.body.len()), (404, 0), "{path}");
        assert_eq!(got.header("Content-Type"), Some("text/plain; charset=utf-8"), "{path}");
        assert_eq!(got.header("Content-Length"), Some("0"), "{path}");
    }
    println!("check2: 7 refused paths, / and /gold-and-gone/ to index.html, the ?t=1#x tail cut, 404 on the socket");
}

#[test]
fn check3_ranges() {
    use Range::{Part, Unsatisfiable, Whole};
    let n = 10;
    let cases: &[(Option<&str>, u64, Range)] = &[
        (None, n, Whole),
        // bytes=a-b, a <= b, a < N: first, last and just-outside values.
        (Some("bytes=0-0"), n, Part(0, 0)),
        (Some("bytes=0-9"), n, Part(0, 9)),
        (Some("bytes=9-9"), n, Part(9, 9)),
        (Some("bytes=3-10"), n, Part(3, 9)),
        (Some("bytes=0-99"), n, Part(0, 9)),
        (Some("bytes=10-10"), n, Unsatisfiable),
        // bytes=a-, a < N.
        (Some("bytes=0-"), n, Part(0, 9)),
        (Some("bytes=9-"), n, Part(9, 9)),
        (Some("bytes=10-"), n, Unsatisfiable),
        // bytes=-n, n > 0.
        (Some("bytes=-1"), n, Part(9, 9)),
        (Some("bytes=-10"), n, Part(0, 9)),
        (Some("bytes=-11"), n, Part(0, 9)),
        (Some("bytes=-0"), n, Unsatisfiable),
        // a >= N, b < a, or not numbers.
        (Some("bytes=11-12"), n, Unsatisfiable),
        (Some("bytes=5-4"), n, Unsatisfiable),
        (Some("bytes=5-5"), n, Part(5, 5)),
        (Some("bytes=x-1"), n, Unsatisfiable),
        (Some("bytes=1-y"), n, Unsatisfiable),
        (Some("bytes=-x"), n, Unsatisfiable),
        (Some("bytes=-"), n, Unsatisfiable),
        (Some("bytes="), n, Unsatisfiable),
        (Some("bytes=+1-2"), n, Unsatisfiable),
        // Several ranges, another unit, an empty file: the whole file.
        (Some("bytes=0-1,3-4"), n, Whole),
        (Some("items=0-1"), n, Whole),
        (Some("bytes=0-1"), 0, Whole),
        (Some("bytes=-0"), 0, Whole),
        (Some("bytes=5-"), 0, Whole),
    ];
    for &(header, len, want) in cases {
        assert_eq!(parse_range(header, len), want, "{header:?} of {len} bytes");
    }
    println!("check3: {} range cases", cases.len());
}

#[test]
fn check4_real_requests_on_the_english_set() {
    let web_en = repo().join("web_en");
    let files = files_under(&web_en);
    let find = |ext: &[&str]| -> (String, PathBuf) {
        files
            .iter()
            .find(|(rel, _)| ext.iter().any(|e| rel.to_ascii_lowercase().ends_with(e)))
            .cloned()
            .unwrap_or_else(|| panic!("a file ending in {ext:?} in web_en"))
    };
    let (addr, _) = server(web_en.clone(), WAIT_LIMIT);
    let html = "text/html; charset=utf-8";
    check_file(addr, "/", &web_en.join("index.html"), html);
    check_file(addr, "/gold-and-gone/", &web_en.join("gold-and-gone/index.html"), html);
    check_file(addr, "/frontline-swap/", &web_en.join("frontline-swap/index.html"), html);
    check_file(addr, "/gold-and-gone/gold_and_gone.wasm", &web_en.join("gold-and-gone/gold_and_gone.wasm"), "application/wasm");
    check_file(addr, "/frontline-swap/frontline_swap.wasm", &web_en.join("frontline-swap/frontline_swap.wasm"), "application/wasm");
    let (picture, picture_file) = find(&[".png"]);
    check_file(addr, &picture, &picture_file, "image/png");
    let (sound, sound_file) = find(&[".ogg", ".wav"]);
    check_file(addr, &sound, &sound_file, if sound.ends_with(".ogg") { "audio/ogg" } else { "audio/wav" });
    let (font, font_file) = find(&[".otf"]);
    check_file(addr, &font, &font_file, "font/otf");
    check_file(addr, "/board.html", &web_en.join("board.html"), html);

    let missing = request(addr, "GET", "/gold-and-gone/no_such_file.wasm", &[]);
    assert_eq!((missing.status, missing.body.len()), (404, 0));
    missing.check_common("404");

    let post = request(addr, "POST", "/index.html", &["Content-Length: 0"]);
    assert_eq!((post.status, post.body.len()), (405, 0));
    assert_eq!(post.header("Allow"), Some("GET, HEAD"));
    assert_eq!(post.header("Content-Type"), Some("text/plain; charset=utf-8"));
    post.check_common("405");

    let wasm = std::fs::read(web_en.join("gold-and-gone/gold_and_gone.wasm")).unwrap();
    let len = wasm.len();
    let part = request(addr, "GET", "/gold-and-gone/gold_and_gone.wasm", &["range: bytes=1000-1999"]);
    assert_eq!(part.status, 206);
    part.check_common("206");
    assert_eq!(part.header("Content-Type"), Some("application/wasm"));
    assert_eq!(part.header("Content-Range"), Some(format!("bytes 1000-1999/{len}").as_str()));
    assert_eq!(part.header("Content-Length"), Some("1000"));
    assert!(part.body == wasm[1000..2000], "the bytes of the range");

    let past = request(addr, "GET", "/gold-and-gone/gold_and_gone.wasm", &[&format!("Range: bytes={len}-")]);
    assert_eq!((past.status, past.body.len()), (416, 0));
    assert_eq!(past.header("Content-Range"), Some(format!("bytes */{len}").as_str()));
    past.check_common("416");

    for extra in [&[][..], &["Range: bytes=0-9"][..]] {
        let head = request(addr, "HEAD", "/gold-and-gone/gold_and_gone.wasm", extra);
        assert_eq!(head.status, 200, "HEAD {extra:?}");
        assert_eq!(head.header("Content-Length"), Some(len.to_string().as_str()), "HEAD {extra:?}");
        assert_eq!(head.header("Content-Type"), Some("application/wasm"));
        assert!(head.header("Content-Range").is_none());
        assert_eq!(head.header("Accept-Ranges"), Some("bytes"));
        assert_eq!(head.header("Connection"), Some("close"));
        assert!(head.body.is_empty(), "HEAD has no body");
    }
    println!("check4: 9 files right ({picture}, {sound}, {font} among them); 404, 405, 206, 416 and two HEAD answers right");
}

#[test]
fn check5_empty_file_with_a_range() {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("booth-serve-empty-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("empty.txt"), b"").unwrap();
    let (addr, _) = server(dir.clone(), WAIT_LIMIT);
    let got = request(addr, "GET", "/empty.txt", &["Range: bytes=0-0"]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(got.status, 200);
    assert_eq!(got.header("Content-Length"), Some("0"));
    assert!(got.header("Content-Range").is_none());
    assert!(got.body.is_empty());
    got.check_common("empty");
    println!("check5: an empty file asked with a range: 200, length 0");
}

#[test]
fn check6_the_korean_set_with_three_clients() {
    let web = repo().join("web");
    let (addr, _) = server(web.clone(), WAIT_LIMIT);
    for path in ["/", "/gold-and-gone/", "/frontline-swap/"] {
        let got = request(addr, "GET", path, &[]);
        assert_eq!(got.status, 200, "{path}");
        assert_eq!(got.header("Content-Type"), Some("text/html; charset=utf-8"));
    }
    let files = Arc::new(files_under(&web));
    let clients: Vec<_> = (0..3)
        .map(|_| {
            let files = Arc::clone(&files);
            thread::spawn(move || {
                for (path, file) in files.iter() {
                    let want = std::fs::read(file).unwrap();
                    let got = request(addr, "GET", path, &[]);
                    assert_eq!(got.status, 200, "{path}");
                    assert_eq!(got.header("Content-Length"), Some(want.len().to_string().as_str()), "{path}");
                    assert!(got.body == want, "{path}: the bytes differ");
                }
                files.len()
            })
        })
        .collect();
    let counts: Vec<usize> = clients.into_iter().map(|c| c.join().unwrap()).collect();
    println!("check6: the three pages 200; three clients at once, each got {:?} files, every byte right", counts);
}

#[test]
fn check7_one_line_for_each_connection() {
    let wait = Duration::from_secs(2);
    let (addr, lines) = server(repo().join("web_en"), wait);

    // A connection closed without a byte.
    drop(TcpStream::connect(addr).unwrap());
    assert_eq!(wait_lines(&lines, 1), ["--- closed"]);

    // Half a first line, then nothing; while it waits, another client gets its 200.
    let started = Instant::now();
    let mut half = TcpStream::connect(addr).unwrap();
    half.write_all(b"GET /index.ht").unwrap();
    let other = request(addr, "GET", "/", &[]);
    assert_eq!(other.status, 200);
    let now = wait_lines(&lines, 3);
    let waited_after = started.elapsed();
    assert_eq!(now[1..], ["200 GET /", "--- waited GET /index.ht"]);
    assert!(waited_after >= wait - Duration::from_millis(50), "waited only {waited_after:?}");
    let mut rest = Vec::new();
    half.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    assert_eq!(half.read_to_end(&mut rest).map(|_| rest.len()).unwrap_or(0), 0, "no answer to half a request");

    // A whole first line and one header, then the sending side ends before the empty line.
    let mut cut = TcpStream::connect(addr).unwrap();
    cut.write_all(b"GET /index.html HTTP/1.1\r\nHost: 127.0.0.1\r\n").unwrap();
    cut.shutdown(Shutdown::Write).unwrap();
    cut.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut back = Vec::new();
    let _ = cut.read_to_end(&mut back);
    assert!(back.is_empty(), "no byte back");
    let now = wait_lines(&lines, 4);
    let sent = printable(b"GET /index.html HTTP/1.1\r\nHost: 127.0.0.1\r\n");
    assert_eq!(now[3], format!("--- closed {sent}"));

    // A normal request.
    assert_eq!(request(addr, "GET", "/board.html", &[]).status, 200);
    let now = wait_lines(&lines, 5);
    assert_eq!(now[4], "200 GET /board.html");

    thread::sleep(Duration::from_millis(300));
    let all = lines.lock().unwrap().clone();
    assert_eq!(all.len(), 5, "one line for each connection, nothing else: {all:?}");
    println!("check7: {all:?}; the waited line after {:.2} s", waited_after.as_secs_f64());
}
