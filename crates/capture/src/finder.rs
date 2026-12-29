use std::time::Duration;

use contract::{Grey, Picture};

use crate::sharpness::sharpness;
use crate::{CaptureError, Moment, Stretch, Thresholds, moments};

/// Takes the frames of a video one after another and keeps the sharpest
/// moments, never the video.
pub struct Finder {
    limits: Thresholds,
    size: Option<(u32, u32)>,
    open: Option<Stretch>,
}

impl Finder {
    pub fn new(limits: Thresholds) -> Self {
        Self {
            limits,
            size: None,
            open: None,
        }
    }

    /// Frames are all of one size, and each comes later than the one before.
    pub fn push(&mut self, at: Duration, frame: &Picture<Grey>) -> Result<(), CaptureError> {
        self.check(at, frame)?;
        let open = self.open.get_or_insert_with(|| Stretch {
            from: at,
            to: at,
            moments: Vec::new(),
        });
        open.to = at;
        let moment = Moment {
            at,
            sharpness: sharpness(frame),
        };
        moments::keep(&mut open.moments, moment, self.limits.moments_apart);
        Ok(())
    }

    pub fn finish(self) -> Vec<Stretch> {
        self.open.into_iter().collect()
    }

    fn check(&mut self, at: Duration, frame: &Picture<Grey>) -> Result<(), CaptureError> {
        let (width, height) = (frame.width(), frame.height());
        if self.size.is_some_and(|size| size != (width, height)) {
            return Err(CaptureError::SizeChanged { width, height });
        }
        if let Some(open) = self.open.as_ref().filter(|open| open.to >= at) {
            return Err(CaptureError::TimeNotLater {
                last: open.to,
                given: at,
            });
        }
        self.size = Some((width, height));
        Ok(())
    }
}
