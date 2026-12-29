use std::sync::Arc;

use contract::{BookId, BookScore, Code, Judgement, Reply, Scope, StudyCards, Verdict};
use feature_judge::Judge;
use feature_study::StudyError;
use gateway_model::Model;
use gateway_store::Store;

use crate::lines::Lines;
use crate::{Clock, EngineError};

/// What is due and how the answers went.
#[derive(Clone)]
pub struct Study {
    pub(crate) inner: Arc<feature_study::Study>,
    pub(crate) clock: Arc<dyn Clock>,
    store: Arc<dyn Store>,
    pub(crate) judge: Option<Judge>,
    /// Who is having an answer ruled on.
    pub(crate) rulings: Lines,
    /// Who is saving an answer: what is read of the log stays true until saved.
    pub(crate) saving: Lines,
}

impl Study {
    pub(crate) fn new(store: Arc<dyn Store>, clock: Arc<dyn Clock>) -> Self {
        Self {
            inner: Arc::new(feature_study::Study::new(store.clone())),
            clock,
            store,
            judge: None,
            rulings: Lines::default(),
            saving: Lines::default(),
        }
    }

    pub(crate) fn judging(self, model: Arc<dyn Model>) -> Self {
        Self {
            judge: Some(Judge::new(model)),
            ..self
        }
    }

    pub async fn answer(&self, scope: &Scope, reply: &Reply) -> Result<Verdict, EngineError> {
        let _saving = self.saving.wait(*scope).await;
        Ok(self.inner.answer(scope, self.clock.now(), reply).await?)
    }

    pub async fn cards(&self, scope: &Scope, limit: u32) -> Result<StudyCards, EngineError> {
        Ok(self.inner.cards(scope, self.clock.now(), limit).await?)
    }

    pub async fn score(&self, scope: &Scope, book: BookId) -> Result<BookScore, EngineError> {
        if self.store.book(scope, book).await?.is_none() {
            return Err(StudyError::NotFound.into());
        }
        Ok(self.inner.score(scope, self.clock.now(), book).await?)
    }

    pub async fn judge(&self, scope: &Scope, said: &Judgement) -> Result<Verdict, EngineError> {
        let _saving = self.saving.wait(*scope).await;
        Ok(self.inner.judge(scope, self.clock.now(), said).await?)
    }
}

impl From<StudyError> for EngineError {
    fn from(why: StudyError) -> Self {
        let code = match &why {
            StudyError::Storage(why) => return why.into(),
            StudyError::NotFound => Code::NotFound,
            StudyError::Refused(_) => Code::Refused,
            StudyError::BadQuestion(_) => Code::NotReadable,
        };
        Self::new(code, why.to_string())
    }
}
