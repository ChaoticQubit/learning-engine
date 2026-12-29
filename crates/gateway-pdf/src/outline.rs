use std::fmt;

use crate::{OutlineEntry, ValueError};

/// The most entries of an outline.
pub const MOST_ENTRIES: usize = 5_000;

/// The table of contents of a document, in reading order.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Outline {
    entries: Vec<OutlineEntry>,
}

impl Outline {
    /// The first entry is at level 0, and each is at most one level below the
    /// one before it.
    pub fn new(entries: Vec<OutlineEntry>) -> Result<Self, ValueError> {
        if entries.len() > MOST_ENTRIES {
            return Err(ValueError::TooManyEntries);
        }
        let mut deepest = 0;
        for (entry, made) in entries.iter().enumerate() {
            if made.level() > deepest {
                return Err(ValueError::SkippedLevel { entry });
            }
            deepest = made.level() + 1;
        }
        Ok(Self { entries })
    }

    pub fn entries(&self) -> &[OutlineEntry] {
        &self.entries
    }
}

impl fmt::Debug for Outline {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Outline")
            .field("entries", &self.entries.len())
            .finish()
    }
}
