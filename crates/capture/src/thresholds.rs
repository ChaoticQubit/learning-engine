use std::time::Duration;

/// Every limit the finder judges by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thresholds {
    /// How far apart two moments of a stretch are at least.
    pub moments_apart: Duration,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            moments_apart: Duration::from_millis(300),
        }
    }
}
