use std::time::{Duration, Instant};

use gate::{PageReader, ReadError};
use host::Stopped;

use crate::bench::{Bench, DEAF, PATIENT, READER};

const WAIT: Duration = Duration::from_secs(2);

#[test]
fn remove_stops_a_running_program_and_leaves_nothing() {
    let bench = Bench::new();
    bench.installed_program(READER);
    let remote = bench.remote(PATIENT);
    let page = bench.page("p.txt");
    remote.read(&page).expect("running");
    assert!(remote.process_id().is_some());

    remote.remove(WAIT).expect("remove");

    assert_eq!(remote.process_id(), None);
    assert!(!bench.folder().root().exists());
    assert!(matches!(remote.read(&page), Err(ReadError::NotStarted(_))));
}

#[test]
fn a_program_that_listens_ends_by_itself_when_stopped() {
    let bench = Bench::new();
    bench.installed_program(READER);
    let remote = bench.remote(PATIENT);
    remote.read(&bench.page("p.txt")).expect("running");

    assert_eq!(remote.stop(PATIENT).expect("stop"), Stopped::Exited);
    assert_eq!(remote.stop(PATIENT).expect("again"), Stopped::NotRunning);
}

#[test]
fn a_program_that_ignores_the_stop_is_killed_after_the_wait() {
    let bench = Bench::new();
    bench.installed_program(DEAF);
    let remote = bench.remote(PATIENT);
    remote.read(&bench.page("p.txt")).expect("one answer");

    let began = Instant::now();
    assert_eq!(remote.stop(WAIT).expect("stop"), Stopped::Killed);

    assert!(began.elapsed() >= WAIT);
    assert!(began.elapsed() < WAIT * 5);
    host::remove(&bench.folder()).expect("remove");
    assert!(!bench.folder().root().exists());
}
