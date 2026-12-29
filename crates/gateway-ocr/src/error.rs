use std::fmt;

/// Why a picture gave no reading. No variant holds anything from the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OcrError {
    TooLarge,
    Unreadable,
    /// Nothing on this device can read text.
    NoReader,
    /// A language that was asked for is not read on this device.
    UnknownLanguage,
    TooSlow,
    Failed,
}

impl fmt::Display for OcrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "the picture is too large or holds too much text",
            Self::Unreadable => "the picture cannot be read",
            Self::NoReader => "nothing can read on this device",
            Self::UnknownLanguage => "a language is not read on this device",
            Self::TooSlow => "reading the picture took too long",
            Self::Failed => "the text of the picture could not be read",
        })
    }
}

impl std::error::Error for OcrError {}
