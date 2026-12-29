use std::time::{Duration, Instant};

/// What the PDF process may take. `answer` is the most bytes of one answer.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub open: Duration,
    pub call: Duration,
    pub answer: usize,
}

/// `limit`, or the time left until `end` when that is less.
pub(crate) fn no_later_than(limit: Duration, end: Option<Instant>) -> Duration {
    let left = end.map(|end| end.saturating_duration_since(Instant::now()));
    left.map_or(limit, |left| left.min(limit))
}
