use std::sync::Arc;

use contract::{
    BookId, BookScore, Code, Judgement, Reply, Round, RoundRequest, Scope, StudyCards, Verdict,
};
use feature_judge::Judge;
use feature_library::Library;
use feature_study::StudyError;
use gateway_model::Model;
use gateway_store::Store;

use crate::fallback::Fallback;
use crate::lines::Lines;
use crate::warming::Warming;
use crate::{Clock, EngineError};

const CARDS_OF_A_ROUND: u32 = 20;

/// What is due and how the answers went.
#[derive(Clone)]
pub struct Study {
    pub(crate) inner: Arc<feature_study::Study>,
    pub(crate) clock: Arc<dyn Clock>,
    store: Arc<dyn Store>,
    library: Arc<Library>,
    pub(crate) judge: Option<Judge>,
    judging: Option<Arc<dyn Model>>,
    /// Who is having an answer ruled on.
    pub(crate) rulings: Lines,
    /// Who is saving an answer: what is read of the log stays true until saved.
    pub(crate) saving: Lines,
    warming: Warming,
}

impl Study {
    pub(crate) fn new(store: Arc<dyn Store>, clock: Arc<dyn Clock>, library: Arc<Library>) -> Self {
        Self {
            inner: Arc::new(feature_study::Study::new(store.clone())),
            clock,
            store,
            library,
            judge: None,
            judging: None,
            rulings: Lines::default(),
            saving: Lines::default(),
            warming: Warming::default(),
        }
    }

    pub(crate) fn judging(self, model: Arc<dyn Model>) -> Self {
        Self {
            judge: Some(Judge::new(model.clone())),
            judging: Some(model),
            ..self
        }
    }

    pub(crate) fn judging_first(self, model: Arc<dyn Model>) -> Self {
        match self.judging.clone() {
            Some(spare) => self.judging(Arc::new(Fallback::new(model, spare))),
            None => self.judging(model),
        }
    }

    pub async fn answer(&self, scope: &Scope, reply: &Reply) -> Result<Verdict, EngineError> {
        let _saving = self.saving.wait(*scope).await;
        let verdict = self.inner.answer(scope, self.clock.now(), reply).await?;
        self.warming.keep(*scope, self.judge.as_ref());
        Ok(verdict)
    }

    pub async fn cards(&self, scope: &Scope, limit: u32) -> Result<StudyCards, EngineError> {
        let cards = self.inner.cards(scope, self.clock.now(), limit).await?;
        self.warming
            .opened(*scope, &cards.cards, self.judge.as_ref());
        Ok(cards)
    }

    /// The cards of what the learner chose to practise now.
    pub async fn round(&self, scope: &Scope, asked: &RoundRequest) -> Result<Round, EngineError> {
        let chosen = self.library.parts(scope, &asked.scope).await?;
        let limit = asked.limit.unwrap_or(CARDS_OF_A_ROUND);
        let now = self.clock.now();
        let round = self.inner.round(scope, now, &chosen, limit).await?;
        self.warming
            .opened(*scope, &round.cards, self.judge.as_ref());
        Ok(round)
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
