use std::time::Duration;

use crate::moments;

/// One frame worth a look in full size. A larger sharpness is better.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub at: Duration,
    pub sharpness: f64,
}

/// Why a stretch may not give a page that can be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weakness {
    /// The picture changed all the time, so no page was seen to lie still.
    NeverStill,
    /// The page lay still for too short a time.
    TooShort,
    /// The sharpest frame is much less sharp than those of the other stretches.
    Blurred,
}

/// A time in which one page lay still, with its sharpest moments, best first.
/// A weak one is where the app should ask for a photo.
#[derive(Clone, Debug, PartialEq)]
pub struct Stretch {
    pub from: Duration,
    pub to: Duration,
    pub moments: Vec<Moment>,
    pub weakness: Option<Weakness>,
}

impl Stretch {
    pub(crate) fn start(first: Moment) -> Self {
        Self {
            from: first.at,
            to: first.at,
            moments: vec![first],
            weakness: None,
        }
    }

    /// Until [`Stretch::choose`] it holds every moment. That is a time and a
    /// number for each frame, less than 1 MB for an hour of video.
    pub(crate) fn take(&mut self, next: Moment) {
        self.to = next.at;
        self.moments.push(next);
    }

    /// Leaves only its sharpest moments.
    pub(crate) fn choose(&mut self, apart: Duration) {
        self.moments = moments::sharpest(std::mem::take(&mut self.moments), apart);
    }

    /// The sharpness of its best moment, once they are chosen.
    pub(crate) fn best(&self) -> f64 {
        self.moments.first().map_or(0.0, |best| best.sharpness)
    }
}
