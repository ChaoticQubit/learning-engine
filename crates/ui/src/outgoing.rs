use contract::{AnswerId, Judgement, QuestionId, Reply};

use crate::backend::Backend;
use crate::event::Event;

/// What a session has on its way to the program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outgoing {
    Reply(Reply),
    Judgement(Judgement),
    /// Asks the AI about the saved reply `answer`.
    Ruling {
        question: QuestionId,
        answer: AnswerId,
    },
}

impl Outgoing {
    pub fn id(&self) -> AnswerId {
        match self {
            Self::Reply(reply) => reply.id,
            Self::Judgement(said) => said.id,
            Self::Ruling { answer, .. } => *answer,
        }
    }
}

/// Sends `outgoing` and gives the event that tells the session what came of it.
pub async fn send(backend: &dyn Backend, outgoing: &Outgoing) -> Event {
    let result = match outgoing {
        Outgoing::Reply(reply) => backend.answer(reply).await,
        Outgoing::Judgement(said) => backend.judge(said).await,
        Outgoing::Ruling { question, answer } => backend.ask_judge(*question, *answer).await,
    };
    Event::Answered {
        id: outgoing.id(),
        result,
    }
}
