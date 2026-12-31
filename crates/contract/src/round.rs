use serde::{Deserialize, Serialize};

use crate::id::BookId;
use crate::session::StudyCard;

/// A book, or one of its sections with all that is below it. `section` is the
/// `number` of a [`crate::Section`]. With `marked` only the questions there
/// that name a kept mark of the learner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chosen {
    pub book: BookId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub marked: bool,
}

/// What the learner chose to practise. Empty means everything that is due.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StudyScope(pub Vec<Chosen>);

/// Asks for the cards of a round. Without `limit` it holds 20 at most.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoundRequest {
    pub scope: StudyScope,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// The cards of a round. `total` counts the questions of the choice that can
/// be asked and `due` those of them that are due; both take in `left_out`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Round {
    pub cards: Vec<StudyCard>,
    /// Questions passed over because their content cannot be read.
    pub left_out: u32,
    pub total: u32,
    pub due: u32,
}
