use std::path::Path;
use std::time::Duration;

use contract::{Grey, LongestSide, Picture};
use gateway_video::{Frames, Sampling, SamplingError, Video, VideoError, VideoReader};

fn side(pixels: u32) -> LongestSide {
    LongestSide::new(pixels).expect("a longest side")
}

#[test]
fn a_sampling_takes_1_to_30_frames_and_a_side_of_16_to_1920() {
    for (rate, longest) in [(1, 16), (30, 1920), (10, 960)] {
        let made = Sampling::new(rate, side(longest)).expect("a sampling");

        assert_eq!(
            (made.per_second(), made.longest_side()),
            (rate, side(longest))
        );
    }
}

#[test]
fn a_sampling_outside_the_limits_is_refused() {
    let cases = [
        (0, 960, SamplingError::Rate { per_second: 0 }),
        (31, 960, SamplingError::Rate { per_second: 31 }),
        (10, 15, SamplingError::Side { side: 15 }),
        (10, 1921, SamplingError::Side { side: 1921 }),
    ];
    for (rate, longest, refused) in cases {
        assert_eq!(Sampling::new(rate, side(longest)), Err(refused));
    }
}

#[test]
fn every_error_says_why_in_words_of_its_own() {
    let cases = [
        (VideoError::Damaged.to_string(), "damaged"),
        (VideoError::NoPicture.to_string(), "no picture"),
        (VideoError::TooLarge.to_string(), "too large"),
        (VideoError::TooSlow.to_string(), "too long to read"),
        (VideoError::NoProgram.to_string(), "ffmpeg"),
        (VideoError::Failed.to_string(), "could not"),
        (SamplingError::Rate { per_second: 31 }.to_string(), "31"),
        (SamplingError::Side { side: 15 }.to_string(), "15"),
    ];

    for (text, part) in cases {
        assert!(text.contains(part), "{text}");
    }
}

struct Still;

impl Video for Still {
    fn length(&self) -> Duration {
        Duration::from_secs(1)
    }

    fn frames(&self, _wanted: Sampling) -> Frames {
        let grey = Picture::<Grey>::new(1, 1, vec![7]).expect("a picture");
        Box::new(std::iter::once(Ok((Duration::ZERO, grey))))
    }

    fn still(&self, _at: Duration) -> Result<Picture, VideoError> {
        Err(VideoError::Failed)
    }
}

impl VideoReader for Still {
    fn open(&self, _file: &Path) -> Result<Box<dyn Video>, VideoError> {
        Ok(Box::new(Still))
    }
}

#[test]
fn a_video_is_used_through_the_traits_alone() {
    let reader: Box<dyn VideoReader> = Box::new(Still);
    let video = reader.open(Path::new("a.mp4")).expect("a video");
    let wanted = Sampling::new(1, side(16)).expect("a sampling");
    let frames = video.frames(wanted);
    drop(video);

    assert_eq!(frames.count(), 1, "the frames do not borrow the video");
}
