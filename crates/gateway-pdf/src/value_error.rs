use std::fmt;

/// Why a value was refused when it was made. `word` is the position in the list
/// of words, `entry` the one in the outline.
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
    EmptySpot,
    SpotOutsidePage,
    UntidyTitle,
    TitleTooLong,
    TooDeep,
    TooManyEntries,
    SkippedLevel {
        entry: usize,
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
            Self::EmptySpot => f.write_str("a spot says nothing"),
            Self::SpotOutsidePage => f.write_str("a spot is outside the page"),
            Self::UntidyTitle => f.write_str("a title is empty or has odd white space"),
            Self::TitleTooLong => f.write_str("a title is too long"),
            Self::TooDeep => f.write_str("an outline entry is too deep"),
            Self::TooManyEntries => f.write_str("an outline has too many entries"),
            Self::SkippedLevel { entry } => write!(f, "outline entry {entry} skips a level"),
        }
    }
}

impl std::error::Error for ValueError {}
