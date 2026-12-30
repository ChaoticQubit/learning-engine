use std::fmt;

use serde::{Deserialize, Serialize};

const LONGEST: usize = 40;

/// Why a name was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelError {
    Length,
    Character,
}

impl fmt::Display for LabelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length => write!(f, "a label is not 1 to {LONGEST} long"),
            Self::Character => {
                f.write_str("a label is not a small letter, then small letters, digits, dashes")
            }
        }
    }
}

impl std::error::Error for LabelError {}

/// A short name of small ASCII letters, digits and dashes, 1 to 40 long, that
/// starts with a letter. New things get new labels, not new fields.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Label(String);

impl Label {
    pub fn new(name: impl Into<String>) -> Result<Self, LabelError> {
        let name = name.into();
        if !(1..=LONGEST).contains(&name.len()) {
            return Err(LabelError::Length);
        }
        let fits = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
        if !name.starts_with(|first: char| first.is_ascii_lowercase()) || !name.bytes().all(fits) {
            return Err(LabelError::Character);
        }
        Ok(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Label {
    type Error = LabelError;

    fn try_from(name: String) -> Result<Self, LabelError> {
        Self::new(name)
    }
}

impl From<Label> for String {
    fn from(label: Label) -> Self {
        label.0
    }
}
