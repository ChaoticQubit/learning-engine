use serde::{Deserialize, Serialize};

use crate::batch::Refusal;
use crate::entry::Entry;
use crate::id::EntryId;
use crate::time::Timestamp;

/// An entry that was not saved, and why in words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefusedEntry {
    pub id: EntryId,
    pub why: String,
}

impl From<&Refusal> for RefusedEntry {
    fn from(refusal: &Refusal) -> Self {
        Self {
            id: refusal.id,
            why: refusal.why.to_string(),
        }
    }
}

/// What became of a batch. An entry that is not named here is saved.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakenBatch {
    pub refused: Vec<RefusedEntry>,
}

/// An entry of the log, with the time of the server at which it first arrived
/// beside what the screen said.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptEntry {
    pub entry: Entry,
    pub received: Timestamp,
}

/// A part of the log in the order of saving. Read on after `next` until it is
/// `None`. `skipped` counts entries of a kind this app does not know.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogPage {
    pub entries: Vec<KeptEntry>,
    pub skipped: u32,
    pub next: Option<u64>,
}
