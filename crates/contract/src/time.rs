use std::fmt;

use serde::{Deserialize, Serialize};

/// A moment in UTC, in whole milliseconds since the start of 1970. Earlier
/// moments are negative. The caller reads the clock, never this type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(i64);

impl Timestamp {
    pub const fn from_millis(millis: i64) -> Self {
        Self(millis)
    }

    pub const fn as_millis(self) -> i64 {
        self.0
    }
}

/// The furthest a learner's clock stands from UTC.
pub const MOST_OFFSET_MINUTES: i16 = 14 * 60;

/// Why an offset was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffsetError {
    TooFar,
}

impl fmt::Display for OffsetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "an offset is over {MOST_OFFSET_MINUTES} minutes from UTC"
        )
    }
}

impl std::error::Error for OffsetError {}

/// How far a learner's clock stands from UTC, in minutes, east counted up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "i16", into = "i16")]
pub struct UtcOffset(i16);

impl UtcOffset {
    pub fn new(minutes: i16) -> Result<Self, OffsetError> {
        if !(-MOST_OFFSET_MINUTES..=MOST_OFFSET_MINUTES).contains(&minutes) {
            return Err(OffsetError::TooFar);
        }
        Ok(Self(minutes))
    }

    pub fn minutes(self) -> i16 {
        self.0
    }
}

impl TryFrom<i16> for UtcOffset {
    type Error = OffsetError;

    fn try_from(minutes: i16) -> Result<Self, OffsetError> {
        Self::new(minutes)
    }
}

impl From<UtcOffset> for i16 {
    fn from(offset: UtcOffset) -> Self {
        offset.0
    }
}
