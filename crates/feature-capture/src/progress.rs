use std::time::Duration;

use serde::{Deserialize, Serialize};

/// All that a job needs to go on after a stop. It holds numbers only, never a
/// word of the book.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Progress {
    /// `None` until the video was looked through for still pages.
    pub(crate) moments: Option<Vec<Moment>>,
}

/// A moment in which a page lay still.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Moment {
    pub(crate) at: Duration,
    pub(crate) sharpness: f32,
    pub(crate) stretch: u32,
    /// `None` until the moment was read.
    pub(crate) seen: Option<Seen>,
}

/// What reading one moment gave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Seen {
    pub(crate) page: Option<u32>,
    /// How many words of the page were read.
    pub(crate) matched: u32,
    /// More than one page fits.
    pub(crate) several: bool,
}
