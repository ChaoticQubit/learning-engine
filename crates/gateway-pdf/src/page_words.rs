use std::fmt;
use std::ops::Range;

use contract::{CharRange, Rect};

use crate::ValueError;

/// A word of a page. `range` counts characters of the page text, not bytes.
/// `place` is a fraction of the page as it is shown, after rotation and cropping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Word {
    pub range: CharRange,
    pub place: Rect,
}

/// The text of a page and its words in reading order.
#[derive(Clone, PartialEq, Eq)]
pub struct PageWords {
    text: String,
    words: Vec<Word>,
    bytes: Vec<Range<usize>>,
}

impl PageWords {
    /// The ranges of `words` must rise without overlap and end inside `text`.
    pub fn new(text: String, words: Vec<Word>) -> Result<Self, ValueError> {
        let bytes = byte_ranges(&text, &words)?;
        Ok(Self { text, words, bytes })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn words(&self) -> &[Word] {
        &self.words
    }

    /// `None` if this page has no word with the range of `word`.
    pub fn word_text(&self, word: &Word) -> Option<&str> {
        let start = word.range.start();
        let found = self
            .words
            .binary_search_by_key(&start, |own| own.range.start());
        let index = found
            .ok()
            .filter(|&at| self.words[at].range == word.range)?;
        self.text.get(self.bytes[index].clone())
    }
}

impl fmt::Debug for PageWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PageWords")
            .field("characters", &self.text.chars().count())
            .field("words", &self.words.len())
            .finish()
    }
}

/// Where each word lies in the bytes of `text`, found in one pass over it.
fn byte_ranges(text: &str, words: &[Word]) -> Result<Vec<Range<usize>>, ValueError> {
    let (mut chars, mut bytes) = (0, 0);
    let mut ranges = Vec::with_capacity(words.len());
    for (word, Word { range, .. }) in words.iter().enumerate() {
        let gap = range.start().checked_sub(chars);
        let gap = gap.ok_or(ValueError::WordOrder { word })?;
        let past_end = ValueError::WordPastEnd { word };
        let start = bytes + byte_at(&text[bytes..], gap).ok_or(past_end)?;
        let length = range.end() - range.start();
        let end = start + byte_at(&text[start..], length).ok_or(past_end)?;
        if text[start..end].trim().is_empty() {
            return Err(ValueError::BlankWord { word });
        }
        ranges.push(start..end);
        (chars, bytes) = (range.end(), end);
    }
    Ok(ranges)
}

/// The byte where the character `count` of `text` starts, or where `text` ends.
fn byte_at(text: &str, count: u32) -> Option<usize> {
    let starts = text.char_indices().map(|(at, _)| at);
    starts.chain([text.len()]).nth(usize::try_from(count).ok()?)
}
