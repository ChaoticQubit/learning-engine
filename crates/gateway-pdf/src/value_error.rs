use std::fmt;

/// Why a value was refused when it was made. `word` is the position in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueError {
    /// The word starts before the one before it ends.
    WordOrder {
        word: usize,
    },
    WordPastEnd {
        word: usize,
    },
    BlankWord {
        word: usize,
    },
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WordOrder { word } => {
                write!(f, "word {word} starts before the word before it ends")
            }
            Self::WordPastEnd { word } => write!(f, "word {word} ends after the text"),
            Self::BlankWord { word } => write!(f, "word {word} is only white space"),
        }
    }
}

impl std::error::Error for ValueError {}
