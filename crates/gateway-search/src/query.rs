use contract::{Label, Topic};

use crate::SearchError;
use crate::piece::{MOST_TOPICS, is_long};

/// The most letters of the text of a search.
pub const MOST_QUERY: usize = 1_000;
/// The most kinds of a search.
pub const MOST_KINDS: usize = 16;
/// The most hits of a search.
pub const MOST_HITS: usize = 100;

/// What is searched for. A hit is of one of the `kinds`, or of any when there
/// are none, and is about every one of the `topics`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sought {
    pub text: String,
    pub kinds: Vec<Label>,
    pub topics: Vec<Topic>,
    pub most: usize,
}

/// A search that is within the limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query(Sought);

impl Query {
    pub fn new(sought: Sought) -> Result<Self, SearchError> {
        if is_long(&sought.text, MOST_QUERY) {
            return Err(SearchError::QueryTooLong);
        }
        if sought.kinds.len() > MOST_KINDS {
            return Err(SearchError::TooManyKinds);
        }
        if sought.topics.len() > MOST_TOPICS {
            return Err(SearchError::TooManyTopics);
        }
        if !(1..=MOST_HITS).contains(&sought.most) {
            return Err(SearchError::HitCount);
        }
        Ok(Self(sought))
    }

    pub fn sought(&self) -> &Sought {
        &self.0
    }
}
