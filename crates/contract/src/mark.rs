use std::fmt;

use serde::{Deserialize, Serialize};

use crate::id::{BookId, CaptureId, HighlightId};
use crate::quote::{CharRange, PageIndex};

/// The most ranges of page text that one mark holds.
pub const MOST_RANGES: usize = 64;
/// The most characters in the words of one mark.
pub const MOST_WORDS: usize = 20_000;

/// What the learner drew on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MarkKind {
    Underline,
    Highlight,
    MarginLine,
}

/// What the learner said of a mark. A removed one is kept, so that the same
/// mark does not come back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MarkState {
    Waiting,
    Kept,
    Removed,
}

/// Why a part of a mark was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkError {
    NoRange,
    TooManyRanges,
    RangesOutOfOrder,
    NoWords,
    TooManyWords,
    SureOutside,
}

impl fmt::Display for MarkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRange => f.write_str("a mark has no range"),
            Self::TooManyRanges => write!(f, "a mark has more than {MOST_RANGES} ranges"),
            Self::RangesOutOfOrder => {
                f.write_str("the ranges of a mark overlap or are not in order")
            }
            Self::NoWords => f.write_str("a mark has no words"),
            Self::TooManyWords => write!(f, "a mark has more than {MOST_WORDS} characters"),
            Self::SureOutside => f.write_str("how sure a mark is lies outside 0 to 1"),
        }
    }
}

impl std::error::Error for MarkError {}

/// The parts of the page text that one mark covers, in page order and apart
/// from each other.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<CharRange>", into = "Vec<CharRange>")]
pub struct MarkRanges(Vec<CharRange>);

impl MarkRanges {
    pub fn as_slice(&self) -> &[CharRange] {
        &self.0
    }

    pub fn characters(&self) -> u64 {
        self.0
            .iter()
            .map(|one| u64::from(one.end() - one.start()))
            .sum()
    }

    /// How many characters are in both.
    pub fn shared(&self, other: &Self) -> u64 {
        let pairs = self
            .0
            .iter()
            .flat_map(|a| other.0.iter().map(move |b| (a, b)));
        pairs
            .map(|(a, b)| {
                let (start, end) = (a.start().max(b.start()), a.end().min(b.end()));
                u64::from(end.saturating_sub(start))
            })
            .sum()
    }
}

impl TryFrom<Vec<CharRange>> for MarkRanges {
    type Error = MarkError;

    fn try_from(ranges: Vec<CharRange>) -> Result<Self, MarkError> {
        if ranges.is_empty() {
            return Err(MarkError::NoRange);
        }
        if ranges.len() > MOST_RANGES {
            return Err(MarkError::TooManyRanges);
        }
        if !ranges.is_sorted_by(|before, after| before.end() <= after.start()) {
            return Err(MarkError::RangesOutOfOrder);
        }
        Ok(Self(ranges))
    }
}

impl From<MarkRanges> for Vec<CharRange> {
    fn from(ranges: MarkRanges) -> Self {
        ranges.0
    }
}

/// The words of a mark. They are text of a book, so `Debug` shows only how
/// many characters there are.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct MarkWords(String);

impl MarkWords {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for MarkWords {
    type Error = MarkError;

    fn try_from(words: String) -> Result<Self, MarkError> {
        if words.trim().is_empty() {
            return Err(MarkError::NoWords);
        }
        if words.chars().nth(MOST_WORDS).is_some() {
            return Err(MarkError::TooManyWords);
        }
        Ok(Self(words))
    }
}

impl From<MarkWords> for String {
    fn from(words: MarkWords) -> Self {
        words.0
    }
}

impl fmt::Debug for MarkWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MarkWords({} characters)", self.0.chars().count())
    }
}

/// How sure the finder is of a mark, from 0 to 1. From which number on a mark
/// is shown as not sure differs by its kind.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "f32", into = "f32")]
pub struct Sureness(f32);

impl Eq for Sureness {}

impl Sureness {
    pub const fn get(self) -> f32 {
        self.0
    }
}

impl TryFrom<f32> for Sureness {
    type Error = MarkError;

    fn try_from(sure: f32) -> Result<Self, MarkError> {
        if !(0.0..=1.0).contains(&sure) {
            return Err(MarkError::SureOutside);
        }
        Ok(Self(sure))
    }
}

impl From<Sureness> for f32 {
    fn from(sure: Sureness) -> Self {
        sure.0
    }
}

/// A mark that was found, to be saved as waiting. Its maker picks the id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewMark {
    pub id: HighlightId,
    pub kind: MarkKind,
    pub ranges: MarkRanges,
    pub words: MarkWords,
    pub sure: Sureness,
}

/// A saved mark. `video` is `None` once its video was removed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub video: Option<CaptureId>,
    pub book: BookId,
    pub page: PageIndex,
    pub state: MarkState,
    /// The questions of every state that name this mark, so also those the
    /// learner removed. A mark with one is not written again.
    pub questions: u32,
    #[serde(flatten)]
    pub found: NewMark,
}
