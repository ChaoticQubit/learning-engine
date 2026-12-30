use serde::{Deserialize, Serialize};

use crate::id::{BookId, CaptureId};
use crate::quote::PageIndex;
use crate::time::Timestamp;

/// A video of marked pages that the learner added to a book.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoCard {
    pub id: CaptureId,
    pub book: BookId,
    pub added: Timestamp,
}

/// What became of one page of a video.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PageState {
    MarksFound,
    NoMarks,
    TooFewFrames,
    NotReadable,
    SeveralPages,
}

/// A page of a video, as a screen lists it. `number` is its place in the
/// video, from 0. `page` is `None` when it is not known which page it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoPage {
    pub number: u32,
    pub page: Option<PageIndex>,
    pub state: PageState,
}
