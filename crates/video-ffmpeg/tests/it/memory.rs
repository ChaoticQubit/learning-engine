//! A program built here stands for both programs. It takes more memory as long
//! as it runs, and no more than 400 MB, so that a test that fails harms nothing.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use contract::LongestSide;

use gateway_video::{Sampling, VideoError, VideoReader};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use video_ffmpeg::{FfmpegVideos, Limits};

use crate::{MP4, file};

const GROWS_SLOWLY: &str = r#"
fn main() {
    if std::env::args().any(|word| word == "-show_entries") {
        if !std::env::args().any(|word| word.ends_with("frames.mp4")) {
            return grow();
        }
        return println!("codec_name=h264\nwidth=64\nheight=48\nduration=2.0\nnb_streams=1");
    }
    grow();
}

fn grow() {
    let mut held = Vec::new();
    for _ in 0..100 {
        held.push(vec![1_u8; 4 << 20]);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    std::thread::sleep(std::time::Duration::from_secs(2));
    std::hint::black_box(held);
}
"#;

/// Each test gives its program a name of its own, by which it is looked for.
fn built(folder: &Path, name: &str) -> PathBuf {
    let source = folder.join("grows.rs");
    fs::write(&source, GROWS_SLOWLY).expect("a source file");
    let program = folder.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let built = Command::new("rustc")
        .args(["--edition", "2024", "-o"])
        .arg(&program)
        .arg(&source)
        .status();
    assert!(built.expect("rustc").success());
    program
}

fn still_there(program: &Path) -> bool {
    let mut system = System::new().expect("a system");
    let exe = ProcessRefreshKind::nothing().with_exe(UpdateKind::Always);
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, exe);
    let name = program.file_name();
    system.processes().values().any(|found| {
        found.parent().map(sysinfo::Pid::as_u32) == Some(std::process::id())
            && Some(found.name()) == name
    })
}

fn videos(program: &Path) -> FfmpegVideos {
    let limits = Limits {
        memory: 64 << 20,
        ..Limits::default()
    };
    FfmpegVideos::new(program.to_owned(), program.to_owned(), limits)
}

#[test]
fn a_program_that_grows_slowly_is_stopped_and_waited_for() {
    let (folder, video) = file("a.mp4", MP4);
    let program = built(folder.path(), "grows_at_open");

    let refused = videos(&program).open(&video).err();

    assert_eq!(refused, Some(VideoError::TooLarge));
    assert!(!still_there(&program));
}

#[test]
fn a_program_that_grows_while_no_frame_is_asked_for_is_stopped() {
    let (folder, video) = file("frames.mp4", MP4);
    let program = built(folder.path(), "grows_unread");
    let side = LongestSide::new(960).expect("a side");
    let wanted = Sampling::new(5, side).expect("a sampling");
    let video = videos(&program).open(&video).expect("a video");

    let mut frames = video.frames(wanted);
    let end = Instant::now() + Duration::from_secs(20);
    while still_there(&program) && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(50));
    }

    assert!(!still_there(&program));
    let first = frames.next().and_then(Result::err);
    assert_eq!(first, Some(VideoError::TooLarge));
}
