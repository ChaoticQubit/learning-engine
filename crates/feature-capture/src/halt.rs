use std::fmt;

use gateway_store::StoreError;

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
            why => Self::Failed(why.to_string()),
        }
    }
}

impl Halt {
    pub(crate) fn failed(why: impl fmt::Display) -> Self {
        Self::Failed(why.to_string())
    }
}
