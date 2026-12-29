use std::fmt;

use contract::{BookId, Place, Scope, SectionRole};

/// A line of the table of contents of a book, as it is kept. A book has them
/// in reading order.
#[derive(Clone, PartialEq, Eq)]
pub struct StoredSection {
    pub title: String,
    /// 0 is the top.
    pub level: u8,
    pub role: SectionRole,
    pub start: Place,
}

/// The title is text of a book, so only its length is shown.
impl fmt::Debug for StoredSection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoredSection")
            .field("characters", &self.title.chars().count())
            .field("level", &self.level)
            .field("role", &self.role)
            .field("start", &self.start)
            .finish()
    }
}

/// A book whose file has not been looked at for all that is kept of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unfilled {
    pub scope: Scope,
    pub book: BookId,
    pub labels: bool,
    pub sections: bool,
}
