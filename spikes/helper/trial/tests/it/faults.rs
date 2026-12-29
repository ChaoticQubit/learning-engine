use std::time::{Duration, Instant};

use gate::{PageReader, ReadError};

use crate::bench::{Bench, FAULTY, PATIENT};

const SHORT: Duration = Duration::from_secs(5);
const SLACK: Duration = Duration::from_secs(10);

/// Calls the faulty page, then a good one, and returns what the first gave.
fn fault_then_recover(fault: &str, limit: Duration) -> ReadError {
    let bench = Bench::new();
    bench.installed_program(FAULTY);
    let remote = bench.remote(limit);
    let good = bench.page("good.txt");
    remote.read(&good).expect("before the fault");
    let first = remote.process_id().expect("running");

    let began = Instant::now();
    let why = remote.read(&bench.page(fault)).expect_err("fault");
    assert!(
        began.elapsed() < limit + SLACK,
        "{fault} took {:?}",
        began.elapsed()
    );

    assert_eq!(remote.read(&good).expect("after the fault").len(), 3);
    assert_ne!(remote.process_id(), Some(first), "{fault}");
    why
}

#[test]
fn a_crash_in_the_middle_of_a_call_is_an_error() {
    let why = fault_then_recover("crash.txt", PATIENT);
    assert!(matches!(why, ReadError::Crashed(_)), "{why}");
}

#[test]
fn a_hang_is_an_error_after_the_limit() {
    let why = fault_then_recover("hang.txt", SHORT);
    assert_eq!(why, ReadError::TimedOut);
}

#[test]
fn half_a_line_and_then_the_end_is_an_error() {
    let why = fault_then_recover("half-then-end.txt", PATIENT);
    assert!(matches!(why, ReadError::Crashed(_)), "{why}");
}

#[test]
fn half_a_line_and_then_silence_is_an_error_after_the_limit() {
    let why = fault_then_recover("half-then-hang.txt", SHORT);
    assert_eq!(why, ReadError::TimedOut);
}

#[test]
fn a_line_without_an_end_is_an_error() {
    let why = fault_then_recover("endless.txt", PATIENT);
    assert_eq!(why, ReadError::TooLong);
}

#[test]
fn endless_output_on_standard_error_ends_at_the_limit() {
    let why = fault_then_recover("flood.txt", SHORT);
    assert_eq!(why, ReadError::TimedOut);
}

#[test]
fn a_hundred_mebibytes_on_standard_error_do_not_block_the_answer() {
    let bench = Bench::new();
    bench.installed_program(FAULTY);

    let words = bench
        .remote(PATIENT)
        .read(&bench.page("noisy.txt"))
        .expect("answer");

    assert_eq!(words.len(), 3);
}

#[test]
fn a_wrong_id_a_wrong_version_and_no_json_are_errors() {
    for fault in ["wrong-id.txt", "wrong-version.txt", "not-json.txt"] {
        let why = fault_then_recover(fault, PATIENT);
        assert!(matches!(why, ReadError::Garbled(_)), "{fault}: {why}");
    }
}
