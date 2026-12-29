use std::fmt;

use gateway_pdf::PdfError;
use gateway_store::StoreError;

/// Why a call on the library was refused or could not finish.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LibraryError {
    FileTooLarge,
    BlankTitle,
    TitleTooLong,
    NoPages,
    TooManyPages,
    TooMuchText,
    TooSlow,
    NoWords,
    PassageTooLong(u32),
    /// A section named by its number is not in the list of its book.
    SectionGone,
    TooMuchChosen,
    Pdf(PdfError),
    Store(StoreError),
}

impl fmt::Display for LibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FileTooLarge => f.write_str("the file is over 500 MB"),
            Self::BlankTitle => f.write_str("the title is blank"),
            Self::TitleTooLong => f.write_str("the title is over 300 characters"),
            Self::NoPages => f.write_str("the PDF has no pages"),
            Self::TooManyPages => f.write_str("this book has more than 5,000 pages"),
            Self::TooMuchText => f.write_str("this book has too much text"),
            Self::TooSlow => f.write_str("reading this book takes too long"),
            Self::NoWords => f.write_str("the range has no word"),
            Self::PassageTooLong(most) => write!(f, "the passage is over {most} characters"),
            Self::SectionGone => f.write_str("the sections of this book have changed"),
            Self::TooMuchChosen => f.write_str("more than 1,000 books and sections are chosen"),
            Self::Pdf(why) => why.fmt(f),
            Self::Store(why) => why.fmt(f),
        }
    }
}

impl std::error::Error for LibraryError {}

impl From<PdfError> for LibraryError {
    fn from(why: PdfError) -> Self {
        Self::Pdf(why)
    }
}

impl From<StoreError> for LibraryError {
    fn from(why: StoreError) -> Self {
        Self::Store(why)
    }
}
