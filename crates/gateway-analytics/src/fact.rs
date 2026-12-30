use std::collections::BTreeMap;

use contract::names::label::{PRACTICE, WHAT};
use contract::{Day, FactId, Label, Period, Scope, Timestamp, Topic, UtcOffset};

use crate::FactError;

/// The most topics of a fact: a question under its book and nested sections.
pub const MOST_TOPICS: usize = 16;
/// The most labels of a fact.
pub const MOST_LABELS: usize = 16;
/// The most numbers of a fact.
pub const MOST_NUMBERS: usize = 16;
/// The largest number of a fact, so that no sum of a real log overflows.
pub const MOST_NUMBER: i64 = 1_000_000_000_000;

/// The parts of a fact, to make one with [`Fact::new`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewFact {
    pub id: FactId,
    pub scope: Scope,
    pub at: Timestamp,
    pub offset: UtcOffset,
    /// What was done, such as an answer.
    pub what: Label,
    /// The kind of practice it was done in.
    pub practice: Label,
    /// What it was about, from the widest to the narrowest.
    pub about: Vec<Topic>,
    pub labels: BTreeMap<Label, Label>,
    pub numbers: BTreeMap<Label, i64>,
}

/// One thing a learner did, within its limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    parts: NewFact,
    day: Day,
}

impl Fact {
    pub fn new(parts: NewFact) -> Result<Self, FactError> {
        check(&parts)?;
        let day = Day::of(parts.at, parts.offset).map_err(|_| FactError::NoSuchDay)?;
        Ok(Self { parts, day })
    }

    pub fn id(&self) -> FactId {
        self.parts.id
    }

    pub fn scope(&self) -> Scope {
        self.parts.scope
    }

    pub fn at(&self) -> Timestamp {
        self.parts.at
    }

    pub fn offset(&self) -> UtcOffset {
        self.parts.offset
    }

    /// The learner's day of [`Fact::at`].
    pub fn day(&self) -> Day {
        self.day
    }

    pub fn what(&self) -> &Label {
        &self.parts.what
    }

    pub fn practice(&self) -> &Label {
        &self.parts.practice
    }

    pub fn about(&self) -> &[Topic] {
        &self.parts.about
    }

    /// The label of this name, with `what` and `practice` among them.
    pub fn label(&self, name: &Label) -> Option<&Label> {
        match name.as_str() {
            WHAT => Some(&self.parts.what),
            PRACTICE => Some(&self.parts.practice),
            _ => self.parts.labels.get(name),
        }
    }

    pub fn number(&self, name: &Label) -> Option<i64> {
        self.parts.numbers.get(name).copied()
    }

    /// Whether the fact is on a day of `period`, its first and last among them.
    pub fn within(&self, period: Period) -> bool {
        (period.first()..=period.last()).contains(&self.day)
    }
}

fn check(parts: &NewFact) -> Result<(), FactError> {
    let reserved = |name: &Label| [WHAT, PRACTICE].contains(&name.as_str());
    let in_range = |number: &i64| (0..=MOST_NUMBER).contains(number);
    if parts.about.len() > MOST_TOPICS {
        return Err(FactError::TooManyTopics);
    }
    if parts.labels.len() > MOST_LABELS {
        return Err(FactError::TooManyLabels);
    }
    if parts.labels.keys().any(reserved) {
        return Err(FactError::ReservedLabel);
    }
    if parts.numbers.len() > MOST_NUMBERS {
        return Err(FactError::TooManyNumbers);
    }
    if !parts.numbers.values().all(in_range) {
        return Err(FactError::NumberOutOfRange);
    }
    Ok(())
}

impl From<Fact> for NewFact {
    fn from(fact: Fact) -> Self {
        fact.parts
    }
}
