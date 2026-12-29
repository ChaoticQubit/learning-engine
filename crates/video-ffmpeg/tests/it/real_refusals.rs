use std::fs;
use std::io::ErrorKind;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::Duration;

use contract::LongestSide;
use gateway_video::{Sampling, VideoError, VideoReader};
use video_ffmpeg::{FfmpegVideos, Limits};

use crate::clips::{Folder, program, videos};

const H264: &str =
    "-f lavfi -i testsrc=size=64x48:rate=10:duration=2 -c:v libx264 -pix_fmt yuv420p";

fn refusal(path: &Path) -> Option<VideoError> {
    videos().open(path).err()
}

fn wanted() -> Sampling {
    let side = LongestSide::new(960).expect("a side");
    Sampling::new(5, side).expect("a sampling")
}

#[test]
#[ignore = "needs ffmpeg and ffprobe"]
fn a_playlist_that_is_named_mp4_opens_no_address() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    listener.set_nonblocking(true).expect("no waiting");
    let address = listener.local_addr().expect("an address");
    let list = format!(
        "\n#EXTM3U\n#EXT-X-TARGETDURATION:1\n#EXTINF:1,\nhttp://{address}/a.ts\n#EXT-X-ENDLIST\n"
    );
    let folder = Folder::new();
    let path = folder.path("list.mp4");

    for head in [&b""[..], b"\0\0\0\x18ftypisom", b"\x1a\x45\xdf\xa3"] {
        fs::write(&path, [head, list.as_bytes()].concat()).expect("a file");

        assert_eq!(refusal(&path), Some(VideoError::Damaged), "{head:?}");
    }

    let called = listener.accept().map_err(|why| why.kind());
    assert_eq!(called.err(), Some(ErrorKind::WouldBlock));
}

#[test]
#[ignore = "needs ffmpeg and ffprobe"]
fn a_codec_that_no_phone_writes_is_not_decoded() {
    let folder = Folder::new();
    let words = "-f lavfi -i testsrc=size=64x48:rate=10:duration=1 -c:v mpeg4";

    assert_eq!(
        refusal(&folder.make(words, "old.mp4")),
        Some(VideoError::Damaged)
    );
}

#[test]
#[ignore = "needs ffmpeg and ffprobe"]
fn sound_alone_has_no_picture() {
    let folder = Folder::new();
    let sound = folder.make("-f lavfi -i sine=duration=1 -c:a aac", "sound.mp4");

    assert_eq!(refusal(&sound), Some(VideoError::NoPicture));
}

fn first_half(folder: &Folder, words: &str) -> PathBuf {
    let whole = fs::read(folder.make(words, "whole.mp4")).expect("a video");
    let cut = folder.path("cut.mp4");
    fs::write(&cut, &whole[..whole.len() / 2]).expect("a file");
    cut
}

#[test]
#[ignore = "needs ffmpeg and ffprobe"]
fn a_file_that_is_cut_off_is_damaged() {
    let folder = Folder::new();
    let cut = first_half(&folder, H264);

    assert_eq!(refusal(&cut), Some(VideoError::Damaged));
}

#[test]
#[ignore = "needs ffmpeg and ffprobe"]
fn frames_of_a_video_cut_off_behind_its_index_end_in_an_error() {
    let folder = Folder::new();
    let words = "-f lavfi -i testsrc=size=640x480:rate=30:duration=4 -c:v libx264 \
                 -pix_fmt yuv420p -movflags +faststart";
    let cut = first_half(&folder, words);

    let video = videos().open(&cut).expect("its index is whole");
    let mut given: Vec<_> = video.frames(wanted()).collect();

    let last = given.pop().and_then(Result::err);
    assert_eq!(last, Some(VideoError::Damaged));
    assert!(!given.is_empty() && given.iter().all(Result::is_ok));
}

#[test]
#[ignore = "needs ffmpeg and ffprobe"]
fn a_video_over_a_limit_is_too_large() {
    let folder = Folder::new();
    let video = folder.make(H264, "a.mp4");
    let limits = |side, seconds| Limits {
        side,
        length: Duration::from_secs(seconds),
        ..Limits::default()
    };

    for small in [limits(63, 60), limits(64, 1)] {
        let videos = FfmpegVideos::new(program("ffmpeg"), program("ffprobe"), small);

        assert_eq!(videos.open(&video).err(), Some(VideoError::TooLarge));
    }
}

#[test]
#[ignore = "needs ffmpeg and ffprobe"]
fn a_turned_video_comes_out_upright() {
    let folder = Folder::new();
    let words = "-f lavfi -i color=black:size=64x48:rate=10:duration=1 \
                 -vf drawbox=w=32:h=48:color=white:t=fill -c:v libx264 -pix_fmt yuv420p";
    let flat = folder.make(words, "flat.mp4");
    let turned = folder.remake(&flat, "-display_rotation 90 -i IN -c copy", "turned.mp4");
    let video = videos().open(&turned).expect("a video");

    let still = video.still(Duration::ZERO).expect("a still");
    let (_, grey) = video
        .frames(wanted())
        .next()
        .expect("one")
        .expect("a frame");

    assert_eq!((still.width(), still.height()), (48, 64));
    assert_eq!((grey.width(), grey.height()), (48, 64));
    let top_and_bottom = |pixels: &[u8]| [pixels[0] > 127, pixels[pixels.len() - 4] > 127];
    assert_eq!(top_and_bottom(still.pixels()), [false, true]);
}

/// Up to the 4K of a phone, which stays within the limits on memory.
#[test]
#[ignore = "needs ffmpeg and ffprobe"]
fn hevc_of_10_bits_is_read() {
    let folder = Folder::new();
    for (width, height) in [(1280, 720), (3840, 2160)] {
        let words = format!(
            "-f lavfi -i testsrc=size={width}x{height}:rate=30:duration=1 -c:v libx265 \
             -preset ultrafast -pix_fmt yuv420p10le -tag:v hvc1 -x265-params log-level=none"
        );
        let video = videos()
            .open(&folder.make(&words, &format!("{width}.mp4")))
            .expect("a video");

        let frames: Vec<_> = video.frames(wanted()).collect();
        let still = video.still(Duration::from_millis(400)).expect("a still");

        assert!(frames.len() == 5 && frames.iter().all(Result::is_ok));
        let (_, grey) = frames[0].as_ref().expect("a frame");
        assert_eq!((grey.width(), grey.height()), (960, 540));
        assert_eq!((still.width(), still.height()), (width, height));
    }
}

#[test]
#[ignore = "needs ffmpeg and ffprobe"]
fn a_picture_that_changes_its_size_shifts_no_frame() {
    let folder = Folder::new();
    let raw = "-c:v libx264 -bf 0 -pix_fmt yuv420p -f h264";
    let small = format!("-f lavfi -i testsrc=size=64x48:rate=10:duration=2 {raw}");
    let large = format!("-f lavfi -i testsrc=size=128x96:rate=10:duration=2 {raw}");
    let mut both = fs::read(folder.make(&small, "small.h264")).expect("a stream");
    both.extend(fs::read(folder.make(&large, "large.h264")).expect("a stream"));
    let joined = folder.path("both.h264");
    fs::write(&joined, both).expect("a file");
    let video = folder.remake(&joined, "-r 10 -i IN -c copy", "both.mp4");

    let video = videos().open(&video).expect("a video");
    let sides: Vec<_> = video
        .frames(wanted())
        .map(|frame| frame.expect("a frame").1)
        .map(|grey| (grey.width(), grey.height()))
        .collect();

    assert_eq!(sides.len(), 20);
    assert!(sides.iter().all(|&side| side == (64, 48)), "{sides:?}");
}
