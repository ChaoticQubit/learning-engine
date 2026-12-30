use async_trait::async_trait;
use contract::{
    AnswerId, BookId, ConceptId, Grade, HighlightId, Memory, Origin, Place, QuestionId,
    QuestionState, Quote, Reading, Scope, Timestamp,
};
use serde::{Deserialize, Serialize};

use crate::{NewJob, StoreError};

/// A question to study. `content` is JSON text in the shape that `format`
/// names, and a store looks inside neither. All but `state` is its content.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub id: QuestionId,
    pub book: Option<BookId>,
    pub format: String,
    pub content: String,
    pub origin: Origin,
    pub quotes: Vec<Quote>,
    pub state: QuestionState,
    /// The mark of the learner that the question came from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<HighlightId>,
}

impl Question {
    /// Where the question stands in its book: the start of its first quote.
    pub fn place(&self) -> Option<Place> {
        self.quotes.first().map(|quote| Place {
            page: quote.page,
            character: quote.range.start(),
        })
    }
}

/// What a count of the questions of a part of a book needs of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacedQuestion {
    /// `None` for a question without a quote.
    pub place: Option<Place>,
    pub state: QuestionState,
    /// `None` until a memory is recorded.
    pub due: Option<Timestamp>,
}

/// The places of a book from `from` up to, but not with, `to`, which is
/// `None` at the end of the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub from: Place,
    pub to: Option<Place>,
}

/// What is chosen of one book: the questions that stand in `spans`, or with
/// `None` all of them, also those without a place. With `marked` only those of
/// them that name a mark the learner keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub book: BookId,
    pub spans: Option<Vec<Span>>,
    pub marked: bool,
}

/// The first questions of a round. `total` counts the active questions of the
/// choice and `due` those of them that are due.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawn {
    pub questions: Vec<Question>,
    pub total: u32,
    pub due: u32,
}

/// Who decided the grade of an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Grader {
    Exact,
    Model,
    Learner,
}

/// One answer a learner gave. Rows of this log are only ever added.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub id: AnswerId,
    pub question: QuestionId,
    pub concept: Option<ConceptId>,
    pub reply: String,
    pub grade: Grade,
    pub grader: Grader,
    pub taken_ms: u32,
    pub at: Timestamp,
    /// What a model said, on a row whose grader is [`Grader::Model`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading: Option<Reading>,
}

/// Questions, answers and what a learner remembers. A write repeated with the
/// same id and content changes nothing; other content is `Duplicate`. Ids are
/// unique for everyone: another learner's is `Duplicate` when a call would create
/// it, else unknown. A question's book is not checked: books are kept elsewhere.
#[async_trait]
pub trait StudyStore: Send + Sync {
    /// Saves all new questions and the `announce` jobs together, or nothing.
    /// A known question keeps its stored `state`. The first of the
    /// same question twice counts; one id with two contents is `Duplicate`. `announce` is not content,
    /// and a call that changes nothing saves no jobs.
    async fn add_questions(
        &self,
        scope: &Scope,
        questions: &[Question],
        announce: &[NewJob],
    ) -> Result<(), StoreError>;

    /// `None` for an id the learner does not have.
    async fn question(&self, scope: &Scope, id: QuestionId)
    -> Result<Option<Question>, StoreError>;

    /// `NotFound` for an unknown question.
    async fn set_state(
        &self,
        scope: &Scope,
        id: QuestionId,
        state: QuestionState,
    ) -> Result<(), StoreError>;

    /// Names `mark` on a question that names none, and says whether it did:
    /// only for a mark the learner has of the book of the question. Nothing
    /// else of the question changes.
    async fn tie_mark(
        &self,
        scope: &Scope,
        question: QuestionId,
        mark: HighlightId,
    ) -> Result<bool, StoreError>;

    /// The learner's questions of `book`, in any state, by id. An unknown book
    /// gives an empty list.
    async fn questions(&self, scope: &Scope, book: BookId) -> Result<Vec<Question>, StoreError>;

    /// The learner's questions of `book`, in any state, by place and then id,
    /// those without a place first. An unknown book gives an empty list.
    async fn question_places(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<PlacedQuestion>, StoreError>;

    /// At most `limit` active questions. First those with a memory due at `now`
    /// or before, by due time, then id. Then those with no memory, by id, also
    /// ones answered only with `Unsure`.
    async fn due(
        &self,
        scope: &Scope,
        now: Timestamp,
        limit: u32,
    ) -> Result<Vec<Question>, StoreError>;

    /// At most `limit` active questions of `chosen`. First those that are due,
    /// in the order of `due`. Then the others, weakest first: the larger the
    /// share of the wait from the last answer that was not `Unsure` to the due
    /// time that is over at `now`, the earlier, then by due time and id. An
    /// empty `chosen` is all the learner has and holds only what is due.
    /// Parts and spans may overlap: a question counts once.
    async fn round(
        &self,
        scope: &Scope,
        chosen: &[Part],
        now: Timestamp,
        limit: u32,
    ) -> Result<Drawn, StoreError>;

    /// `None` until a memory is recorded. `NotFound` for an unknown question.
    async fn memory(
        &self,
        scope: &Scope,
        question: QuestionId,
    ) -> Result<Option<Memory>, StoreError>;

    /// Saves the log row and `memory` together, or neither; `None` keeps the
    /// memory. A known answer changes nothing, as `memory` is not its content,
    /// so an old repeat cannot turn memory back. Any question state will do.
    /// `NotFound` for an unknown question, also when the answer is known.
    async fn record_answer(
        &self,
        scope: &Scope,
        answer: &Answer,
        memory: Option<Memory>,
    ) -> Result<(), StoreError>;

    /// By `at`, then id. `NotFound` for an unknown question.
    async fn answers(&self, scope: &Scope, question: QuestionId)
    -> Result<Vec<Answer>, StoreError>;
}
