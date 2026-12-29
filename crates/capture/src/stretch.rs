use std::time::Duration;

/// One frame worth a look in full size. A larger sharpness is better.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub at: Duration,
    pub sharpness: f64,
}

/// A time in which one page lay still, with its sharpest moments, best first.
#[derive(Clone, Debug, PartialEq)]
pub struct Stretch {
    pub from: Duration,
    pub to: Duration,
    pub moments: Vec<Moment>,
}
