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
    /// One call failed. The document answers on.
    Failed,
    /// The document is gone and gives nothing more. Opening it again may help.
    Lost,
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
            Self::Failed => f.write_str("the PDF could not be read"),
            Self::Lost => f.write_str("reading the PDF stopped"),
        }
    }
}

impl std::error::Error for PdfError {}
