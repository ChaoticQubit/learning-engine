use std::fmt;

use crate::longest_side::MAX_LONGEST_SIDE;

/// Why a picture, or a size asked for one, was refused when it was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureError {
    NoSide,
    PixelCount {
        width: u32,
        height: u32,
        bytes: usize,
    },
    LongestSide {
        side: u32,
    },
}

impl fmt::Display for PictureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSide => f.write_str("a side of the picture is 0"),
            Self::PixelCount {
                width,
                height,
                bytes,
            } => write!(
                f,
                "{bytes} bytes do not fill a picture of {width} x {height} pixels"
            ),
            Self::LongestSide { side } => write!(
                f,
                "longest side {side} is not 1 to {MAX_LONGEST_SIDE} pixels"
            ),
        }
    }
}

impl std::error::Error for PictureError {}
