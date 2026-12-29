use std::fmt;

/// Why a store refused a call or could not finish it. A refused call changes
/// nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StoreError {
    NotFound,
    /// The id, or the hash of a book, is already in use for something else.
    Duplicate,
    Unavailable(String),
    /// A saved value does not parse. The text says which one, never what it
    /// holds. `take` instead makes a damaged job `Failed` and goes on to the next.
    Corrupt(String),
    ClaimLost,
    /// The database was written by a newer app.
    TooNew {
        found: u32,
        known: u32,
    },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("not found"),
            Self::Duplicate => f.write_str("already saved with other content"),
            Self::Unavailable(why) => write!(f, "the database is not available: {why}"),
            Self::Corrupt(why) => write!(f, "the database is damaged: {why}"),
            Self::ClaimLost => f.write_str("the claim on the job is lost"),
            Self::TooNew { found, known } => write!(
                f,
                "the database has version {found}, and this app knows up to {known}"
            ),
        }
    }
}

impl std::error::Error for StoreError {}

/// Text that is not 64 small hex digits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidContentHash {
    pub text: String,
}

impl fmt::Display for InvalidContentHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid content hash {:?}: use 64 small hex digits",
            self.text
        )
    }
}

impl std::error::Error for InvalidContentHash {}
