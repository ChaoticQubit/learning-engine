use std::fmt;

/// Why no next review can be planned from a history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScheduleError {
    /// The review at this index of the slice is earlier than the one before it.
    BackInTime {
        position: usize,
    },
    DueOutOfRange,
    Model,
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BackInTime { position } => write!(
                f,
                "the review at position {position} is earlier than the one before it"
            ),
            Self::DueOutOfRange => f.write_str("the next review is past the last moment"),
            Self::Model => f.write_str("the memory model gave no usable result"),
        }
    }
}

impl std::error::Error for ScheduleError {}
