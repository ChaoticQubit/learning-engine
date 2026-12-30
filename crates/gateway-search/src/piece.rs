use contract::{Label, PieceId, Topic};

use crate::SearchError;

/// The most pieces put at once.
pub const MOST_PIECES: usize = 1_000;
/// The most letters of one piece.
pub const MOST_TEXT: usize = 20_000;
/// The most topics of a piece or of a search.
pub const MOST_TOPICS: usize = 8;

/// One thing that can be found again. `topics` go from the widest to the
/// narrowest, as those of an event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub id: PieceId,
    pub kind: Label,
    pub topics: Vec<Topic>,
    pub language: Option<Label>,
    pub text: String,
}

/// Pieces that are within the limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch(Vec<Piece>);

impl Batch {
    pub fn new(pieces: Vec<Piece>) -> Result<Self, SearchError> {
        if pieces.len() > MOST_PIECES {
            return Err(SearchError::TooManyPieces);
        }
        if pieces.iter().any(|piece| piece.topics.len() > MOST_TOPICS) {
            return Err(SearchError::TooManyTopics);
        }
        if pieces.iter().any(|piece| is_long(&piece.text, MOST_TEXT)) {
            return Err(SearchError::TextTooLong);
        }
        Ok(Self(pieces))
    }

    pub fn pieces(&self) -> &[Piece] {
        &self.0
    }
}

pub(crate) fn is_long(text: &str, most: usize) -> bool {
    text.chars().nth(most).is_some()
}
