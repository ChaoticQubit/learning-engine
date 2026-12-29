use serde::{Deserialize, Serialize};

/// How well the questions of a book will be remembered in a month. `points`
/// and `coverage` run from 0 to 100 and are `None` when no question counts.
/// They show 0 or 100 only when the value is exactly that.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookScore {
    pub points: Option<u8>,
    pub coverage: Option<u8>,
    /// Active and suspended questions, also those that cannot be read.
    pub questions: u32,
    /// Those with an answer that counts: `Unsure` alone does not.
    pub answered: u32,
    /// Active questions that can be asked now.
    pub due: u32,
    pub unreadable: u32,
}
