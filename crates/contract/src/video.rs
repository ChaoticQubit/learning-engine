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

/// Where the reading of a video stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VideoState {
    Waiting,
    Reading,
    /// Not finished, and not read until the learner takes it up again.
    Stopped,
    Done,
    Failed,
}

/// What a video that is not done is read for next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VideoStep {
    FindingStillPages,
    ReadingStills,
    FindingMarks,
}

/// How far a video is, in counts of what was really done.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoProgress {
    pub id: CaptureId,
    pub state: VideoState,
    /// `None` once there is nothing left to do.
    pub step: Option<VideoStep>,
    pub stills: u32,
    pub stills_read: u32,
    pub pages_found: u32,
    pub pages_done: u32,
    /// The marks of this video that the learner has not removed.
    pub marks: u32,
    /// Why the last try failed, with no text of the book.
    pub failure: Option<String>,
}

/// Whether videos can be read here now, and when not, why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideosState {
    pub ready: bool,
    pub why: Option<String>,
}
