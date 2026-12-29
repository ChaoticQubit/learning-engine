use std::fmt;
use std::time::Duration;

/// Why a frame was refused. A refused frame changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureError {
    SizeChanged { width: u32, height: u32 },
    TimeNotLater { last: Duration, given: Duration },
    PictureSize { width: u32, height: u32 },
    TooManyWords { words: usize },
    TooManyLines { lines: usize },
    Corner,
    TooManyFrames { frames: usize },
    PageWord { word: u32 },
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SizeChanged { width, height } => {
                write!(
                    f,
                    "a frame of {width} x {height} pixels differs from the first"
                )
            }
            Self::TimeNotLater { last, given } => {
                write!(f, "a frame at {given:?} does not come after {last:?}")
            }
            Self::PictureSize { width, height } => {
                write!(f, "a picture of {width} x {height} pixels cannot be read")
            }
            Self::TooManyWords { words } => write!(f, "{words} read words are too many"),
            Self::TooManyLines { lines } => write!(f, "{lines} read lines are too many"),
            Self::Corner => f.write_str("a corner of a word lies far outside any picture"),
            Self::TooManyFrames { frames } => write!(f, "{frames} frames of a page are too many"),
            Self::PageWord { word } => write!(f, "word {word} is past the end of the page"),
        }
    }
}

impl std::error::Error for CaptureError {}
