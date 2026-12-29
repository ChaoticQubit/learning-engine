use std::fmt;

use contract::ErrorBody;

/// Why a call to the program gave no result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackendError {
    /// The program answered, and said no.
    Answered(ErrorBody),
    /// No answer arrived, so what was sent may or may not have been saved.
    NotThere,
}

impl fmt::Display for BackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answered(body) => f.write_str(&body.message),
            Self::NotThere => f.write_str("the program is not there"),
        }
    }
}

impl std::error::Error for BackendError {}
