use std::fmt;

use crate::piece::{MOST_PIECES, MOST_TEXT, MOST_TOPICS};
use crate::query::{MOST_HITS, MOST_KINDS, MOST_QUERY};

/// Why an index refused a call or could not finish it. A refused call changes
/// nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SearchError {
    TooManyPieces,
    TextTooLong,
    QueryTooLong,
    TooManyTopics,
    TooManyKinds,
    HitCount,
    Unavailable(String),
}

impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyPieces => write!(f, "more than {MOST_PIECES} pieces at once"),
            Self::TextTooLong => write!(f, "a piece has more than {MOST_TEXT} letters"),
            Self::QueryTooLong => write!(f, "a search has more than {MOST_QUERY} letters"),
            Self::TooManyTopics => write!(f, "more than {MOST_TOPICS} topics"),
            Self::TooManyKinds => write!(f, "more than {MOST_KINDS} kinds"),
            Self::HitCount => write!(f, "a search asks for 1 to {MOST_HITS} hits"),
            Self::Unavailable(why) => write!(f, "the search index is not available: {why}"),
        }
    }
}

impl std::error::Error for SearchError {}
