use std::fmt;
use std::time::Duration;

/// Why a request gave no reply. A provider's own words may quote the book or
/// a key, and a job keeps its error, so no variant carries them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelError {
    Refused,
    /// The reply hit `most_tokens`.
    CutOff,
    /// The reply was not JSON or broke the shape.
    BadReply,
    Busy {
        wait: Option<Duration>,
    },
    Unreachable,
    KeyRefused,
    NoCredit,
    /// Any other refusal of the request.
    Rejected {
        status: Option<u16>,
    },
}

impl ModelError {
    /// Whether the same request can succeed later.
    pub fn can_retry(&self) -> bool {
        matches!(self, Self::BadReply | Self::Busy { .. } | Self::Unreachable)
    }
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused => f.write_str("the model declined for safety reasons"),
            Self::CutOff => f.write_str("the reply was cut off at its token limit"),
            Self::BadReply => f.write_str("the reply was not JSON of the asked shape"),
            Self::Busy { .. } => f.write_str("the provider is busy"),
            Self::Unreachable => f.write_str("the provider could not be reached in time"),
            Self::KeyRefused => f.write_str("the key was refused"),
            Self::NoCredit => f.write_str("the account has no credit"),
            Self::Rejected { status: None } => f.write_str("the request was rejected"),
            Self::Rejected { status: Some(code) } => {
                write!(f, "the request was rejected with status {code}")
            }
        }
    }
}

impl std::error::Error for ModelError {}

/// Why a shape or a prompt was refused. No message repeats what was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptError {
    Empty(&'static str),
    Blank(&'static str),
    Repeated(&'static str),
    BadName,
    TooDeep,
    NotAnObject,
    NoTokens,
}

impl fmt::Display for PromptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty(part) => write!(f, "{part} is empty"),
            Self::Blank(part) => write!(f, "{part} is blank"),
            Self::Repeated(part) => write!(f, "{part} is there twice"),
            Self::BadName => f.write_str("a field name is not a-z, 0-9 and _ after a letter"),
            Self::TooDeep => f.write_str("lists and objects are nested too deep"),
            Self::NotAnObject => f.write_str("the shape at the top is not an object"),
            Self::NoTokens => f.write_str("most_tokens is 0"),
        }
    }
}

impl std::error::Error for PromptError {}
