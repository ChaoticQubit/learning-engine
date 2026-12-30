use std::error::Error;
use std::fmt;

/// One case that was not passed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedCase {
    pub name: &'static str,
    pub why: String,
}

/// Every case that was not passed.
#[derive(Clone, PartialEq, Eq)]
pub struct FailedCases(pub Vec<FailedCase>);

impl fmt::Display for FailedCases {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{} cases failed", self.0.len())?;
        self.0
            .iter()
            .try_for_each(|case| writeln!(f, "{}: {}", case.name, case.why))
    }
}

impl fmt::Debug for FailedCases {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Error for FailedCases {}

/// Why one case failed.
pub struct Why(pub String);

impl From<Why> for String {
    fn from(Why(why): Why) -> Self {
        why
    }
}

impl<E: Error> From<E> for Why {
    fn from(error: E) -> Self {
        Self(format!("unexpected error: {error}"))
    }
}

pub type Outcome = Result<(), Why>;

/// Fails a case when `got` is not `want`.
pub fn equal<T: PartialEq + fmt::Debug>(got: T, want: T, what: &str) -> Outcome {
    if got == want {
        return Ok(());
    }
    Err(Why(format!("{what}: expected {want:?}, got {got:?}")))
}
