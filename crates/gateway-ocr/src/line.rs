use std::fmt;

use crate::Span;

/// A line that was read, with its words from its start to its end.
#[derive(Clone, PartialEq)]
pub struct Line {
    whole: Span,
    words: Vec<Span>,
}

impl Line {
    pub const fn new(whole: Span, words: Vec<Span>) -> Self {
        Self { whole, words }
    }

    /// The text of the whole line and its place.
    pub const fn whole(&self) -> &Span {
        &self.whole
    }

    pub fn words(&self) -> &[Span] {
        &self.words
    }
}

impl fmt::Debug for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Line")
            .field("whole", &self.whole)
            .field("words", &self.words.len())
            .finish()
    }
}
