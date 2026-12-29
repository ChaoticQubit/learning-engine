use std::sync::Arc;
use std::time::Duration;

use contract::{BookId, Code, DraftsRequest, NewQuestion, QuestionId, Scope};
use feature_drafts::DraftsError;
use gateway_model::{Model, ModelError};
use tokio::time::timeout;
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

    /// New questions about the passage, each with it as its quote. Empty when
    /// the model gave no good one. One request at a time for each learner.
    pub async fn propose(
        &self,
        scope: &Scope,
        book: BookId,
        request: DraftsRequest,
    ) -> Result<Vec<NewQuestion>, EngineError> {
        let model = self.model.clone().ok_or_else(no_model)?;
        let busy = || EngineError::new(Code::Refused, "questions are already being written");
        let _turn = self.turns.take(*scope).ok_or_else(busy)?;
        let made = timeout(LONGEST_REQUEST, self.made(model, scope, book, request)).await;
        let slow = |_| EngineError::new(Code::Unavailable, "the model took too long");
        made.map_err(slow)?
    }

    async fn made(
        &self,
        model: Arc<dyn Model>,
        scope: &Scope,
        book: BookId,
        request: DraftsRequest,
    ) -> Result<Vec<NewQuestion>, EngineError> {
        let DraftsRequest {
            page,
            range,
            wanted,
        } = request;
        let quote = self.books.quote(scope, book, page, range).await?;
        let drafts = feature_drafts::Drafts::new(model);
        let contents = drafts.propose(&quote, wanted).await?;
        let new = |content| NewQuestion {
            id: QuestionId::from_uuid(Uuid::new_v4()),
            book,
            content,
            quotes: vec![quote.clone()],
        };
        Ok(contents.into_iter().map(new).collect())
    }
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
