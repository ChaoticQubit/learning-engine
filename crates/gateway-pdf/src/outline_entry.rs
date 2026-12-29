use std::fmt;

use contract::PageIndex;

use crate::{Spot, ValueError};

/// How deep an outline goes, the top counted.
pub const MOST_LEVELS: u8 = 8;
/// The most characters of a title.
pub const LONGEST_TITLE: usize = 300;

/// One line of a table of contents.
#[derive(Clone, PartialEq, Eq)]
pub struct OutlineEntry {
    title: String,
    level: u8,
    page: PageIndex,
    spot: Option<Spot>,
}

impl OutlineEntry {
    /// The title has words parted by single spaces and no control characters.
    /// Level 0 is the top.
    pub fn new(
        title: String,
        level: u8,
        page: PageIndex,
        spot: Option<Spot>,
    ) -> Result<Self, ValueError> {
        if !title.split(' ').all(is_word) {
            return Err(ValueError::UntidyTitle);
        }
        if title.chars().count() > LONGEST_TITLE {
            return Err(ValueError::TitleTooLong);
        }
        if level >= MOST_LEVELS {
            return Err(ValueError::TooDeep);
        }
        Ok(Self {
            title,
            level,
            page,
            spot,
        })
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn level(&self) -> u8 {
        self.level
    }

    pub fn page(&self) -> PageIndex {
        self.page
    }

    pub fn spot(&self) -> Option<Spot> {
        self.spot
    }
}

fn is_word(part: &str) -> bool {
    let odd = |letter: char| letter.is_whitespace() || letter.is_control();
    !part.is_empty() && !part.contains(odd)
}

impl fmt::Debug for OutlineEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OutlineEntry")
            .field("characters", &self.title.chars().count())
            .field("level", &self.level)
            .field("page", &self.page)
            .field("spot", &self.spot)
            .finish()
    }
}
