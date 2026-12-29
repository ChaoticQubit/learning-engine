use std::fmt;

/// Why a page could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    Unreadable(String),
    NotStarted(String),
    Crashed(String),
    TimedOut,
    TooLong,
    Garbled(String),
}

impl fmt::Display for ReadError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(why) => write!(out, "the page cannot be read: {why}"),
            Self::NotStarted(why) => write!(out, "the program was not started: {why}"),
            Self::Crashed(tail) => write!(out, "the program ended during the call: {tail}"),
            Self::TimedOut => write!(out, "the program did not answer in time"),
            Self::TooLong => write!(out, "the answer of the program is too long"),
            Self::Garbled(why) => write!(out, "the answer of the program is wrong: {why}"),
        }
    }
}

impl std::error::Error for ReadError {}
