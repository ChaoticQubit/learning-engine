use std::time::Duration;

use crate::likeness::{Shift, likeness};
use crate::print::Print;
use crate::{Moment, Stretch, Thresholds};

/// One frame as it is remembered.
pub(crate) struct Seen {
    pub(crate) at: Duration,
    pub(crate) sharpness: f64,
    pub(crate) print: Print,
}

impl Seen {
    pub(crate) fn moment(&self) -> Moment {
        Moment {
            at: self.at,
            sharpness: self.sharpness,
        }
    }
}

/// Frames of one page that are still being given.
pub(crate) struct Run {
    pub(crate) stretch: Stretch,
    pub(crate) first: Print,
    /// Where the last frame lay, seen from the first.
    shift: Shift,
}

impl Run {
    pub(crate) fn start(first: Seen) -> Self {
        Self {
            stretch: Stretch::start(first.moment()),
            first: first.print,
            shift: (0, 0),
        }
    }

    /// Takes the frame if it still shows the page of the first one. `step` is
    /// how far it lies from the frame before it.
    pub(crate) fn take(&mut self, next: &Seen, step: Shift, limits: &Thresholds) -> bool {
        let around = (self.shift.0 + step.0, self.shift.1 + step.1);
        let same = likeness(&self.first, &next.print, around, limits);
        if same.share < limits.same_page_share {
            return false;
        }
        self.shift = same.shift;
        self.stretch.take(next.moment(), limits.moments_apart);
        true
    }
}
