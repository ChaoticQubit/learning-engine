use std::time::Duration;

/// What the PDF process may take. `answer` is the most bytes of one answer.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub open: Duration,
    pub call: Duration,
    pub answer: usize,
}
