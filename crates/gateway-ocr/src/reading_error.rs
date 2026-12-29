use std::fmt;

/// Why a value was refused when it was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadingError {
    OutsidePicture,
    Text,
    Confidence,
    TooMuch,
    Languages,
}

impl fmt::Display for ReadingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OutsidePicture => "a corner is outside the picture",
            Self::Text => "a text is blank, too long or holds a control character",
            Self::Confidence => "a confidence is not between 0 and 1",
            Self::TooMuch => "a reading has too many lines or words",
            Self::Languages => "a list of languages is empty, too long or has an odd tag",
        })
    }
}

impl std::error::Error for ReadingError {}
