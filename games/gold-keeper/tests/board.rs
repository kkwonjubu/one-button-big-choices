//! G6 acceptance check 1 (docs/spec/G6_gold_keeper_web_board.md, section 2): the stored form,
//! parsing, add, rank and rename, and the two modes with stores that work, have no storage,
//! cannot set, or become fully blocked.

use gold_keeper::board::{format, parse, valid_name, Board, Got, MapStore, Mode, Row, Store, HEADER, KEY, NO_NAME};

fn row(name: &str, score: u64, seed: u64, ms: u64) -> Row {
    Row {
        name: name.to_string(),
        score,
        seed,
        ms,
    }
}

/// How the test store answers a get.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Getting {
    Works,
    /// Returns "no such key" whatever is stored.
    None,
    /// Returns "could not get".
    Fails,
}

/// A store whose getting and setting can each be made to fail.
#[derive(Clone, Debug)]
struct TestStore {
    value: Option<String>,
    getting: Getting,
    setting: bool,
}

impl TestStore {
    fn new(value: Option<&str>) -> Self {
        TestStore {
            value: value.map(str::to_string),
            getting: Getting::Works,
            setting: true,
        }
    }
}

impl Store for TestStore {
    fn get(&mut self, key: &str) -> Got {
        assert_eq!(key, KEY, "one key only");
        match self.getting {
            Getting::Works => self.value.clone().map_or(Got::NoKey, Got::Value),
            Getting::None => Got::NoKey,
            Getting::Fails => Got::Failed,
        }
    }

    fn set(&mut self, key: &str, value: &str) {
        assert_eq!(key, KEY, "one key only");
        if self.setting {
            self.value = Some(value.to_string());
        }
    }
}

#[test]
fn check1_exact_header_and_lf_form() {
    assert_eq!(HEADER, "name\tscore\tseed\tms");
    assert_eq!(KEY, "gold-keeper.v1.board");
    assert_eq!(format(&[]), "name\tscore\tseed\tms\n");
    let v = format(&[row("ANNA", 120, 1207, 1765000000123), row(NO_NAME, 0, 4242, 5)]);
    assert_eq!(v, "name\tscore\tseed\tms\nANNA\t120\t1207\t1765000000123\n---\t0\t4242\t5\n");
    assert!(!v.contains('\r') && !v.contains("\n\n") && v.ends_with('\n'));
    assert_eq!(v.matches('\n').count(), 3, "one LF per line, the header too");
    println!("check1: header and rows each end with one LF; no CR, no blank lines");
}

#[test]
fn check1_empty_header_only_and_bad_lines() {
    assert!(parse("").is_empty());
    assert!(parse("name\tscore\tseed\tms\n").is_empty());
    assert!(Board::open(&mut TestStore::new(None)).rows().is_empty(), "no key: empty list");
    assert!(Board::open(&mut TestStore::new(Some(""))).rows().is_empty(), "empty value: empty list");
    let messy = "name\tscore\tseed\tms\n\
                 ANNA\t10\t1207\t1\n\
                 \t5\t1207\t2\n\
                 BEN\tx\t1207\t3\n\
                 CAT\t5\t-1\t4\n\
                 DAN\t5\t1207\n\
                 EVE\t5\t1207\t6\textra\n\
                 FAY\t5.5\t1207\t7\n\
                 GUS\t7\t1207\t8\r\n\
                 \n\
                 HAL\t9\t1207\t9";
    let rows = parse(messy);
    assert_eq!(rows, vec![row("ANNA", 10, 1207, 1), row("HAL", 9, 1207, 9)]);
    // Skipped lines are not written back.
    let mut s = TestStore::new(Some(messy));
    let mut b = Board::open(&mut s);
    b.match_end(&mut s, row(NO_NAME, 3, 1207, 10));
    assert_eq!(s.value.as_deref(), Some("name\tscore\tseed\tms\nANNA\t10\t1207\t1\nHAL\t9\t1207\t9\n---\t3\t1207\t10\n"));
    assert!(valid_name("A") && valid_name("ABCD1234") && !valid_name("") && !valid_name("ABCDE12345") && !valid_name("ab") && !valid_name("A-B"));
    println!("check1: empty and header-only values are empty lists; 8 bad lines skipped and not written back");
}

#[test]
fn check1_add_rank_and_rename() {
    let mut s = TestStore::new(None);
    let mut b = Board::open(&mut s);
    assert_eq!(b.match_end(&mut s, row("A", 50, 1207, 1)), None, "no best before the first row");
    assert_eq!(b.match_end(&mut s, row("B", 80, 1207, 2)), Some(50));
    assert_eq!(b.match_end(&mut s, row("OTHER", 999, 4242, 3)), None, "other seeds are left out");
    assert_eq!(b.match_end(&mut s, row("C", 80, 1207, 4)), Some(80));
    let d = row(NO_NAME, 50, 1207, 5);
    b.match_end(&mut s, d.clone());
    let names: Vec<&str> = b.rank(1207).iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["B", "C", "A", NO_NAME], "high to low; equal scores keep the earlier row higher");
    assert_eq!(b.place(&d), Some(4));
    // Rename this row only (another row with the same name and score stays).
    let e = row(NO_NAME, 50, 1207, 6);
    b.match_end(&mut s, e.clone());
    let renamed = b.rename(&mut s, &d, "DORA").unwrap();
    assert_eq!(renamed, row("DORA", 50, 1207, 5));
    assert!(b.rows().contains(&e), "the other --- row is unchanged");
    assert_eq!(parse(s.value.as_deref().unwrap()), b.rows());
    assert_eq!(b.mode(), Mode::Storage);
    // A row that is gone is not added back.
    let gone = row("GONE", 1, 1207, 99);
    let before = b.rows().to_vec();
    assert_eq!(b.rename(&mut s, &gone, "X"), None);
    assert_eq!(b.rows(), before);
    println!("check1: add, rank (ties keep the earlier row higher, other seeds left out), rename of this row only");
}

#[test]
fn check1_storage_mode_keeps_rows_removed_by_another_writer_removed() {
    let mut s = MapStore::new();
    s.put(KEY, &format(&[row("A", 1, 1207, 1), row("B", 2, 1207, 2)]));
    let mut b = Board::open(&mut s);
    // Another tab removes B and adds Z.
    s.put(KEY, &format(&[row("A", 1, 1207, 1), row("Z", 3, 1207, 3)]));
    b.match_end(&mut s, row(NO_NAME, 4, 1207, 4));
    let stored = parse(s.value(KEY).unwrap());
    assert_eq!(stored, vec![row("A", 1, 1207, 1), row("Z", 3, 1207, 3), row(NO_NAME, 4, 1207, 4)]);
    // The board page removes the whole key; a rename then finds nothing to rename.
    s.remove(KEY);
    assert_eq!(b.rename(&mut s, &row(NO_NAME, 4, 1207, 4), "ANNA"), None);
    assert!(b.rows().is_empty() && s.value(KEY).is_none());
    println!("check1: in storage mode a row removed by another writer is not brought back");
}

/// First match, then a name, then a second match, as the page does it.
fn first_name_second(s: &mut TestStore, b: &mut Board) -> (Row, Row) {
    let first = row(NO_NAME, 40, 1207, 100);
    b.match_end(s, first.clone());
    let first = b.rename(s, &first, "ANNA").expect("the row is there");
    let second = row("ANNA", 70, 1207, 200);
    b.match_end(s, second.clone());
    (first, second)
}

#[test]
fn check1_case_a_normal_storage() {
    let mut s = TestStore::new(None);
    let mut b = Board::open(&mut s);
    let (first, second) = first_name_second(&mut s, &mut b);
    assert_eq!(b.rank(1207), vec![&second, &first]);
    assert_eq!(b.mode(), Mode::Storage);
    assert_eq!(parse(s.value.as_deref().unwrap()), vec![first.clone(), second.clone()]);
    println!("check1 (a): board and stored value hold both rows with the name; storage mode");
}

#[test]
fn check1_case_b_no_storage() {
    for getting in [Getting::None, Getting::Fails] {
        let mut s = TestStore::new(None);
        s.getting = getting;
        s.setting = false;
        let mut b = Board::open(&mut s);
        let (first, second) = first_name_second(&mut s, &mut b);
        assert_eq!(b.rank(1207), vec![&second, &first], "{getting:?}");
        assert_eq!(b.mode(), Mode::Memory, "{getting:?}");
        assert_eq!(s.value, None, "{getting:?}: the stored value is unchanged");
    }
    println!("check1 (b): no storage (getting gives none or fails, setting does nothing): board holds both named rows, memory mode, stored value unchanged");
}

#[test]
fn check1_case_c_setting_fails_then_works_again() {
    let old = format(&[row("OLD", 10, 1207, 1)]);
    let mut s = TestStore::new(Some(&old));
    s.setting = false;
    let mut b = Board::open(&mut s);
    let (first, second) = first_name_second(&mut s, &mut b);
    assert_eq!(b.rank(1207), vec![&second, &first, &row("OLD", 10, 1207, 1)]);
    assert_eq!(b.mode(), Mode::Memory);
    assert_eq!(s.value.as_deref(), Some(old.as_str()), "the stored value is unchanged");
    // Setting works again: the next match end writes the memory list and storage mode comes back.
    s.setting = true;
    let third = row("ANNA", 5, 1207, 300);
    b.match_end(&mut s, third.clone());
    assert_eq!(b.mode(), Mode::Storage);
    assert_eq!(
        parse(s.value.as_deref().unwrap()),
        vec![row("OLD", 10, 1207, 1), first, second, third]
    );
    println!("check1 (c): getting works, setting fails: memory mode, stored value unchanged; when setting works again the next match end writes the memory list and storage mode comes back");
}

#[test]
fn check1_case_d_old_list_then_fully_blocked() {
    let old = format(&[row("OLD", 10, 1207, 1), row("TWO", 20, 4242, 2)]);
    let mut s = TestStore::new(Some(&old));
    let mut b = Board::open(&mut s);
    assert_eq!(b.mode(), Mode::Storage);
    s.getting = Getting::Fails;
    s.setting = false;
    // The next match and a name.
    let new = row(NO_NAME, 40, 1207, 100);
    b.match_end(&mut s, new.clone());
    let new = b.rename(&mut s, &new, "ANNA").expect("the row is there");
    assert_eq!(b.rows(), [row("OLD", 10, 1207, 1), row("TWO", 20, 4242, 2), new.clone()]);
    assert_eq!(b.rank(1207), vec![&new, &row("OLD", 10, 1207, 1)]);
    assert_eq!(b.mode(), Mode::Memory);
    assert_eq!(s.value.as_deref().map(str::as_bytes), Some(old.as_bytes()), "OLD byte for byte");
    // And a second match keeps it so.
    let second = row("ANNA", 70, 1207, 200);
    b.match_end(&mut s, second.clone());
    assert_eq!(b.rows(), [row("OLD", 10, 1207, 1), row("TWO", 20, 4242, 2), new, second]);
    assert_eq!(b.mode(), Mode::Memory);
    assert_eq!(s.value.as_deref().map(str::as_bytes), Some(old.as_bytes()), "OLD byte for byte");
    println!("check1 (d): OLD loaded, then fully blocked: board OLD plus the new rows, memory mode, stored value OLD byte for byte");
}
