use std::sync::Arc;
use std::time::Duration;

use contract::{
    BookId, Code, DraftsRequest, NewQuestion, PageIndex, PageView, QuestionId, Quote, Scope,
};
use feature_drafts::{Draft, DraftsError};
use feature_library::{passage, quote};
use gateway_model::{Model, ModelError};
use tokio::time::{Instant, timeout, timeout_at};
use uuid::Uuid;

use crate::turns::Turns;
use crate::{Books, EngineError};

const LONGEST_REQUEST: Duration = Duration::from_secs(120);
const LONGEST_PROBE: Duration = Duration::from_secs(5);

/// Questions a model proposes about a passage. Nothing of them is saved.
#[derive(Clone)]
pub struct Drafts {
    books: Books,
    model: Option<Arc<dyn Model>>,
    turns: Turns,
}

impl Drafts {
    pub(crate) fn new(books: Books) -> Self {
        Self {
            books,
            model: None,
            turns: Turns::default(),
        }
    }

    pub(crate) fn asking(self, model: Arc<dyn Model>) -> Self {
        Self {
            model: Some(model),
            ..self
        }
    }

    pub async fn model_is_there(&self) -> bool {
        let Some(model) = &self.model else {
            return false;
        };
        let ready = timeout(LONGEST_PROBE, model.ready()).await;
        matches!(ready, Ok(Ok(())))
    }

    /// New questions about the passage, each with the sentences of its proof
    /// as its quote. Empty when the model gave no good one. One request at a
    /// time for each learner.
    pub async fn propose(
        &self,
        scope: &Scope,
        book: BookId,
        request: DraftsRequest,
    ) -> Result<Vec<NewQuestion>, EngineError> {
        let model = self.model.clone().ok_or_else(no_model)?;
        let busy = || EngineError::new(Code::Refused, "questions are already being written");
        let _turn = self.turns.take(*scope).ok_or_else(busy)?;
        let until = Instant::now() + LONGEST_REQUEST;
        let DraftsRequest {
            page,
            range,
            wanted,
        } = request;
        let opened = timeout_at(until, self.books.page(scope, book, page));
        let view = opened.await.map_err(|_| slow())??;
        let asked = passage(page, &view, range)?;
        let drafts = feature_drafts::Drafts::new(model);
        let mut made = Vec::new();
        match timeout_at(until, drafts.propose(&asked, wanted, &mut made)).await {
            Ok(done) => done?,
            Err(_) if made.is_empty() => return Err(slow()),
            Err(_) => {}
        }
        Ok(questions(book, page, &view, made))
    }
}

/// Each draft as a question to save. One whose proof cannot be quoted is left.
fn questions(book: BookId, page: PageIndex, view: &PageView, made: Vec<Draft>) -> Vec<NewQuestion> {
    let question = |draft: Draft| {
        Some(NewQuestion {
            id: QuestionId::from_uuid(Uuid::new_v4()),
            book,
            quotes: vec![quoted(page, view, &draft)?],
            content: draft.content,
        })
    };
    made.into_iter().filter_map(question).collect()
}

/// The sentences of the proof, or its own words when they are too long to save.
fn quoted(page: PageIndex, view: &PageView, draft: &Draft) -> Option<Quote> {
    let sentences = quote(page, view, draft.sentences);
    sentences.or_else(|_| quote(page, view, draft.words)).ok()
}

fn slow() -> EngineError {
    EngineError::new(Code::Unavailable, "the model took too long")
}

fn no_model() -> EngineError {
    EngineError::new(Code::NoModel, "no model is set up")
}

impl From<DraftsError> for EngineError {
    fn from(why: DraftsError) -> Self {
        let DraftsError::Model(why) = why;
        let (code, message) = match why {
            ModelError::Unreachable => {
                (Code::NoModel, "the model is not running or did not answer")
            }
            ModelError::Rejected { status: Some(404) } => {
                (Code::NoModel, "the model is not installed")
            }
            _ => (Code::Unavailable, "the model could not answer"),
        };
        Self::new(code, message)
    }
}
