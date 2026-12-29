use contract::{AnswerId, Help, Verdict};

use crate::error::BackendError;

/// What the learner gave as a reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Given {
    Text(String),
    /// The index of an option, counted from 0.
    Option(usize),
    /// "I do not know."
    Unknown,
}

/// What happens to a session. The id of an event that starts a sending is new.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Reply {
        id: AnswerId,
        given: Given,
        help: Help,
        taken_ms: u32,
    },
    Judge {
        id: AnswerId,
        knew: bool,
        taken_ms: u32,
    },
    Answered {
        id: AnswerId,
        result: Result<Verdict, BackendError>,
    },
    /// Send again what failed, unchanged.
    Retry,
    /// Take back what the program refused, to give it anew.
    Amend,
    /// Leave the card without counting it.
    Skip,
    Next,
}
