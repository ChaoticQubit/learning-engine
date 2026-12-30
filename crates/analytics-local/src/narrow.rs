use contract::{Cell, Day, Filter, Period, Topic};
use gateway_analytics::Fact;

use crate::splits::{By, SPLITS};

/// What the values of a split look like.
#[derive(Clone, Copy)]
pub(crate) enum Values {
    /// Any day of a row stands for it, and this is the one they share.
    Day(fn(Day) -> Option<Day>),
    Number(fn(i64) -> bool),
    Label,
    Topic,
}

/// One filter of a card, read against the split it names.
pub(crate) enum Narrow<'card> {
    Topic(&'card Topic),
    Row {
        by: By,
        value: &'card Cell,
    },
    Days {
        shared: fn(Day) -> Option<Day>,
        day: Day,
    },
}

impl<'card> Narrow<'card> {
    /// Nothing for a split the engine does not have, or a value that no row of
    /// it can hold.
    pub(crate) fn read(filter: &'card Filter) -> Option<Self> {
        let Filter { split, value } = filter;
        let split = split.as_str();
        let &(_, by, values) = SPLITS.iter().find(|(name, ..)| *name == split)?;
        let row = Self::Row { by, value };
        match (values, value) {
            (Values::Topic, Cell::Topic(topic)) if topic.kind.as_str() == split => {
                Some(Self::Topic(topic))
            }
            (Values::Topic | Values::Label, Cell::Nothing) => Some(row),
            (Values::Label, Cell::Label(_)) => Some(row),
            (Values::Number(fits), Cell::Number(number)) if fits(*number) => Some(row),
            (Values::Day(shared), Cell::Day(day)) => Some(Self::Days {
                shared,
                day: shared(*day)?,
            }),
            _ => None,
        }
    }

    pub(crate) fn keeps(&self, fact: &Fact, period: Period) -> bool {
        match self {
            Self::Topic(topic) => fact.about().contains(topic),
            Self::Row { by, value } => by.key(fact, period).is_some_and(|key| key.is(value)),
            Self::Days { shared, day } => shared(fact.day()) == Some(*day),
        }
    }
}
