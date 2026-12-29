mod clips;
#[cfg(unix)]
mod fake;
#[cfg(unix)]
mod fake_frames;
mod memory;
mod mp4;
mod real_claims;
mod real_refusals;
mod real_times;

use std::fs;
use std::path::PathBuf;

use gateway_video::{VideoError, VideoReader};
use tempfile::TempDir;
use video_ffmpeg::{FfmpegVideos, Limits};

/// The first bytes of an mp4 file of a phone.
const MP4: &[u8] = b"\0\0\0\x18ftypisom";

fn file(name: &str, content: &[u8]) -> (TempDir, PathBuf) {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join(name);
    fs::write(&path, content).expect("a file");
    (folder, path)
}

fn absent() -> FfmpegVideos {
    let nowhere = std::env::temp_dir().join("no-such-program");
    FfmpegVideos::new(nowhere.clone(), nowhere, Limits::default())
}

fn refusal(reader: &FfmpegVideos, path: &std::path::Path) -> VideoError {
    reader.open(path).err().expect("a refusal")
}

#[test]
fn a_file_that_is_no_phone_video_is_refused_before_a_program_is_started() {
    let playlist: &[u8] = b"#EXTM3U\n#EXTINF:1,\nsecret.ts\n";
    for content in [playlist, b"", b"\0\0\0\x18ftyq", b"RIFF....AVI "] {
        let (_folder, path) = file("a.mp4", content);

        assert_eq!(refusal(&absent(), &path), VideoError::Damaged);
    }
}

#[test]
fn what_is_no_file_is_refused() {
    let folder = tempfile::tempdir().expect("a folder");

    for path in [folder.path().to_owned(), folder.path().join("gone.mp4")] {
        assert_eq!(refusal(&absent(), &path), VideoError::Failed);
    }
}

#[test]
fn a_program_that_is_not_there_is_named() {
    let (_folder, path) = file("a.mp4", MP4);
    let bare = PathBuf::from("ffprobe");
    let relative = FfmpegVideos::new(bare.clone(), bare, Limits::default());

    for reader in [absent(), relative] {
        assert_eq!(refusal(&reader, &path), VideoError::NoProgram);
    }
}
