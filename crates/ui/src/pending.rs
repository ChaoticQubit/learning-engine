use contract::{Ask, Code, Grade, Verdict};

use crate::error::BackendError;
use crate::event::Given;
use crate::outgoing::Outgoing;
use crate::phase::Phase;

/// What is being sent, and the verdict to go back to if that is given up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    pub outgoing: Outgoing,
    pub back: Option<Back>,
}

/// The verdict a judgement was said about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Back {
    Unsure(Verdict),
    Shown(Verdict),
}

/// The reply as the program reads it; `None` if it does not fit the question.
/// A choice is sent as the index of its option, "I do not know" as blank.
pub(crate) fn reply_text(ask: &Ask, given: Given) -> Option<String> {
    match (ask, given) {
        (_, Given::Unknown) => Some(String::new()),
        (Ask::Choice { options, .. }, Given::Option(index)) => {
            (index < options.len()).then(|| index.to_string())
        }
        (Ask::Choice { .. }, Given::Text(_)) | (_, Given::Option(_)) => None,
        (_, Given::Text(text)) => (!text.trim().is_empty()).then_some(text),
    }
}

pub(crate) fn answered(pending: &Pending, result: Result<Verdict, BackendError>) -> Phase {
    match result {
        Ok(verdict) if verdict.grade == Grade::Unsure => Phase::Unsure(verdict),
        Ok(verdict) => Phase::Shown(verdict),
        Err(why) => Phase::Failed(pending.clone(), why),
    }
}

/// Whether the program said so clearly that it kept nothing.
pub(crate) fn was_not_saved(why: &BackendError) -> bool {
    let BackendError::Answered(body) = why else {
        return false;
    };
    matches!(
        body.code,
        Code::NotFound
            | Code::Refused
            | Code::TooLarge
            | Code::BadRequest
            | Code::WrongContentType
            | Code::NotAllowed
    )
}
