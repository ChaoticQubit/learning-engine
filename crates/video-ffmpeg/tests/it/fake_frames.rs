use std::process::Command;
use std::time::{Duration, Instant};

use contract::{Grey, LongestSide, Picture};
use gateway_video::{Frames, Sampling, VideoError};
use video_ffmpeg::Limits;

use crate::MP4;
use crate::fake::{Clip, PLAIN};

/// A frame of the clip made 16 by 12 pixels, in grey.
const FRAME: usize = 192;

fn clip(frames: &str) -> Clip {
    Clip::new(MP4, PLAIN, frames)
}

fn bytes(count: usize) -> String {
    format!("/usr/bin/head -c {count} /dev/zero\n")
}

fn wanted() -> Sampling {
    let side = LongestSide::new(16).expect("a side");
    Sampling::new(4, side).expect("a sampling")
}

fn frames_within(clip: &Clip, wait: Duration) -> Frames {
    let limits = Limits {
        wait,
        ..Limits::default()
    };
    clip.open_within(limits).expect("a video").frames(wanted())
}

fn read(script: &str) -> Vec<Result<(Duration, Picture<Grey>), VideoError>> {
    let clip = clip(script);
    frames_within(&clip, Duration::from_secs(5)).collect()
}

fn outcome(script: &str) -> (usize, Option<VideoError>) {
    let mut given = read(script);
    let error = given.pop_if(|last| last.is_err()).and_then(Result::err);
    assert!(given.iter().all(Result::is_ok), "nothing after an error");
    (given.len(), error)
}

#[test]
fn frames_come_with_the_time_of_their_place_in_the_row() {
    let given = read(&bytes(3 * FRAME));
    let found: Vec<_> = given
        .into_iter()
        .map(|frame| frame.expect("a frame"))
        .map(|(at, grey)| (at.as_millis(), grey.width(), grey.height()))
        .collect();

    assert_eq!(found, [(0, 16, 12), (250, 16, 12), (500, 16, 12)]);
}

#[test]
fn bytes_that_do_not_fill_a_frame_are_an_error_and_not_a_picture() {
    for count in [FRAME - 1, FRAME + 1] {
        let whole = count / FRAME;

        assert_eq!(
            outcome(&bytes(count)),
            (whole, Some(VideoError::Failed)),
            "{count}"
        );
    }
}

#[test]
fn a_program_that_fails_or_gives_nothing_means_a_damaged_video() {
    let half = format!("{}exit 1\n", bytes(2 * FRAME));

    assert_eq!(outcome(&half), (2, Some(VideoError::Damaged)));
    assert_eq!(outcome("exit 0"), (0, Some(VideoError::Damaged)));
}

#[test]
fn frames_past_the_length_limit_end_the_work() {
    let endless = "exec /bin/cat /dev/zero";
    let clip = clip(endless);
    let limits = Limits {
        length: Duration::from_secs(2),
        ..Limits::default()
    };
    let video = clip.open_within(limits).expect("a video");

    let given: Vec<_> = video.frames(wanted()).collect();

    assert_eq!(given.len(), 10);
    assert_eq!(given.last(), Some(&Err(VideoError::TooLarge)));
}

#[test]
fn a_frame_that_does_not_come_in_time_ends_the_work() {
    let clip = clip(&format!("{}exec /bin/sleep 30\n", bytes(FRAME)));
    let started = Instant::now();

    let given: Vec<_> = frames_within(&clip, Duration::from_millis(500)).collect();

    assert_eq!(given.len(), 2);
    assert_eq!(given.last(), Some(&Err(VideoError::TooSlow)));
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn much_text_on_the_error_pipe_blocks_nothing() {
    let noisy = format!("/usr/bin/head -c 4000000 /dev/zero >&2\n{}", bytes(FRAME));

    assert_eq!(outcome(&noisy), (1, None));
}

#[test]
fn dropping_the_frames_ends_the_program() {
    let script = format!(
        "echo $$ >\"$file.pid\"\n{}exec /bin/sleep 30\n",
        bytes(FRAME)
    );
    let clip = clip(&script);
    let mut frames = frames_within(&clip, Duration::from_secs(20));
    frames.next().expect("a frame").expect("a frame");

    drop(frames);

    let alive = Command::new("/bin/kill")
        .args(["-0", clip.read("pid").trim()])
        .output()
        .expect("kill");
    assert!(!alive.status.success(), "the program still runs");
}

#[test]
fn a_still_is_one_whole_picture_in_colour() {
    let clip = clip(&bytes(64 * 48 * 4));
    let video = clip.open().expect("a video");

    let still = video.still(Duration::from_millis(1500)).expect("a still");

    assert_eq!((still.width(), still.height()), (64, 48));
    assert!(clip.read("frames-args").contains("-frames:v\n1\n"));
}

#[test]
fn a_still_that_the_seek_missed_is_read_from_the_start() {
    let script = format!(
        "/usr/bin/grep -q noaccurate \"$file.frames-args\" || {}",
        bytes(64 * 48 * 4)
    );
    let clip = clip(&script);
    let video = clip.open().expect("a video");

    let still = video.still(Duration::from_secs(1));

    assert!(still.is_ok(), "{still:?}");
    assert!(!clip.read("frames-args").contains("-ss\n"));
}

#[test]
fn a_still_of_a_turned_video_is_upright() {
    let turned = format!("{PLAIN}rotation=-90\n");
    let clip = Clip::new(MP4, &turned, &bytes(64 * 48 * 4));

    let still = clip.open().expect("a video").still(Duration::ZERO);

    let still = still.expect("a still");
    assert_eq!((still.width(), still.height()), (48, 64));
}

#[test]
fn a_still_of_the_wrong_size_or_none_is_an_error() {
    let size = 64 * 48 * 4;
    let cases = [
        (bytes(size - 1), VideoError::Failed),
        (bytes(size + 1), VideoError::Failed),
        ("exit 0".to_owned(), VideoError::Failed),
        ("exit 1".to_owned(), VideoError::Damaged),
    ];
    for (script, refused) in cases {
        let clip = clip(&script);
        let video = clip.open().expect("a video");

        assert_eq!(video.still(Duration::ZERO), Err(refused), "{script}");
    }
}

#[test]
fn a_still_after_the_end_starts_no_program() {
    let clip = clip("");
    let video = clip.open().expect("a video");

    let still = video.still(Duration::from_secs(3));

    assert_eq!(still, Err(VideoError::Failed));
    assert!(!clip.beside("frames-args").exists());
}

#[test]
fn ffmpeg_reads_the_first_picture_track_and_no_sound() {
    let clip = clip(&bytes(FRAME));
    let frames = frames_within(&clip, Duration::from_secs(5));
    assert_eq!(frames.count(), 1);
    let asked = clip.read("frames-args");

    for part in [
        "-nostdin\n",
        "-xerror\n",
        "-protocol_whitelist\nfile,pipe\n",
        "-codec_whitelist\nhevc,h264,vp9,av1,libdav1d\n",
        "-max_pixels\n",
        "-max_alloc\n",
        "-threads\n4\n",
        "-timelimit\n",
        "-reinit_filter\n0\n",
        "-enable_drefs\n0\n",
        "-map\n0:v:0\n-an\n-sn\n-dn\n",
    ] {
        assert!(asked.contains(part), "{part:?} is not in {asked}");
    }
    let input = asked.split_once("\n-i\n").expect("an input").1;
    assert!(input.starts_with("file:"), "{asked}");
}
