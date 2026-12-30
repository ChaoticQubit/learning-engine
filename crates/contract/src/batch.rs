use std::fmt;

use serde::Deserialize;

use crate::entry::{Entry, EntryError, UncheckedEntry};
use crate::id::EntryId;

/// The most entries a screen sends at once.
pub const MOST_ENTRIES: usize = 200;

/// One entry of a batch that was not taken, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub id: EntryId,
    pub why: EntryError,
}

/// One entry of a batch as it arrives. One that cannot be read still has to say
/// which it is.
#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum Sent {
    Whole(UncheckedEntry),
    Other { id: EntryId },
}

impl Sent {
    fn checked(self) -> Result<Entry, Refusal> {
        let (id, read) = match self {
            Self::Whole(raw) => (raw.id, Entry::try_from(raw)),
            Self::Other { id } => (id, Err(EntryError::Shape)),
        };
        read.map_err(|why| Refusal { id, why })
    }
}

/// A list of entries as it arrives. A wrong entry is set apart and the others
/// stay. One without an id refuses the whole list.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Vec<Sent>")]
pub struct Batch {
    entries: Vec<Entry>,
    refused: Vec<Refusal>,
}

impl Batch {
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn refused(&self) -> &[Refusal] {
        &self.refused
    }
}

/// Why a batch was refused whole.
#[derive(Debug)]
pub(crate) struct TooManyEntries;

impl fmt::Display for TooManyEntries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a batch has more than {MOST_ENTRIES} entries")
    }
}

impl TryFrom<Vec<Sent>> for Batch {
    type Error = TooManyEntries;

    fn try_from(sent: Vec<Sent>) -> Result<Self, TooManyEntries> {
        if sent.len() > MOST_ENTRIES {
            return Err(TooManyEntries);
        }
        let mut batch = Self {
            entries: Vec::new(),
            refused: Vec::new(),
        };
        for one in sent {
            match one.checked() {
                Ok(entry) => batch.entries.push(entry),
                Err(refusal) => batch.refused.push(refusal),
            }
        }
        Ok(batch)
    }
}
