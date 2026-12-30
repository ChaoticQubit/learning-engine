use std::fmt;

use crate::{MOST_CARDS, MOST_LABELS, MOST_NUMBER, MOST_NUMBERS, MOST_TOPICS};

/// Why a fact was not made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactError {
    TooManyTopics,
    TooManyLabels,
    /// A label is named `what` or `practice`, which a fact has of its own.
    ReservedLabel,
    TooManyNumbers,
    NumberOutOfRange,
    /// The moment is on no day of the learner's calendar.
    NoSuchDay,
}

impl fmt::Display for FactError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyTopics => write!(f, "a fact has more than {MOST_TOPICS} topics"),
            Self::TooManyLabels => write!(f, "a fact has more than {MOST_LABELS} labels"),
            Self::ReservedLabel => f.write_str("a label of a fact is named what or practice"),
            Self::TooManyNumbers => write!(f, "a fact has more than {MOST_NUMBERS} numbers"),
            Self::NumberOutOfRange => {
                write!(f, "a number of a fact is not 0 to {MOST_NUMBER}")
            }
            Self::NoSuchDay => f.write_str("the moment of a fact is on no day of the calendar"),
        }
    }
}

impl std::error::Error for FactError {}

/// Why one card was not answered. The other cards are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CardRefused {
    UnknownMeasure,
    /// The measure cannot be split by one of the splits.
    UnknownSplit,
    RepeatedSplit,
    /// A filter names a split that the engine does not have, or a value that no
    /// row of it can hold.
    UnfitFilter,
    TooManyRows,
    /// The card stands after the first [`MOST_CARDS`] of one call.
    TooManyCards,
}

impl fmt::Display for CardRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownMeasure => f.write_str("there is no such measure"),
            Self::UnknownSplit => f.write_str("the measure cannot be split that way"),
            Self::RepeatedSplit => f.write_str("a split is named twice"),
            Self::UnfitFilter => f.write_str("the measure cannot be narrowed that way"),
            Self::TooManyRows => f.write_str("the table would be too long"),
            Self::TooManyCards => write!(f, "more than {MOST_CARDS} cards were asked at once"),
        }
    }
}

impl std::error::Error for CardRefused {}

/// Why the engine itself failed, so that no card was answered.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnalyticsError {
    Unavailable(String),
}

impl fmt::Display for AnalyticsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(why) => write!(f, "the analytics engine is not available: {why}"),
        }
    }
}

impl std::error::Error for AnalyticsError {}
