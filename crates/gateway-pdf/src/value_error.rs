use std::fmt;

use crate::longest_side::MAX_LONGEST_SIDE;

/// Why a value was refused when it was made. `word` is the position in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueError {
    /// The word starts before the one before it ends.
    WordOrder {
        word: usize,
    },
    WordPastEnd {
        word: usize,
    },
    BlankWord {
        word: usize,
    },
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

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WordOrder { word } => {
                write!(f, "word {word} starts before the word before it ends")
            }
            Self::WordPastEnd { word } => write!(f, "word {word} ends after the text"),
            Self::BlankWord { word } => write!(f, "word {word} is only white space"),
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

impl std::error::Error for ValueError {}
