//! G18 acceptance checks 4 and 5 (docs/spec/G18_captures.md, section 5) for the captures of both
//! games: the form of the 12 files under `materials/captures/` (the table of section 1), their
//! rows in `materials/licenses/provenance.tsv`, and their copies in the two web sets.
//!
//! The files are read with the standard library only: the boxes of each `.mp4` file and the
//! markers of each `.jpg` file.

use std::path::PathBuf;

/// The two languages, each a folder under `materials/captures/`, with its web set.
const LANGUAGES: [(&str, &str); 2] = [("ko", "web"), ("en", "web_en")];

/// The two games, with the number of frames of their clips: Gold Keeper a part of a match, the
/// match clocks 288 up to 504 of the match of the cover, every second clock one frame
/// (docs/spec/G32_gold_keeper_clip_from_a_match.md), and Frontline Swap a part of a match too,
/// the match clocks 1366 up to 1506 of the match of the cover, every second clock one frame
/// (docs/spec/G36_frontline_swap_clip_and_outside_words.md, F1 and section 3).
const GAMES: [(&str, u32); 2] = [("gold-keeper", 108), ("frontline-swap", 70)];

/// Section 1: the size of a clip and of a picture, and the sizes in bytes at most (1 KB is taken
/// as 1000 bytes, the smaller reading).
const CLIP_SIZE: (u32, u32) = (960, 540);
const COVER_SIZE: (u32, u32) = (1280, 720);
const FRAMES_PER_SECOND: u32 = 30;
const CLIP_MAX_BYTES: usize = 600 * 1000;
const PICTURE_MAX_BYTES: usize = 200 * 1000;

fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

fn bytes(path: &str) -> Vec<u8> {
    std::fs::read(repo(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn be16(d: &[u8], at: usize) -> u32 {
    u32::from(u16::from_be_bytes([d[at], d[at + 1]]))
}

fn be32(d: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([d[at], d[at + 1], d[at + 2], d[at + 3]])
}

fn be64(d: &[u8], at: usize) -> u64 {
    u64::from_be_bytes(d[at..at + 8].try_into().unwrap())
}

// ---------------------------------------------------------------------------------------------
// MP4 boxes

/// One box: its four-letter kind and where its contents start and end in the file.
#[derive(Debug, Clone, Copy)]
struct Mp4Box {
    kind: [u8; 4],
    body: usize,
    end: usize,
}

/// The boxes that follow each other from `from` to `to`.
fn boxes(d: &[u8], from: usize, to: usize) -> Vec<Mp4Box> {
    let mut out = Vec::new();
    let mut at = from;
    while at + 8 <= to {
        let size = be32(d, at) as usize;
        let kind: [u8; 4] = d[at + 4..at + 8].try_into().unwrap();
        let (body, end) = match size {
            0 => (at + 8, to),
            1 => (at + 16, at + be64(d, at + 8) as usize),
            n => (at + 8, at + n),
        };
        assert!(end > at && end <= to && body <= end, "a box {:?} at {at} that does not fit", String::from_utf8_lossy(&kind));
        out.push(Mp4Box { kind, body, end });
        at = end;
    }
    assert_eq!(at, to, "the boxes fill their parent");
    out
}

/// The one child of `parent` of a kind.
fn child(d: &[u8], parent: Mp4Box, kind: &[u8; 4]) -> Mp4Box {
    let found: Vec<Mp4Box> = boxes(d, parent.body, parent.end).into_iter().filter(|b| &b.kind == kind).collect();
    assert_eq!(found.len(), 1, "one {} box", String::from_utf8_lossy(kind));
    found[0]
}

/// The kinds of all boxes inside `parent`, at every depth, as text. Boxes whose contents are no
/// boxes are not opened; `meta` is a full box (4 bytes of version and flags before its children).
fn all_kinds(d: &[u8], parent: Mp4Box, out: &mut Vec<String>) {
    let start = if &parent.kind == b"meta" { parent.body + 4 } else { parent.body };
    for b in boxes(d, start, parent.end) {
        out.push(String::from_utf8_lossy(&b.kind).into_owned());
        if [b"moov", b"trak", b"mdia", b"minf", b"stbl", b"udta", b"meta", b"ilst", b"edts", b"dinf"].contains(&&b.kind) {
            all_kinds(d, b, out);
        }
    }
}

/// Reads exp-Golomb numbers from the payload of a NAL unit (emulation bytes taken out).
struct Bits {
    data: Vec<u8>,
    at: usize,
}

impl Bits {
    fn new(nal: &[u8]) -> Self {
        let mut data = Vec::new();
        let mut zeros = 0;
        for &b in nal {
            if zeros >= 2 && b == 3 {
                zeros = 0;
                continue;
            }
            zeros = if b == 0 { zeros + 1 } else { 0 };
            data.push(b);
        }
        Bits { data, at: 0 }
    }

    fn bit(&mut self) -> u32 {
        let b = (self.data[self.at / 8] >> (7 - self.at % 8)) & 1;
        self.at += 1;
        u32::from(b)
    }

    fn ue(&mut self) -> u32 {
        let mut zeros = 0;
        while self.bit() == 0 {
            zeros += 1;
        }
        let mut v = 0;
        for _ in 0..zeros {
            v = (v << 1) | self.bit();
        }
        (1 << zeros) - 1 + v
    }
}

/// What the form test reads from a clip.
#[derive(Debug)]
struct Clip {
    width: u32,
    height: u32,
    frames: u32,
    timescale: u32,
    frame_ticks: u32,
    profile: u32,
    chroma_format: u32,
    bit_depth: (u32, u32),
    tracks: usize,
    handlers: Vec<String>,
    moov_before_mdat: bool,
    meta_kinds: Vec<String>,
    brand: String,
}

fn read_clip(d: &[u8]) -> Clip {
    let top = boxes(d, 0, d.len());
    let kinds: Vec<&[u8; 4]> = top.iter().map(|b| &b.kind).collect();
    assert_eq!(kinds[0], b"ftyp", "ftyp first");
    let brand = String::from_utf8_lossy(&d[top[0].body..top[0].body + 4]).into_owned();
    let moov_at = kinds.iter().position(|k| *k == b"moov").expect("a moov box");
    let mdat_at = kinds.iter().position(|k| *k == b"mdat").expect("an mdat box");
    let moov = top[moov_at];
    let traks: Vec<Mp4Box> = boxes(d, moov.body, moov.end).into_iter().filter(|b| &b.kind == b"trak").collect();
    let mut handlers = Vec::new();
    for t in &traks {
        let hdlr = child(d, child(d, *t, b"mdia"), b"hdlr");
        handlers.push(String::from_utf8_lossy(&d[hdlr.body + 8..hdlr.body + 12]).into_owned());
    }
    let trak = traks[0];
    let tkhd = child(d, trak, b"tkhd");
    let tkhd_size_at = if d[tkhd.body] == 1 { tkhd.body + 88 } else { tkhd.body + 76 };
    let mdia = child(d, trak, b"mdia");
    let mdhd = child(d, mdia, b"mdhd");
    let timescale = if d[mdhd.body] == 1 { be32(d, mdhd.body + 20) } else { be32(d, mdhd.body + 12) };
    let stbl = child(d, child(d, mdia, b"minf"), b"stbl");
    // The sample entry: H.264 (avc1) with its configuration box (avcC).
    let stsd = child(d, stbl, b"stsd");
    let entries = boxes(d, stsd.body + 8, stsd.end);
    assert_eq!(entries.len(), 1, "one sample entry");
    assert_eq!(&entries[0].kind, b"avc1", "H.264 video");
    let entry = entries[0];
    let (ew, eh) = (be16(d, entry.body + 24), be16(d, entry.body + 26));
    let avcc = boxes(d, entry.body + 78, entry.end).into_iter().find(|b| &b.kind == b"avcC").expect("an avcC box");
    let profile = u32::from(d[avcc.body + 1]);
    assert!(d[avcc.body + 5] & 0x1f >= 1, "a sequence parameter set");
    let sps_len = be16(d, avcc.body + 6) as usize;
    let sps = &d[avcc.body + 8..avcc.body + 8 + sps_len];
    assert_eq!(sps[0] & 0x1f, 7, "a sequence parameter set");
    assert_eq!(u32::from(sps[1]), profile);
    let mut bits = Bits::new(&sps[4..]);
    bits.ue(); // seq_parameter_set_id
    let (chroma_format, bit_depth) = if [100, 110, 122, 244, 44, 83, 86, 118, 128, 138, 139, 134, 135].contains(&profile) {
        let c = bits.ue();
        if c == 3 {
            bits.bit();
        }
        (c, (bits.ue() + 8, bits.ue() + 8))
    } else {
        (1, (8, 8))
    };
    // The time of each frame (stts) and the number of frames (stsz).
    let stts = child(d, stbl, b"stts");
    let mut frames = 0;
    let mut deltas = Vec::new();
    for i in 0..be32(d, stts.body + 4) as usize {
        frames += be32(d, stts.body + 8 + i * 8);
        deltas.push(be32(d, stts.body + 12 + i * 8));
    }
    deltas.dedup();
    assert_eq!(deltas.len(), 1, "every frame takes the same time");
    let stsz = child(d, stbl, b"stsz");
    assert_eq!(be32(d, stsz.body + 8), frames, "stsz and stts give the same number of frames");
    let mut meta_kinds = Vec::new();
    all_kinds(d, moov, &mut meta_kinds);
    let width = be32(d, tkhd_size_at) >> 16;
    let height = be32(d, tkhd_size_at + 4) >> 16;
    assert_eq!((ew, eh), (width, height), "the sample entry and the track have the same size");
    Clip {
        width,
        height,
        frames,
        timescale,
        frame_ticks: deltas[0],
        profile,
        chroma_format,
        bit_depth,
        tracks: traks.len(),
        handlers,
        moov_before_mdat: moov_at < mdat_at,
        meta_kinds,
        brand,
    }
}

// ---------------------------------------------------------------------------------------------
// JPEG markers

/// What the form test reads from a JPEG file.
#[derive(Debug)]
struct Jpeg {
    width: u32,
    height: u32,
    components: u8,
    precision: u8,
    /// The markers before the scan, as two hex digits each.
    markers: Vec<String>,
    ends_right: bool,
}

fn read_jpeg(d: &[u8]) -> Jpeg {
    assert_eq!(&d[..2], [0xff, 0xd8], "a JPEG file starts with SOI");
    let mut at = 2;
    let mut markers = Vec::new();
    let mut size = None;
    loop {
        assert_eq!(d[at], 0xff, "a marker at {at}");
        while d[at] == 0xff {
            at += 1;
        }
        let m = d[at];
        at += 1;
        markers.push(format!("{m:02x}"));
        let len = be16(d, at) as usize;
        if matches!(m, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf) {
            size = Some((be16(d, at + 5), be16(d, at + 3), d[at + 7], d[at + 2]));
        }
        at += len;
        if m == 0xda {
            break;
        }
    }
    let (width, height, components, precision) = size.expect("a frame header (SOF)");
    Jpeg { width, height, components, precision, markers, ends_right: d.ends_with(&[0xff, 0xd9]) }
}

// ---------------------------------------------------------------------------------------------
// The checks

#[test]
fn check4_the_form_of_the_twelve_files() {
    let mut lines = Vec::new();
    for (lang, _) in LANGUAGES {
        for (game, want_frames) in GAMES {
            let clip_path = format!("materials/captures/{lang}/{game}.mp4");
            let d = bytes(&clip_path);
            let c = read_clip(&d);
            assert!(d.len() <= CLIP_MAX_BYTES, "{clip_path}: {} bytes, more than {CLIP_MAX_BYTES}", d.len());
            assert_eq!((c.width, c.height), CLIP_SIZE, "{clip_path}: size");
            assert_eq!(c.timescale % c.frame_ticks, 0, "{clip_path}: whole frames per second");
            assert_eq!(c.timescale / c.frame_ticks, FRAMES_PER_SECOND, "{clip_path}: frames per second");
            assert_eq!(c.frames, want_frames, "{clip_path}: frames");
            assert_eq!(c.chroma_format, 1, "{clip_path}: 4:2:0 (yuv420p)");
            assert_eq!(c.bit_depth, (8, 8), "{clip_path}: 8 bits (yuv420p)");
            assert_eq!(c.tracks, 1, "{clip_path}: one track");
            assert_eq!(c.handlers, ["vide"], "{clip_path}: a video track and no sound track");
            assert!(c.moov_before_mdat, "{clip_path}: the moov box before the media data, so it plays before it is fully loaded");
            // No place, device or user data: of the metadata boxes only the name of the writing tool.
            for k in ["\u{a9}xyz", "loci", "\u{a9}mak", "\u{a9}mod", "\u{a9}day", "\u{a9}ART", "\u{a9}cmt", "\u{a9}nam", "auth", "cprt", "uuid", "XMP_"] {
                assert!(!c.meta_kinds.iter().any(|m| m == k), "{clip_path}: no {k} box");
            }
            let ilst: Vec<&String> = c.meta_kinds.iter().skip_while(|k| *k != "ilst").skip(1).collect();
            assert!(ilst.iter().all(|k| *k == "\u{a9}too" || *k == "data"), "{clip_path}: only the tool name in the metadata list: {ilst:?}");
            lines.push(format!(
                "{clip_path}: {} bytes, mp4 (brand {}), H.264 profile {}, {} x {}, {} frames at {}/{} s = {} fps ({:.1} s), 4:2:0 8 bit, 1 track ({}), moov before mdat, boxes in moov: {}",
                d.len(),
                c.brand,
                c.profile,
                c.width,
                c.height,
                c.frames,
                c.frame_ticks,
                c.timescale,
                c.timescale / c.frame_ticks,
                f64::from(c.frames) / f64::from(FRAMES_PER_SECOND),
                c.handlers[0],
                c.meta_kinds.len()
            ));
            for (name, want) in [(format!("{game}.jpg"), CLIP_SIZE), (format!("{game}_cover.jpg"), COVER_SIZE)] {
                let path = format!("materials/captures/{lang}/{name}");
                let d = bytes(&path);
                let j = read_jpeg(&d);
                assert!(d.len() <= PICTURE_MAX_BYTES, "{path}: {} bytes, more than {PICTURE_MAX_BYTES}", d.len());
                assert_eq!((j.width, j.height), want, "{path}: size");
                if want == CLIP_SIZE {
                    assert_eq!((j.width, j.height), (c.width, c.height), "{path}: the size of its clip");
                }
                assert_eq!((j.components, j.precision), (3, 8), "{path}: colour, 8 bits");
                assert!(j.ends_right, "{path}: ends with EOI");
                // No place, device or user data: no APP segment (Exif, XMP, ICC, IPTC) and no comment.
                let extra: Vec<&String> = j.markers.iter().filter(|m| (m.as_str() >= "e0" && m.as_str() <= "ef") || m.as_str() == "fe").collect();
                assert!(extra.is_empty(), "{path}: no APP or comment segment: {extra:?}");
                lines.push(format!("{path}: {} bytes, JPEG {} x {}, 3 colours, 8 bits, markers {}", d.len(), j.width, j.height, j.markers.join(" ")));
            }
        }
    }
    for l in &lines {
        println!("check4: {l}");
    }
    println!("check4: {} files of the form of section 1; clips at most {CLIP_MAX_BYTES} bytes, pictures at most {PICTURE_MAX_BYTES} bytes", lines.len());
}

#[test]
fn check5_every_copy_in_the_web_sets_is_byte_same_to_its_material() {
    let mut count = 0;
    for (lang, set) in LANGUAGES {
        for ((game, _), folder) in GAMES.into_iter().zip(["gold-and-gone", "frontline-swap"]) {
            for (place, material) in [
                (format!("{set}/demo/{game}.mp4"), format!("materials/captures/{lang}/{game}.mp4")),
                (format!("{set}/demo/{game}.jpg"), format!("materials/captures/{lang}/{game}.jpg")),
                (format!("{set}/{folder}/assets/cover.jpg"), format!("materials/captures/{lang}/{game}_cover.jpg")),
            ] {
                assert!(bytes(&place) == bytes(&material), "{place} is byte-same to {material}");
                count += 1;
            }
        }
        // The demo folder holds the clips and posters and nothing else.
        let mut demo: Vec<String> = std::fs::read_dir(repo(&format!("{set}/demo"))).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        demo.sort();
        assert_eq!(demo, ["frontline-swap.jpg", "frontline-swap.mp4", "gold-keeper.jpg", "gold-keeper.mp4"], "{set}/demo/");
    }
    println!("check5: {count} copies in web/ and web_en/, each byte-same to its file under materials/captures/; each demo/ folder holds the two clips and the two posters only");
}

#[test]
fn check4_the_provenance_rows_of_the_captures() {
    let table = String::from_utf8(bytes("materials/licenses/provenance.tsv")).unwrap();
    let rows: Vec<Vec<&str>> = table.lines().skip(1).map(|l| l.split('\t').collect()).filter(|r: &Vec<&str>| r[0].starts_with("materials/captures/")).collect();
    assert_eq!(rows.len(), 12, "one row for each capture");
    for r in &rows {
        assert_eq!(r.len(), 5, "{}: five cells", r[0]);
        let name = r[0].rsplit('/').next().unwrap();
        let game = if name.starts_with("gold-keeper") { "gold-keeper" } else { "frontline-swap" };
        // The encoding clause names the tool; tool names stay under materials/licenses/ (G1), so
        // only its form and its setting are checked here.
        let setting = if name.ends_with(".mp4") {
            "), crf 23"
        } else if name == "gold-keeper_cover.jpg" {
            ", JPEG quality setting 4"
        } else {
            ", JPEG quality setting 3"
        };
        assert_eq!(r[1], "screen capture", "{}", r[0]);
        assert_eq!(r[2], game, "{}", r[0]);
        // The commit each file was made at, file by file (G32 section 3, G36 section 3): the two
        // Gold Keeper covers at G18a; the Gold Keeper clips and posters at the commit of G32
        // (part 36), brought in with part 37; the six Frontline Swap files made again at the
        // commit of G38 (part 46) and brought in with part 47.
        let commit = if name == "gold-keeper_cover.jpg" {
            "606d535"
        } else if name.starts_with("gold-keeper") {
            "75bed64"
        } else {
            "3cae3aa"
        };
        let clause = r[3].strip_prefix(&format!("screen capture of this repository's build at commit {commit}; encoded by the team with ")).unwrap_or_else(|| panic!("{}: the text of the spec with the short id, then the encoding", r[0]));
        assert!(clause.ends_with(setting) && !clause.contains(';') && !clause.contains('\t'), "{}: one encoding clause ending in {setting:?}", r[0]);
        assert_eq!(r[4], "shows AI tool output; not under the MIT License", "{}", r[0]);
    }
    println!("check4: 12 rows of kind screen capture in provenance.tsv, each with its game, its commit (606d535 for the two Gold Keeper covers, 75bed64 for the Gold Keeper clips and posters, 3cae3aa for the six Frontline Swap files) and its encoding");
}
