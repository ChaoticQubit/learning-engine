use std::fmt;

use gateway_pdf::PdfError;
use gateway_store::StoreError;

/// What kind of failure a screen is told about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    NotFound,
    Refused,
    TooLarge,
    BadFile,
    Locked,
    NotReadable,
    Unavailable,
    Internal,
}

impl Code {
    /// The fixed word a screen reads.
    pub const fn name(self) -> &'static str {
        match self {
            Self::NotFound => "not-found",
            Self::Refused => "refused",
            Self::TooLarge => "too-large",
            Self::BadFile => "bad-file",
            Self::Locked => "locked",
            Self::NotReadable => "not-readable",
            Self::Unavailable => "unavailable",
            Self::Internal => "internal",
        }
    }
}

/// Why a call did nothing. The message holds no book text, path or SQL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineError {
    pub code: Code,
    pub message: String,
}

impl EngineError {
    pub(crate) fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub(crate) fn internal() -> Self {
        Self::new(Code::Internal, "the app could not finish this")
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code.name(), self.message)
    }
}

impl std::error::Error for EngineError {}

impl From<&StoreError> for EngineError {
    /// The text of a store error can hold what the database said, so none of it
    /// is passed on.
    fn from(why: &StoreError) -> Self {
        let (code, message) = match why {
            StoreError::NotFound => (Code::NotFound, "not found"),
            StoreError::Duplicate => (Code::Refused, "already saved with other content"),
            StoreError::Unavailable(_) => (Code::Unavailable, "the database is not available"),
            StoreError::TooNew { .. } => (Code::Unavailable, "the data is of a newer app"),
            StoreError::Corrupt(_) => (Code::Internal, "the database is damaged"),
            _ => return Self::internal(),
        };
        Self::new(code, message)
    }
}

impl From<StoreError> for EngineError {
    fn from(why: StoreError) -> Self {
        Self::from(&why)
    }
}

impl From<&PdfError> for EngineError {
    fn from(why: &PdfError) -> Self {
        let code = match why {
            PdfError::Damaged => Code::BadFile,
            PdfError::Locked => Code::Locked,
            PdfError::NoSuchPage { .. } => Code::NotFound,
            PdfError::PageTooLarge => Code::TooLarge,
            PdfError::Failed => Code::NotReadable,
            _ => return Self::internal(),
        };
        Self::new(code, why.to_string())
    }
}
