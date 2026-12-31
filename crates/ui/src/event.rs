use contract::{AnswerId, Help, Verdict};

use crate::error::BackendError;
use crate::keys::Action;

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
    /// Mark the option at this index, counted from 0. Nothing is sent.
    Pick(usize),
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
    /// "I was right", said of a wrong mark.
    Overrule {
        id: AnswerId,
        taken_ms: u32,
    },
    /// "I was wrong", said of a ruling of the AI.
    Concede {
        id: AnswerId,
        taken_ms: u32,
    },
}

impl Event {
    /// What `action` asks a session to do. `id`, `help` and `taken_ms` go with
    /// what is sent.
    pub fn of(action: Action, id: AnswerId, help: Help, taken_ms: u32) -> Self {
        let reply = |given| Self::Reply {
            id,
            given,
            help,
            taken_ms,
        };
        match action {
            Action::Choose(index) => reply(Given::Option(index)),
            Action::Unknown => reply(Given::Unknown),
            Action::Judge(knew) => Self::Judge { id, knew, taken_ms },
            Action::Skip => Self::Skip,
            Action::Next => Self::Next,
        }
    }
}
