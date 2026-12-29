use std::fmt;

/// Why a question or a reply was refused. No message repeats what was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuizError {
    UnknownFormat,
    /// The content is not JSON with exactly the fields of its format.
    Malformed {
        line: usize,
        column: usize,
    },
    Blank(&'static str),
    /// The field, and the most characters it may have.
    TooLong(&'static str, usize),
    Count {
        field: &'static str,
        min: usize,
        max: usize,
    },
    /// An answer of which nothing is left after cleaning.
    NoWords(&'static str),
    NoContext,
    RepeatedOption,
    RightOutOfRange,
    WrongIsAccepted,
    /// The reply to a choice is not the number of one of its options.
    NotAnOption,
}

impl fmt::Display for QuizError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownFormat => f.write_str("format is not choice, cloze or typed"),
            Self::Malformed { line, column } => write!(
                f,
                "content is not the JSON of its format, at line {line} column {column}"
            ),
            Self::Blank(field) => write!(f, "{field} is blank"),
            Self::TooLong(field, max) => {
                write!(f, "{field} is longer than {max} characters")
            }
            Self::Count { field, min, max } => {
                write!(f, "{field} must have {min} to {max} entries")
            }
            Self::NoWords(field) => write!(f, "{field} has an entry without words"),
            Self::NoContext => f.write_str("before and after are both blank"),
            Self::RepeatedOption => f.write_str("options has the same option twice"),
            Self::RightOutOfRange => f.write_str("right is not the index of an option"),
            Self::WrongIsAccepted => f.write_str("wrong holds an accepted answer"),
            Self::NotAnOption => f.write_str("reply is not the number of an option"),
        }
    }
}

impl std::error::Error for QuizError {}
