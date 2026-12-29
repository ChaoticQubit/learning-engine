use std::fmt;

use crate::{Line, ReadingError};

/// The most words of a reading, and the most lines.
pub const MOST_WORDS: usize = 20_000;

/// Everything that was read in one picture, lines in the order of the reader.
#[derive(Clone, Default, PartialEq)]
pub struct Reading {
    lines: Vec<Line>,
}

impl Reading {
    pub fn new(lines: Vec<Line>) -> Result<Self, ReadingError> {
        let words: usize = lines.iter().map(|line| line.words().len()).sum();
        if lines.len().max(words) > MOST_WORDS {
            return Err(ReadingError::TooMuch);
        }
        Ok(Self { lines })
    }

    pub fn lines(&self) -> &[Line] {
        &self.lines
    }
}

impl fmt::Debug for Reading {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reading")
            .field("lines", &self.lines.len())
            .finish()
    }
}
