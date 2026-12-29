use std::time::Duration;

const MOST: Limits = Limits {
    side: 8192,
    length: Duration::from_secs(60 * 60),
    wait: Duration::from_secs(30),
};

/// What a video may ask of the machine. The default is the most: a larger value
/// counts as the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The longest side of the video, in pixels.
    pub side: u32,
    pub length: Duration,
    /// How long to wait for the facts of a video and for each frame of it.
    pub wait: Duration,
}

impl Limits {
    pub(crate) fn no_larger_than_the_most(self) -> Self {
        Self {
            side: self.side.min(MOST.side),
            length: self.length.min(MOST.length),
            wait: self.wait.min(MOST.wait),
        }
    }
}

impl Default for Limits {
    fn default() -> Self {
        MOST
    }
}
