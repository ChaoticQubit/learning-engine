use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::entry::EntryError;
use crate::label::Label;

/// The most bytes the names and values of the details of one entry take.
pub const MOST_DETAIL_BYTES: usize = 1024;

/// One plain value of a detail.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Detail {
    Flag(bool),
    Number(i64),
    Text(String),
}

impl Detail {
    fn bytes(&self) -> usize {
        match self {
            Self::Flag(_) => 1,
            Self::Number(_) => size_of::<i64>(),
            Self::Text(text) => text.len(),
        }
    }
}

/// What else an entry holds: a flat JSON object that no store looks into.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "BTreeMap<Label, Detail>")]
pub struct Details(BTreeMap<Label, Detail>);

impl Details {
    pub fn new(values: BTreeMap<Label, Detail>) -> Result<Self, EntryError> {
        let bytes = values
            .iter()
            .map(|(name, value)| name.as_str().len() + value.bytes());
        if bytes.sum::<usize>() > MOST_DETAIL_BYTES {
            return Err(EntryError::DetailsTooLarge);
        }
        Ok(Self(values))
    }

    pub fn values(&self) -> &BTreeMap<Label, Detail> {
        &self.0
    }
}

impl TryFrom<BTreeMap<Label, Detail>> for Details {
    type Error = EntryError;

    fn try_from(values: BTreeMap<Label, Detail>) -> Result<Self, EntryError> {
        Self::new(values)
    }
}
