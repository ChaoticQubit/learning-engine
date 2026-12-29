//! Small files that say they hold millions of frames, given to the real
//! programs. The memory these take is measured from outside, up to 3 GB.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use gateway_video::{VideoError, VideoReader};
use sysinfo::{Process, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::clips::videos;
use crate::file;
use crate::mp4::many_frames;

const MOST_PEAK: u64 = 256 << 20;
const STOP_AT: u64 = 3 << 30;

/// The most memory a child of this test that reads `path` was seen to hold.
fn peak_of_readers(path: &str, done: &AtomicBool) -> u64 {
    let mut system = System::new().expect("a system");
    let kind = ProcessRefreshKind::nothing()
        .with_memory()
        .with_cmd(UpdateKind::Always);
    let reads = |found: &&Process| {
        found.parent().map(sysinfo::Pid::as_u32) == Some(std::process::id())
            && found
                .cmd()
                .iter()
                .any(|word| word.to_string_lossy().ends_with(path))
    };
    let mut peak = 0;
    while !done.load(Ordering::Relaxed) {
        system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
        for reader in system.processes().values().filter(reads) {
            peak = peak.max(reader.memory());
            if reader.memory() > STOP_AT {
                reader.kill();
            }
        }
        thread::sleep(Duration::from_millis(3));
    }
    peak
}

#[test]
#[ignore = "needs ffmpeg and ffprobe"]
fn a_small_file_that_claims_millions_of_frames_is_refused_cheaply() {
    for tracks in [1, 4] {
        let content = many_frames(tracks, 22_000_000);
        assert!(content.len() < 4096);
        let (_folder, path) = file("frames.mp4", &content);
        let name = path.to_string_lossy().into_owned();
        let done = AtomicBool::new(false);

        let (refused, peak) = thread::scope(|scope| {
            let watched = scope.spawn(|| peak_of_readers(&name, &done));
            let refused = videos().open(&path).err();
            done.store(true, Ordering::Relaxed);
            (refused, watched.join().expect("the watcher"))
        });

        println!("{tracks} tracks: {refused:?}, peak {} MB", peak >> 20);
        let kinds = [Some(VideoError::TooLarge), Some(VideoError::Damaged)];
        assert!(kinds.contains(&refused), "{tracks} tracks: {refused:?}");
        assert!(peak < MOST_PEAK, "{tracks} tracks took {} MB", peak >> 20);
    }
}
