use serde::{Deserialize, Serialize};

use crate::id::{BookId, HighlightId};
use crate::scope::Scope;

/// Something that happened, and whose data it happened to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub scope: Scope,
    pub kind: EventKind,
}

/// What happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum EventKind {
    BookAdded {
        book: BookId,
    },
    HighlightConfirmed {
        book: BookId,
        highlight: HighlightId,
    },
}
