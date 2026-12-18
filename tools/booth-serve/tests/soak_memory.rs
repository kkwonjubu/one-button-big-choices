//! The memory reading of the booth soak (G15 section 8), tested in the normal test run without the
//! ten-minute soak. The soak is a test target of its own that runs only by its name; this file
//! takes in its source as a module, so the functions tested here are the ones the soak uses.
//!
//! A reading that cannot be used (`ps` ends with an error, or what it gives is not a number) is a
//! failure of the soak with its reason, never 0; a good reading gives its number.

// The soak's `main` and the rest of it are not used here.
#[allow(dead_code)]
#[path = "soak.rs"]
mod soak;

use std::process::Command;

use soak::{memory_at_5_and_end, memory_reading, resident_kb};

#[test]
fn a_good_reading_gives_its_number() {
    assert_eq!(memory_reading(true, b"  2672\n"), Ok(2672));
    assert_eq!(memory_reading(true, b"2480"), Ok(2480));
}

#[test]
fn a_reading_that_cannot_be_used_is_a_failure_with_its_reason_not_0() {
    let cases: [(bool, &[u8], &str); 8] = [
        (false, b"", "ps ended with an error"),
        (false, b"2672\n", "ps ended with an error"),
        (true, b"", "not a number"),
        (true, b"\n", "not a number"),
        (true, b"abc\n", "not a number"),
        (true, b"2672 KB\n", "not a number"),
        (true, b"-5\n", "not a number"),
        (true, b"2672\n2480\n", "not a number"),
    ];
    for (ps_ok, stdout, reason) in cases {
        let reading = memory_reading(ps_ok, stdout);
        println!("ps ok {ps_ok}, gave {:?}: {reading:?}", String::from_utf8_lossy(stdout));
        let Err(said) = reading else { panic!("ps ok {ps_ok}, gave {stdout:?}: a number, {reading:?}") };
        assert!(said.contains(reason), "ps ok {ps_ok}, gave {stdout:?}: the reason {said:?} does not say {reason:?}");
    }
}

#[test]
fn ps_reads_a_running_process_and_fails_on_a_finished_one() {
    let running = resident_kb(std::process::id());
    println!("this test program: {running:?}");
    assert!(matches!(running, Ok(kb) if kb > 0), "{running:?}");

    let mut child = Command::new("true").spawn().expect("start true");
    let pid = child.id();
    child.wait().expect("wait for true");
    let finished = resident_kb(pid);
    println!("a finished process: {finished:?}");
    let Err(reason) = finished else { panic!("a finished process gave a number: {finished:?}") };
    assert!(reason.starts_with("ps ended with an error"), "{reason}");
}

#[test]
fn a_soak_with_a_reading_that_cannot_be_used_fails_with_its_reason() {
    // Ten readings, one for each minute from minute 1 to the end, as the soak takes them.
    let good: Vec<Result<u64, String>> = (0..10).map(|i| Ok(2600 + 8 * i)).collect();
    assert_eq!(memory_at_5_and_end(&good), Ok((2632, 2672)));

    for minute in [1, 3, 5, 10] {
        let mut readings = good.clone();
        readings[minute - 1] = memory_reading(true, b"");
        let result = memory_at_5_and_end(&readings);
        println!("minute {minute} not read: {result:?}");
        let Err(reason) = result else { panic!("minute {minute} not read, but the soak got {result:?}") };
        assert!(reason.contains(&format!("the memory reading of minute {minute} cannot be used")), "{reason}");
        assert!(reason.contains("not a number"), "{reason}");
    }

    let short = &good[..4];
    assert!(memory_at_5_and_end(short).is_err(), "four readings have no minute 5");
}
