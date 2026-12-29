use std::fmt;
use std::str::FromStr;

use crate::{InvalidOptionId, is_name};

/// The name of one option as settings spell it, for example `hugging-face`.
/// [`NAME_RULE`](crate::NAME_RULE) says what it may hold.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OptionId(String);

impl OptionId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for OptionId {
    type Err = InvalidOptionId;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if is_name(text) {
            Ok(Self(text.to_owned()))
        } else {
            Err(InvalidOptionId {
                text: text.to_owned(),
            })
        }
    }
}

impl fmt::Display for OptionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
