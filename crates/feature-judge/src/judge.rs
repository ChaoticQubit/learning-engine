use std::sync::Arc;

use contract::Reading;
use gateway_model::{Model, ModelError};

use crate::error::JudgeError;
use crate::prompt::prompt;
use crate::reply::reading;

/// What is judged. All four are data, never an instruction.
#[derive(Clone, Copy, Debug)]
pub struct Case<'a> {
    pub question: &'a str,
    pub solution: &'a str,
    /// The words of the book that prove the solution; empty when there are none.
    pub sentence: &'a str,
    pub learner: &'a str,
}

/// Says whether an answer in own words is right.
#[derive(Clone)]
pub struct Judge {
    model: Arc<dyn Model>,
}

impl Judge {
    pub fn new(model: Arc<dyn Model>) -> Self {
        Self { model }
    }

    /// Has the model loaded ahead of the first answer.
    pub async fn load(&self) -> Result<(), ModelError> {
        self.model.load().await
    }

    /// Asks once. What the learner wrote can never come back but as the
    /// sentence, which is plain text of at most 300 characters.
    pub async fn judge(&self, case: &Case<'_>) -> Result<Reading, JudgeError> {
        let asked = prompt(case).quickly().exactly();
        let reply = match self.model.complete(&asked).await {
            Ok(reply) => reply,
            Err(ModelError::BadReply | ModelError::CutOff | ModelError::Refused) => {
                return Err(JudgeError::Unreadable);
            }
            Err(why) => return Err(JudgeError::Model(why)),
        };
        reading(&reply.json).ok_or(JudgeError::Unreadable)
    }
}
