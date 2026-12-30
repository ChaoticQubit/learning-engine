use std::fmt;

use gateway_store::StoreError;
use tokio::task::JoinError;

/// Why a run ended before its video was read to the end.
#[derive(Debug)]
pub(crate) enum Halt {
    /// Somebody else holds the job now. Nothing more is written.
    Lost,
    /// The learner stopped the video.
    Stopped,
    /// The video or its book was removed.
    Gone,
    /// What went wrong, with no text of the book or the video in it.
    Failed(String),
}

impl From<StoreError> for Halt {
    fn from(why: StoreError) -> Self {
        match why {
            StoreError::ClaimLost => Self::Lost,
            StoreError::Unavailable(_) => Self::Failed("the database is not available".to_owned()),
            _ => Self::Failed("the database refused a step of the reading".to_owned()),
        }
    }
}

impl Halt {
    /// A step that broke off. What it says on the way out can hold text of a
    /// page, so none of it is kept.
    pub(crate) fn crashed(_: JoinError) -> Self {
        Self::Failed("a step of the reading broke off".to_owned())
    }

    pub(crate) fn failed(why: impl fmt::Display) -> Self {
        Self::Failed(why.to_string())
    }
}
