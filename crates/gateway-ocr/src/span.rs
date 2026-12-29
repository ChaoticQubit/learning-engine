use std::fmt;

use crate::text::{check_confidence, check_text};
use crate::{Corners, ReadingError};

/// The most characters of a word.
pub const LONGEST_WORD: usize = 200;

/// The most characters of a line.
pub const LONGEST_LINE: usize = 2_000;

/// A piece of text that was read, a word or a whole line, and where it is.
/// `confidence` is from 0 to 1.
#[derive(Clone, PartialEq)]
pub struct Span {
    text: String,
    corners: Corners,
    confidence: f32,
}

impl Span {
    pub fn word(text: String, corners: Corners, confidence: f32) -> Result<Self, ReadingError> {
        check_text(&text, LONGEST_WORD)?;
        Self::sure(text, corners, confidence)
    }

    pub fn line(text: String, corners: Corners, confidence: f32) -> Result<Self, ReadingError> {
        check_text(&text, LONGEST_LINE)?;
        Self::sure(text, corners, confidence)
    }

    fn sure(text: String, corners: Corners, confidence: f32) -> Result<Self, ReadingError> {
        check_confidence(confidence)?;
        Ok(Self {
            text,
            corners,
            confidence,
        })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub const fn corners(&self) -> Corners {
        self.corners
    }

    pub const fn confidence(&self) -> f32 {
        self.confidence
    }
}

impl fmt::Debug for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Span")
            .field("characters", &self.text.chars().count())
            .field("corners", &self.corners)
            .field("confidence", &self.confidence)
            .finish()
    }
}
