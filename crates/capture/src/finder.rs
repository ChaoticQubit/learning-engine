use std::time::Duration;

use contract::{Grey, Picture};

use crate::found::Found;
use crate::likeness::{Shift, likeness};
use crate::print::Print;
use crate::run::{Run, Seen};
use crate::sharpness::sharpness;
use crate::{CaptureError, Stretch, Thresholds};

/// Takes the frames of a video one after another and says when a page lay
/// still. It keeps the last frame and the open stretch, never the video.
pub struct Finder {
    limits: Thresholds,
    last: Option<Seen>,
    size: Option<(u32, u32)>,
    run: Option<Run>,
    found: Found,
}

impl Finder {
    pub fn new(limits: Thresholds) -> Self {
        Self {
            limits,
            last: None,
            size: None,
            run: None,
            found: Found::default(),
        }
    }

    /// Frames are all of one size, and each comes later than the one before.
    pub fn push(&mut self, at: Duration, frame: &Picture<Grey>) -> Result<(), CaptureError> {
        self.check(at, frame)?;
        let next = Seen {
            at,
            sharpness: sharpness(frame),
            print: Print::of(frame, &self.limits),
        };
        if let Some(last) = self.last.take() {
            match self.step(&last, &next) {
                Some(step) => self.extend(last, &next, step),
                None => self.settle(last),
            }
        }
        self.last = Some(next);
        Ok(())
    }

    /// Every stretch in order of time. Nothing that was seen is left out but
    /// the frames of a turn.
    pub fn finish(mut self) -> Vec<Stretch> {
        if let Some(last) = self.last.take() {
            self.settle(last);
        }
        self.found.finish(&self.limits)
    }

    fn check(&mut self, at: Duration, frame: &Picture<Grey>) -> Result<(), CaptureError> {
        let (width, height) = (frame.width(), frame.height());
        if self.size.is_some_and(|size| size != (width, height)) {
            return Err(CaptureError::SizeChanged { width, height });
        }
        if let Some(last) = self.last.as_ref().filter(|last| last.at >= at) {
            return Err(CaptureError::TimeNotLater {
                last: last.at,
                given: at,
            });
        }
        self.size = Some((width, height));
        Ok(())
    }

    /// How far the next frame lies from the last, if nothing else changed.
    fn step(&self, last: &Seen, next: &Seen) -> Option<Shift> {
        let like = likeness(&last.print, &next.print, (0, 0), &self.limits);
        (like.share >= self.limits.still_share).then_some(like.shift)
    }

    fn extend(&mut self, last: Seen, next: &Seen, step: Shift) {
        let end = last.print.clone();
        let mut run = match self.run.take() {
            Some(run) => run,
            None => Run::start(last),
        };
        if run.take(next, step, &self.limits) {
            self.run = Some(run);
        } else {
            self.found.add_still(run, end, &self.limits);
        }
    }

    /// The last frame is not followed by one that is like it.
    fn settle(&mut self, last: Seen) {
        match self.run.take() {
            Some(run) => self.found.add_still(run, last.print, &self.limits),
            None => self.found.add_restless(&last, &self.limits),
        }
    }
}
