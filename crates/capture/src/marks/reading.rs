use std::ops::Range;

use contract::Picture;

use super::quantile::middle;

/// Across and down, in pixels of a picture.
pub type Point = [f32; 2];

/// Top left, top right, bottom right and bottom left of what was read.
pub type Corners = [Point; 4];

/// The most words of a page that one read word stands for.
const MOST_WORDS: u32 = 8;

/// The words of a page that one read word stands for, never none: one, or a
/// few that the reading ran together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSpan {
    first: u32,
    end: u32,
}

impl PageSpan {
    /// Nothing when `words` is empty or holds more than a read word can.
    pub fn of(words: Range<u32>) -> Option<Self> {
        let (first, end) = (words.start, words.end);
        let fits = (1..=MOST_WORDS).contains(&end.saturating_sub(first));
        fits.then_some(Self { first, end })
    }

    pub fn one(word: u32) -> Option<Self> {
        Self::of(word..word.saturating_add(1))
    }

    /// The numbers of the words, counted from 0.
    pub fn words(self) -> Range<u32> {
        self.first..self.end
    }
}

/// A word as it was read in a picture.
#[derive(Clone, Copy, Debug)]
pub struct ReadWord {
    pub corners: Corners,
    /// Which words of the page it is, if it is any.
    pub page_words: Option<PageSpan>,
}

/// The words that were read as one line, left to right.
#[derive(Clone, Debug)]
pub struct ReadLine {
    pub corners: Corners,
    pub words: Vec<ReadWord>,
}

/// One picture of a page together with what was read in it.
#[derive(Clone, Copy, Debug)]
pub struct Frame<'a> {
    pub picture: &'a Picture,
    pub lines: &'a [ReadLine],
}

/// What is known of the page beyond what one picture shows.
#[derive(Clone, Copy, Debug)]
pub struct PageWords<'a> {
    /// How many words the page has.
    pub count: u32,
    /// The words of running heads and page numbers, which are never marks.
    pub furniture: &'a [u32],
}

/// The usual height of a line box, from the lines of more than two words.
pub(crate) fn letter_of(lines: &[ReadLine]) -> f32 {
    let sides = lines
        .iter()
        .filter(|line| line.words.len() > 2)
        .map(|line| {
            let [a, b, c, d] = line.corners;
            let left = (d[0] - a[0]).hypot(d[1] - a[1]);
            let right = (c[0] - b[0]).hypot(c[1] - b[1]);
            (left + right) * 0.5
        });
    middle(sides.collect())
}
