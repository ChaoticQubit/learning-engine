use std::error::Error;
use std::fmt;

/// How much two readings agree: `agreed` of the `of` entries that either of
/// them holds. No threshold is set, as none was measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Share {
    pub agreed: usize,
    pub of: usize,
}

impl Share {
    /// From 0 to 1; 0 when neither reading holds anything.
    pub fn part(self) -> f64 {
        if self.of == 0 {
            return 0.0;
        }
        count(self.agreed) / count(self.of)
    }
}

fn count(entries: usize) -> f64 {
    f64::from(u32::try_from(entries).unwrap_or(u32::MAX))
}

/// The two readings agree on nothing that a question could be built on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Apart {
    pub share: Share,
}

impl fmt::Display for Apart {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Share { agreed, of } = self.share;
        write!(to, "the two readings agree on nothing, {agreed} of {of}")
    }
}

impl Error for Apart {}
