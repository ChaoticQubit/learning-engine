use std::fmt;
use std::time::Duration;

/// Why a frame was refused. A refused frame changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureError {
    SizeChanged { width: u32, height: u32 },
    TimeNotLater { last: Duration, given: Duration },
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SizeChanged { width, height } => {
                write!(
                    f,
                    "a frame of {width} x {height} pixels differs from the first"
                )
            }
            Self::TimeNotLater { last, given } => {
                write!(f, "a frame at {given:?} does not come after {last:?}")
            }
        }
    }
}

impl std::error::Error for CaptureError {}
