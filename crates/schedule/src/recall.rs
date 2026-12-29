use contract::{Memory, Timestamp};

use crate::model::State;

const LAPSES_BEFORE_REWRITE: u32 = 8;

/// How well one question is remembered after its counted reviews.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recall {
    pub(crate) memory: Memory,
    pub(crate) lapses: u32,
    pub(crate) state: State,
    pub(crate) last: Timestamp,
}

impl Recall {
    pub const fn memory(&self) -> Memory {
        self.memory
    }

    /// How often an `Again` followed a `Good`.
    pub const fn lapses(&self) -> u32 {
        self.lapses
    }

    /// True when the question was forgotten so often that its wording is suspect.
    pub const fn needs_rewrite(&self) -> bool {
        self.lapses >= LAPSES_BEFORE_REWRITE
    }
}
