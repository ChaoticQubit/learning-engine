use std::alloc::{GlobalAlloc, Layout, System};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use gate::{PageReader, ReadError};
use host::Remote;

use crate::bench::{Bench, FAULTY, PATIENT};

const MIB: usize = 1024 * 1024;

/// Counts the live and highest heap bytes of the test process, which plays the app.
/// Every call goes unchanged to the system allocator, only counters are added.
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let live = LIVE.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
        PEAK.fetch_max(live, Ordering::SeqCst);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// Reads one faulty page and returns the result and how far the heap rose.
fn read_and_weigh(remote: &Remote, page: &Path) -> (Result<usize, ReadError>, usize) {
    let before = LIVE.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let result = remote.read(page).map(|words| words.len());
    (result, PEAK.load(Ordering::SeqCst).saturating_sub(before))
}

#[test]
fn a_hundred_mebibytes_from_the_program_stay_out_of_the_memory_of_the_app() {
    let bench = Bench::new();
    bench.installed_program(FAULTY);
    let remote = bench.remote(PATIENT);
    for (fault, expected) in [
        ("endless.txt", Err(ReadError::TooLong)),
        ("noisy.txt", Ok(3)),
    ] {
        let (result, grown) = read_and_weigh(&remote, &bench.page(fault));

        println!("{fault}: the app grew by at most {} KiB", grown / 1024);
        assert_eq!(result, expected, "{fault}");
        assert!(grown < 32 * MIB, "{fault} grew by {grown}");
    }
    assert_eq!(
        remote
            .read(&bench.page("good.txt"))
            .expect("next call")
            .len(),
        3
    );
}
