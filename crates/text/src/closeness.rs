/// How close a typed text is to the expected one, ordered from best to worst.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Closeness {
    /// The two texts say the same.
    Same,
    /// A slip that can be forgiven.
    Typo,
    /// Too near to reject and too far to accept.
    Unclear,
    /// Another answer.
    Different,
}
