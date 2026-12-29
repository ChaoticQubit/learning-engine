use std::fmt;
use std::str::FromStr;

use crate::{InvalidName, checked_name};

/// The name of one option as settings spell it, for example `hugging-face`.
/// [`checked_name`](crate::checked_name) says what it may hold.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OptionId(String);

impl OptionId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for OptionId {
    type Err = InvalidName;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        checked_name(text).map(Self)
    }
}

impl fmt::Display for OptionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
