//! G18 acceptance check 8 (docs/spec/G18_captures.md, section 5): the booth server with the clips
//! of G18 in both web sets. Each clip is sent whole with the type `video/mp4`, and asked in ranges
//! as browsers ask for clips: the first request from byte 0 on, a part in the middle and the end,
//! each a 206 with the exact bytes. The posters and covers are sent as `image/jpeg`. Every server
//! here listens on 127.0.0.1 on a free port.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use booth_serve::{start, Log, WAIT_LIMIT};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn server(root: PathBuf) -> SocketAddr {
    let log: Log = Arc::new(|_: &str| {});
    start("127.0.0.1:0", root, WAIT_LIMIT, log).unwrap()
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
}

/// A GET on a new connection, with extra header lines, and the whole answer.
fn get(addr: SocketAddr, path: &str, extra: &[String]) -> Answer {
    let mut raw = format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: keep-alive\r\n");
    for line in extra {
        raw.push_str(line);
        raw.push_str("\r\n");
    }
    raw.push_str("\r\n");
    let mut stream = TcpStream::connect(addr).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    stream.write_all(raw.as_bytes()).unwrap();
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

#[test]
fn check8_clips_whole_and_in_ranges_and_pictures_in_both_sets() {
    for set in ["web", "web_en"] {
        let root = repo().join(set);
        let addr = server(root.clone());
        for (game, folder) in [("gold-keeper", "gold-and-gone"), ("frontline-swap", "frontline-swap")] {
            let path = format!("/demo/{game}.mp4");
            let clip = std::fs::read(root.join(format!("demo/{game}.mp4"))).unwrap();
            let n = clip.len();
            let whole = get(addr, &path, &[]);
            assert_eq!(whole.status, 200, "{set}{path}");
            assert_eq!(whole.header("Content-Type"), Some("video/mp4"), "{set}{path}");
            assert_eq!(whole.header("Accept-Ranges"), Some("bytes"), "{set}{path}");
            assert_eq!(whole.header("Content-Length"), Some(n.to_string().as_str()), "{set}{path}");
            assert!(whole.body == clip, "{set}{path}: every byte");
            // The first request of a browser asks from byte 0 on; then parts and the end.
            for (asked, first, last) in [
                ("bytes=0-".to_string(), 0, n - 1),
                ("bytes=0-1".to_string(), 0, 1),
                (format!("bytes={}-{}", n / 3, n / 3 + 65535), n / 3, n / 3 + 65535),
                (format!("bytes={}-", n - 1000), n - 1000, n - 1),
                ("bytes=-500".to_string(), n - 500, n - 1),
            ] {
                let part = get(addr, &path, &[format!("Range: {asked}")]);
                assert_eq!(part.status, 206, "{set}{path} {asked}");
                assert_eq!(part.header("Content-Type"), Some("video/mp4"), "{set}{path} {asked}");
                assert_eq!(part.header("Content-Range"), Some(format!("bytes {first}-{last}/{n}").as_str()), "{set}{path} {asked}");
                assert_eq!(part.header("Content-Length"), Some((last - first + 1).to_string().as_str()), "{set}{path} {asked}");
                assert!(part.body == clip[first..=last], "{set}{path} {asked}: the exact bytes");
            }
            let past = get(addr, &path, &[format!("Range: bytes={n}-")]);
            assert_eq!(past.status, 416, "{set}{path}: a range past its end");
            assert_eq!(past.header("Content-Range"), Some(format!("bytes */{n}").as_str()));
            for picture in [format!("demo/{game}.jpg"), format!("{folder}/assets/cover.jpg")] {
                let want = std::fs::read(root.join(&picture)).unwrap();
                let got = get(addr, &format!("/{picture}"), &[]);
                assert_eq!(got.status, 200, "{set}/{picture}");
                assert_eq!(got.header("Content-Type"), Some("image/jpeg"), "{set}/{picture}");
                assert!(got.body == want, "{set}/{picture}: every byte");
            }
            println!("check8: {set}{path}: 200 video/mp4 with all {n} bytes; ranges 0-, 0-1, a middle part of 65536 bytes, the last 1000 and -500 each 206 with the exact bytes; past the end 416; poster and cover 200 image/jpeg");
        }
    }
}
