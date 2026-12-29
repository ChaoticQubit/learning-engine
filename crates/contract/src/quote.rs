use std::fmt;

use serde::{Deserialize, Serialize};

/// The position of a page in its book, counted from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PageIndex(u32);

impl PageIndex {
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

/// Why a part of a quote was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuoteError {
    EmptyRange { start: u32, end: u32 },
    NotFinite,
    OutsidePage,
    NoWidth,
    NoHeight,
}

impl fmt::Display for QuoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRange { start, end } => {
                write!(f, "range start {start} is not before end {end}")
            }
            Self::NotFinite => f.write_str("rectangle edge is not a finite number"),
            Self::OutsidePage => f.write_str("rectangle edge is outside 0 to 1"),
            Self::NoWidth => f.write_str("rectangle left is not before right"),
            Self::NoHeight => f.write_str("rectangle top is not before bottom"),
        }
    }
}

impl std::error::Error for QuoteError {}

/// A run of characters that holds at least one; `end` is not part of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "UncheckedRange")]
pub struct CharRange {
    start: u32,
    end: u32,
}

impl CharRange {
    pub const fn new(start: u32, end: u32) -> Result<Self, QuoteError> {
        if start >= end {
            return Err(QuoteError::EmptyRange { start, end });
        }
        Ok(Self { start, end })
    }

    pub const fn start(self) -> u32 {
        self.start
    }

    pub const fn end(self) -> u32 {
        self.end
    }
}

#[derive(Deserialize)]
struct UncheckedRange {
    start: u32,
    end: u32,
}

impl TryFrom<UncheckedRange> for CharRange {
    type Error = QuoteError;

    fn try_from(raw: UncheckedRange) -> Result<Self, QuoteError> {
        Self::new(raw.start, raw.end)
    }
}

/// An area of a page, each edge a fraction of the page from its top left.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "UncheckedRect")]
pub struct Rect {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Eq for Rect {}

impl Rect {
    pub fn new(left: f64, top: f64, right: f64, bottom: f64) -> Result<Self, QuoteError> {
        let edges = [left, top, right, bottom];
        if !edges.iter().all(|edge| edge.is_finite()) {
            return Err(QuoteError::NotFinite);
        }
        if !edges.iter().all(|edge| (0.0..=1.0).contains(edge)) {
            return Err(QuoteError::OutsidePage);
        }
        if left >= right {
            return Err(QuoteError::NoWidth);
        }
        if top >= bottom {
            return Err(QuoteError::NoHeight);
        }
        Ok(Self {
            left,
            top,
            right,
            bottom,
        })
    }

    pub const fn left(self) -> f64 {
        self.left
    }

    pub const fn top(self) -> f64 {
        self.top
    }

    pub const fn right(self) -> f64 {
        self.right
    }

    pub const fn bottom(self) -> f64 {
        self.bottom
    }
}

#[derive(Deserialize)]
struct UncheckedRect {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl TryFrom<UncheckedRect> for Rect {
    type Error = QuoteError;

    fn try_from(raw: UncheckedRect) -> Result<Self, QuoteError> {
        Self::new(raw.left, raw.top, raw.right, raw.bottom)
    }
}

/// Words taken from a page, with where they sit in its text and on its image.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quote {
    pub text: String,
    pub page: PageIndex,
    pub range: CharRange,
    pub boxes: Vec<Rect>,
}
