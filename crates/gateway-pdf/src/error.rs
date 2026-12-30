use std::fmt;

use contract::PageIndex;

/// Why a PDF could not be read. No variant holds anything from the file but numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PdfError {
    Damaged,
    /// The file needs a password.
    Locked,
    NoSuchPage {
        page: PageIndex,
        count: u32,
    },
    PageTooLarge,
    /// The page has no such part that can be drawn.
    NoSuchPart,
    /// Reading it asked for more than it may take. The document may give
    /// nothing more.
    TooLarge,
    /// One call failed. The document answers on.
    Failed,
    /// The document is gone and gives nothing more. Opening it again may help.
    Lost,
}

impl PdfError {
    /// Whether the document may give nothing more, so that it has to be opened
    /// again.
    pub fn ends_the_document(self) -> bool {
        matches!(self, Self::Lost | Self::TooLarge)
    }
}

impl fmt::Display for PdfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Damaged => f.write_str("the file is not a PDF that can be read"),
            Self::Locked => f.write_str("the file needs a password"),
            Self::NoSuchPage { page, count } => write!(
                f,
                "there is no page at index {} in a document of {count} pages",
                page.get()
            ),
            Self::PageTooLarge => f.write_str("the page is too large"),
            Self::NoSuchPart => f.write_str("the page has no such part to draw"),
            Self::TooLarge => f.write_str("the PDF asks for more than reading it may take"),
            Self::Failed => f.write_str("the PDF could not be read"),
            Self::Lost => f.write_str("reading the PDF stopped"),
        }
    }
}

impl std::error::Error for PdfError {}
