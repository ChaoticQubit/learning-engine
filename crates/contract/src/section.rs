use serde::{Deserialize, Serialize};

use crate::quote::PageIndex;

/// What an entry of a table of contents is. `Other` also when it is not sure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SectionRole {
    Chapter,
    Part,
    FrontMatter,
    BackMatter,
    Other,
}

/// A point in the text of a book: a page and a character of its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Place {
    pub page: PageIndex,
    pub character: u32,
}

/// A section of a book, as a screen shows it. `title` comes from the file of
/// a stranger. `end` is not part of the section and is `None` at the end of
/// the book. Both counts take in the sections below.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    /// Its place in the list of the book, from 0. A choice to practise names
    /// it by this.
    pub number: u32,
    pub title: String,
    /// 0 is the top.
    pub level: u8,
    pub role: SectionRole,
    pub start: Place,
    pub end: Option<Place>,
    pub questions: u32,
    pub due: u32,
}
