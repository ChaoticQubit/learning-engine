use std::sync::Arc;

use contract::{BookId, BookQuestions, Code, NewQuestion, QuestionCard, QuestionId, Scope};
use feature_questions::QuestionsError;
use gateway_store::Store;

use crate::EngineError;

/// The questions of each learner.
#[derive(Clone)]
pub struct Questions {
    inner: Arc<feature_questions::Questions>,
}

impl Questions {
    pub(crate) fn new(store: Arc<dyn Store>) -> Self {
        Self {
            inner: Arc::new(feature_questions::Questions::new(store)),
        }
    }

    pub async fn add(&self, scope: &Scope, new: NewQuestion) -> Result<QuestionCard, EngineError> {
        Ok(self.inner.add(scope, new).await?)
    }

    pub async fn of_book(&self, scope: &Scope, book: BookId) -> Result<BookQuestions, EngineError> {
        Ok(self.inner.of_book(scope, book).await?)
    }

    pub async fn accept(&self, scope: &Scope, id: QuestionId) -> Result<(), EngineError> {
        Ok(self.inner.accept(scope, id).await?)
    }

    pub async fn reject(&self, scope: &Scope, id: QuestionId) -> Result<(), EngineError> {
        Ok(self.inner.reject(scope, id).await?)
    }

    pub async fn replace(
        &self,
        scope: &Scope,
        old: QuestionId,
        new: NewQuestion,
    ) -> Result<QuestionCard, EngineError> {
        Ok(self.inner.replace(scope, old, new).await?)
    }

    pub async fn restore(&self, scope: &Scope, id: QuestionId) -> Result<(), EngineError> {
        Ok(self.inner.restore(scope, id).await?)
    }
}

impl From<QuestionsError> for EngineError {
    fn from(why: QuestionsError) -> Self {
        let code = match &why {
            QuestionsError::Storage(why) => return why.into(),
            QuestionsError::NotFound => Code::NotFound,
            QuestionsError::Refused(_) | QuestionsError::BadContent(_) => Code::Refused,
        };
        Self::new(code, why.to_string())
    }
}
