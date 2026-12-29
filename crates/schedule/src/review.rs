use contract::{Grade, Timestamp};

/// One answer to one question: how it went and when.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Review {
    pub grade: Grade,
    pub at: Timestamp,
}
