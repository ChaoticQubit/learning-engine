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

/// A list of entries as it arrives. A wrong entry is set apart and the others
/// stay.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Vec<UncheckedEntry>")]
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

impl TryFrom<Vec<UncheckedEntry>> for Batch {
    type Error = TooManyEntries;

    fn try_from(sent: Vec<UncheckedEntry>) -> Result<Self, TooManyEntries> {
        if sent.len() > MOST_ENTRIES {
            return Err(TooManyEntries);
        }
        let mut batch = Self {
            entries: Vec::new(),
            refused: Vec::new(),
        };
        for raw in sent {
            let id = raw.id;
            match Entry::try_from(raw) {
                Ok(entry) => batch.entries.push(entry),
                Err(why) => batch.refused.push(Refusal { id, why }),
            }
        }
        Ok(batch)
    }
}
