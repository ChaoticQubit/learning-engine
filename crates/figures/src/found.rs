use contract::PageIndex;
use gateway_pdf::Frame;

use crate::words::Kind;

/// A figure or a table of a book.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    pub page: PageIndex,
    pub frame: Frame,
    pub kind: Kind,
    /// The number as printed, `4-2` or `III`.
    pub label: String,
    pub caption: String,
    /// The sentences of the book that name it, in the order of pages.
    pub mentions: Vec<Mention>,
    /// The text before and after the first of them.
    pub around: String,
}

/// A sentence that names a figure by its number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    pub page: PageIndex,
    pub sentence: String,
}

/// A picture without a numbered caption.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loose {
    pub page: PageIndex,
    pub frame: Frame,
}

/// What a book holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    /// By page, and on a page from the top.
    pub figures: Vec<Figure>,
    /// Pictures and drawings that no caption names.
    pub loose: Vec<Loose>,
}
