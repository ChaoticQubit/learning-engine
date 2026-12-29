use contract::{CharRange, PageView};

use crate::nearest::nearest;

/// A place on a page, in fractions of the page from its top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// One change of a selection made with the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Only the word after the selection.
    Next,
    /// Only the word before it.
    Previous,
    /// One word more at the end.
    Longer,
    /// One word less at the end.
    Shorter,
}

/// A run of words of one page, in reading order, never empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    first: usize,
    last: usize,
}

impl Selection {
    /// The one word at `index`.
    pub fn word(page: &PageView, index: usize) -> Option<Self> {
        (index < page.words.len()).then_some(Self {
            first: index,
            last: index,
        })
    }

    /// The words from the one at `from` to the one at `to`, either way round.
    /// A tap or scribble beside the text takes nothing.
    pub fn drag(page: &PageView, from: Point, to: Point) -> Option<Self> {
        let (start, on_start) = nearest(&page.words, from)?;
        let (end, on_end) = nearest(&page.words, to)?;
        if start == end && !on_start && !on_end {
            return None;
        }
        Some(Self {
            first: start.min(end),
            last: start.max(end),
        })
    }

    #[must_use]
    pub fn step(self, page: &PageView, step: Step) -> Self {
        let Some(end) = page.words.len().checked_sub(1) else {
            return self;
        };
        let one = |index| Self {
            first: index,
            last: index,
        };
        match step {
            Step::Next => one((self.last + 1).min(end)),
            Step::Previous => one(self.first.saturating_sub(1)),
            Step::Longer => Self {
                last: (self.last + 1).min(end),
                ..self
            },
            Step::Shorter => Self {
                last: self.last.saturating_sub(1).max(self.first),
                ..self
            },
        }
    }

    pub fn contains(self, index: usize) -> bool {
        (self.first..=self.last).contains(&index)
    }

    /// Whether every word of `other` is one of these.
    pub fn covers(self, other: Self) -> bool {
        self.contains(other.first) && self.contains(other.last)
    }

    /// The middle of the first word, to drag from.
    pub fn start(self, page: &PageView) -> Option<Point> {
        let place = page.words.get(self.first)?.place;
        Some(Point {
            x: f64::midpoint(place.left(), place.right()),
            y: f64::midpoint(place.top(), place.bottom()),
        })
    }

    /// The characters to ask a quote for; `None` if the page has no such words.
    pub fn range(self, page: &PageView) -> Option<CharRange> {
        debug_assert!(self.first <= self.last, "a selection ends before it starts");
        let start = page.words.get(self.first)?.range.start();
        let end = page.words.get(self.last)?.range.end();
        CharRange::new(start, end).ok()
    }
}
