use std::fmt;

use serde::{Deserialize, Serialize};

use crate::table::MOST_ROWS;

/// Why a count of rows was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowCountError;

impl fmt::Display for RowCountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a count of rows is not 1 to {MOST_ROWS}")
    }
}

impl std::error::Error for RowCountError {}

/// How many rows of a table a card asks for: 1 to [`MOST_ROWS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "usize", into = "usize")]
pub struct RowCount(usize);

impl RowCount {
    pub fn new(rows: usize) -> Result<Self, RowCountError> {
        if !(1..=MOST_ROWS).contains(&rows) {
            return Err(RowCountError);
        }
        Ok(Self(rows))
    }

    pub fn get(self) -> usize {
        self.0
    }
}

impl TryFrom<usize> for RowCount {
    type Error = RowCountError;

    fn try_from(rows: usize) -> Result<Self, RowCountError> {
        Self::new(rows)
    }
}

impl From<RowCount> for usize {
    fn from(count: RowCount) -> Self {
        count.0
    }
}

/// The few rows of a table that a card asks for, in this order: the rows with
/// the largest value first, or the rows with the newest fact first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Top {
    Most(RowCount),
    Last(RowCount),
}
