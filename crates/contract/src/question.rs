use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::id::{BookId, QuestionId};
use crate::quote::Quote;
use crate::study::Origin;

/// Whether a question is being asked. Only `Active` ones are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QuestionState {
    Draft,
    Active,
    Suspended,
    Rejected,
}

/// A question to be saved. Its maker picks the id, so sending it twice counts
/// once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewQuestion {
    pub id: QuestionId,
    pub book: BookId,
    pub content: Content,
    pub quotes: Vec<Quote>,
}

/// A saved question, as a screen lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionCard {
    pub id: QuestionId,
    pub book: Option<BookId>,
    pub content: Content,
    pub quotes: Vec<Quote>,
    pub origin: Origin,
    pub state: QuestionState,
}

/// The questions of a book, and how many more could not be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookQuestions {
    pub cards: Vec<QuestionCard>,
    pub unreadable: u32,
}
