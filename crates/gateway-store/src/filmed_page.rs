use std::collections::BTreeSet;
use std::fmt;

use contract::{NewMark, PageIndex, PageState};

/// The most pages of one video.
pub const MOST_VIDEO_PAGES: u32 = 5000;
/// The most marks that one page of a video gives.
pub const MOST_PAGE_MARKS: usize = 100;

/// What reading one page of a video gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageReading {
    Read {
        page: PageIndex,
        marks: Vec<NewMark>,
        /// The video shows the page in fewer good frames than are wanted.
        few_frames: bool,
    },
    NotReadable,
    /// More than one page of the book fits.
    SeveralPages,
}

/// Why a page of a video was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilmedPageError {
    PastTheMostPages,
    TooManyMarks,
    SameIdTwice,
}

impl fmt::Display for FilmedPageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PastTheMostPages => {
                write!(f, "a video has at most {MOST_VIDEO_PAGES} pages")
            }
            Self::TooManyMarks => write!(f, "a page has at most {MOST_PAGE_MARKS} marks"),
            Self::SameIdTwice => f.write_str("two marks of a page have one id"),
        }
    }
}

impl std::error::Error for FilmedPageError {}

/// One page of a video, within its limits. `number` is its place in the video,
/// from 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilmedPage {
    number: u32,
    reading: PageReading,
}

impl FilmedPage {
    pub fn new(number: u32, reading: PageReading) -> Result<Self, FilmedPageError> {
        if number >= MOST_VIDEO_PAGES {
            return Err(FilmedPageError::PastTheMostPages);
        }
        let page = Self { number, reading };
        let marks = page.marks();
        if marks.len() > MOST_PAGE_MARKS {
            return Err(FilmedPageError::TooManyMarks);
        }
        let ids: BTreeSet<_> = marks.iter().map(|mark| mark.id).collect();
        if ids.len() < marks.len() {
            return Err(FilmedPageError::SameIdTwice);
        }
        Ok(page)
    }

    pub const fn number(&self) -> u32 {
        self.number
    }

    pub const fn page(&self) -> Option<PageIndex> {
        match &self.reading {
            PageReading::Read { page, .. } => Some(*page),
            PageReading::NotReadable | PageReading::SeveralPages => None,
        }
    }

    pub fn marks(&self) -> &[NewMark] {
        match &self.reading {
            PageReading::Read { marks, .. } => marks,
            PageReading::NotReadable | PageReading::SeveralPages => &[],
        }
    }

    pub fn state(&self) -> PageState {
        match &self.reading {
            PageReading::Read {
                few_frames: true, ..
            } => PageState::TooFewFrames,
            PageReading::Read { marks, .. } if marks.is_empty() => PageState::NoMarks,
            PageReading::Read { .. } => PageState::MarksFound,
            PageReading::NotReadable => PageState::NotReadable,
            PageReading::SeveralPages => PageState::SeveralPages,
        }
    }
}
