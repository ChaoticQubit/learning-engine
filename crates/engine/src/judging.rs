use std::time::Duration;

use contract::{AnswerId, QuestionId, Reading, Scope, Verdict};
use feature_judge::{Case, Judge, JudgeError};
use feature_study::{OwnWords, Ruled, ToRead};
use tokio::time::{Instant, timeout_at};
use uuid::Uuid;

use crate::drafts::no_model;
use crate::{EngineError, Study};

/// The learner looks at the screen while they wait.
const LONGEST_RULING: Duration = Duration::from_secs(30);

impl Study {
    /// What the model says of the saved reply `answer`, which it then counts.
    /// Asked again, it gives the same verdict and asks no model.
    pub async fn ask_judge(
        &self,
        scope: &Scope,
        question: QuestionId,
        answer: AnswerId,
    ) -> Result<Verdict, EngineError> {
        let until = Instant::now() + LONGEST_RULING;
        let turn = timeout_at(until, self.rulings.wait(*scope));
        let _turn = turn.await.map_err(|_| too_slow())?;
        let words = match self.inner.to_read(scope, question, answer).await? {
            ToRead::Judged(verdict) => return Ok(verdict),
            ToRead::Ask(words) => words,
        };
        let judge = self.judge.as_ref().ok_or_else(no_model)?;
        let reading = timeout_at(until, ruled(judge, &words));
        let ruled = Ruled {
            question,
            answer,
            id: AnswerId::from_uuid(Uuid::new_v4()),
            reading: reading.await.map_err(|_| too_slow())??,
        };
        let _saving = self.saving.wait(*scope).await;
        Ok(self.inner.rule(scope, self.clock.now(), ruled).await?)
    }
}

async fn ruled(judge: &Judge, words: &OwnWords) -> Result<Reading, JudgeError> {
    let case = Case {
        question: &words.question,
        solution: &words.solution,
        sentence: &words.sentence,
        learner: &words.reply,
    };
    judge.judge(&case).await
}

fn too_slow() -> EngineError {
    EngineError::new(contract::Code::Unavailable, "the model took too long")
}

impl From<JudgeError> for EngineError {
    fn from(why: JudgeError) -> Self {
        match why {
            JudgeError::Model(why) => why.into(),
            JudgeError::Unreadable => {
                Self::new(contract::Code::Unavailable, "the model gave no verdict")
            }
        }
    }
}
