use std::collections::BTreeMap;
use std::fmt;

use serde::de::IntoDeserializer;
use serde::de::value::{Error as NameError, StrDeserializer};
use serde::{Deserialize, Serialize};

use crate::card::Topic;
use crate::details::{Detail, Details, MOST_DETAIL_BYTES};
use crate::id::EntryId;
use crate::label::Label;
use crate::time::{OffsetError, Timestamp, UtcOffset};

/// The most topics of an entry.
pub const MOST_TOPICS: usize = 16;

const LONGEST_NAME_SHOWN: usize = 40;

/// Makes the closed list of kinds with the one name each is written with.
macro_rules! kinds {
    ($($kind:ident is $name:literal,)+) => {
        /// What happened. New kinds come with a new app.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum EntryKind {
            $(#[serde(rename = $name)] $kind,)+
        }

        impl EntryKind {
            pub const ALL: &[Self] = &[$(Self::$kind,)+];

            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$kind => $name,)+
                }
            }
        }
    };
}

kinds! {
    RoundStarted is "round-started",
    RoundEnded is "round-ended",
    QuestionShown is "question-shown",
    AnswerPicked is "answer-picked",
    AnswerChanged is "answer-changed",
    HelpOpened is "help-opened",
    Answered is "answered",
    SolutionLeft is "solution-left",
    Skipped is "skipped",
    Overruled is "overruled",
    Conceded is "conceded",
    PageRead is "page-read",
    FocusStarted is "focus-started",
    FocusPaused is "focus-paused",
    FocusEnded is "focus-ended",
    BreakStarted is "break-started",
    BreakEnded is "break-ended",
    FocusResumed is "focus-resumed",
}

impl EntryKind {
    /// `None` for a name this app does not know.
    pub fn from_name(name: &str) -> Option<Self> {
        let name: StrDeserializer<'_, NameError> = name.into_deserializer();
        Self::deserialize(name).ok()
    }
}

/// Why an entry was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryError {
    /// The name of the kind, cut short.
    UnknownKind(String),
    Offset(OffsetError),
    TooManyTopics,
    DetailsTooLarge,
    /// A field that is missing, not known or of another kind.
    Shape,
}

impl fmt::Display for EntryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownKind(name) => write!(f, "unknown kind of entry `{name}`"),
            Self::Offset(why) => why.fmt(f),
            Self::Shape => f.write_str("an entry has a field this app cannot read"),
            Self::TooManyTopics => write!(f, "an entry has more than {MOST_TOPICS} topics"),
            Self::DetailsTooLarge => write!(
                f,
                "the details of an entry take more than {MOST_DETAIL_BYTES} bytes"
            ),
        }
    }
}

impl std::error::Error for EntryError {}

/// What an entry is made of. `about` goes from the widest topic to the
/// narrowest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EntryParts {
    pub id: EntryId,
    pub at: Timestamp,
    pub offset_minutes: UtcOffset,
    pub kind: EntryKind,
    pub about: Vec<Topic>,
    pub details: Details,
}

/// One thing that happened in practice, as the screen saw it, within its
/// limits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "UncheckedEntry", into = "EntryParts")]
pub struct Entry(EntryParts);

impl Entry {
    pub fn new(parts: EntryParts) -> Result<Self, EntryError> {
        if parts.about.len() > MOST_TOPICS {
            return Err(EntryError::TooManyTopics);
        }
        Ok(Self(parts))
    }

    pub fn parts(&self) -> &EntryParts {
        &self.0
    }
}

impl From<Entry> for EntryParts {
    fn from(entry: Entry) -> Self {
        entry.0
    }
}

/// An entry as it arrives, before anything of it was checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct UncheckedEntry {
    pub(crate) id: EntryId,
    at: Timestamp,
    offset_minutes: i16,
    kind: String,
    about: Vec<Topic>,
    details: BTreeMap<Label, Detail>,
}

impl TryFrom<UncheckedEntry> for Entry {
    type Error = EntryError;

    fn try_from(raw: UncheckedEntry) -> Result<Self, EntryError> {
        let kind = EntryKind::from_name(&raw.kind).ok_or_else(|| {
            EntryError::UnknownKind(raw.kind.chars().take(LONGEST_NAME_SHOWN).collect())
        })?;
        Self::new(EntryParts {
            id: raw.id,
            at: raw.at,
            offset_minutes: UtcOffset::new(raw.offset_minutes).map_err(EntryError::Offset)?,
            kind,
            about: raw.about,
            details: Details::new(raw.details)?,
        })
    }
}
