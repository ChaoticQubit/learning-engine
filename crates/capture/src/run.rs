use std::time::Duration;

use crate::likeness::{Shift, likeness};
use crate::print::Print;
use crate::{Moment, Stretch, Thresholds, moments};

/// One frame as it is remembered.
pub(crate) struct Seen {
    pub(crate) at: Duration,
    pub(crate) sharpness: f64,
    pub(crate) print: Print,
}

/// Frames of one page that are still being given.
pub(crate) struct Run {
    pub(crate) stretch: Stretch,
    first: Print,
    /// Where the last frame lay, seen from the first.
    shift: Shift,
}

impl Run {
    pub(crate) fn start(first: Seen) -> Self {
        let moment = Moment {
            at: first.at,
            sharpness: first.sharpness,
        };
        Self {
            stretch: Stretch {
                from: first.at,
                to: first.at,
                moments: vec![moment],
            },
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
        self.stretch.to = next.at;
        let moment = Moment {
            at: next.at,
            sharpness: next.sharpness,
        };
        moments::keep(&mut self.stretch.moments, moment, limits.moments_apart);
        true
    }
}
