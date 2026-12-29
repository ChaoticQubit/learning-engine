use std::path::Path;
use std::time::Duration;

use contract::{Grey, Picture};

use crate::{Sampling, VideoError};

/// Small grey frames in order of time, each with the time that gives the same
/// picture from [`Video::still`]. Only one is made at a time, and dropping the
/// iterator ends the work. It ends after its first error.
pub type Frames = Box<dyn Iterator<Item = Result<(Duration, Picture<Grey>), VideoError>> + Send>;

/// Opens video files. It takes a path: a video of a phone has gigabytes.
/// Not async: the caller moves the work to another thread.
pub trait VideoReader: Send + Sync {
    fn open(&self, file: &Path) -> Result<Box<dyn Video>, VideoError>;
}

/// One opened video file.
pub trait Video: Send + Sync {
    fn length(&self) -> Duration;

    fn frames(&self, wanted: Sampling) -> Frames;

    /// The picture that is shown at `at`, upright, in full size and colour.
    fn still(&self, at: Duration) -> Result<Picture, VideoError>;
}
