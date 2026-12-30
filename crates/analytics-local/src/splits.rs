mod clock;
mod cut;

use std::sync::LazyLock;

use contract::names::{label, topic};
use contract::{Cell, Day, Label, Period, Topic};
use gateway_analytics::Fact;
use uuid::Uuid;

use crate::narrow::Values;
use crate::words::{CHANGE, PRACTICE, RESULT, TYPE};

/// What one row of a table stands for in one of its splits.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Key<'a> {
    Nothing,
    Number(i64),
    Day(Day),
    Label(&'a Label),
    Topic(&'a Label, Uuid),
}

impl Key<'_> {
    /// Whether a row of this key holds `cell`, which no day is asked for here.
    pub(crate) fn is(self, cell: &Cell) -> bool {
        match (self, cell) {
            (Self::Nothing, Cell::Nothing) => true,
            (Self::Number(number), Cell::Number(other)) => number == *other,
            (Self::Label(label), Cell::Label(other)) => label == other,
            (Self::Topic(kind, id), Cell::Topic(other)) => *kind == other.kind && id == other.id,
            _ => false,
        }
    }

    pub(crate) fn cell(self) -> Cell {
        match self {
            Self::Nothing => Cell::Nothing,
            Self::Number(number) => Cell::Number(number),
            Self::Day(day) => Cell::Day(day),
            Self::Label(label) => Cell::Label(label.clone()),
            Self::Topic(kind, id) => Cell::Topic(Topic {
                kind: kind.clone(),
                id,
            }),
        }
    }
}

type Reader = for<'a> fn(&'a Fact, Period) -> Option<Key<'a>>;

/// What gives the row a fact belongs to in one split.
#[derive(Clone, Copy)]
pub(crate) enum By {
    Read(Reader),
    Topic(&'static str),
    Label(&'static LazyLock<Label>),
    Given(&'static LazyLock<Label>),
}

impl By {
    /// The row of a fact in a card over a period, or nothing if the split
    /// leaves the fact out, as `Given` does with a fact without the label.
    pub(crate) fn key<'a>(self, fact: &'a Fact, period: Period) -> Option<Key<'a>> {
        match self {
            Self::Read(read) => read(fact, period),
            Self::Topic(kind) => Some(about(fact, kind)),
            Self::Label(name) => Some(labelled(fact, name)),
            Self::Given(name) => fact.label(name).map(Key::Label),
        }
    }
}

type Split = (&'static str, By, Values);

const fn topics(kind: &'static str) -> Split {
    (kind, By::Topic(kind), Values::Topic)
}

const fn labels(name: &'static str, label: &'static LazyLock<Label>) -> Split {
    (name, By::Label(label), Values::Label)
}

const fn given(name: &'static str, label: &'static LazyLock<Label>) -> Split {
    (name, By::Given(label), Values::Label)
}

const fn dated(name: &'static str, read: Reader, shared: fn(Day) -> Option<Day>) -> Split {
    (name, By::Read(read), Values::Day(shared))
}

const fn numbered(name: &'static str, read: Reader, fits: fn(i64) -> bool) -> Split {
    (name, By::Read(read), Values::Number(fits))
}

/// The widest topic of this kind that the fact is about.
fn about<'a>(fact: &'a Fact, kind: &str) -> Key<'a> {
    let found = fact
        .about()
        .iter()
        .find(|topic| topic.kind.as_str() == kind);
    found.map_or(Key::Nothing, |topic| Key::Topic(&topic.kind, topic.id))
}

fn labelled<'a>(fact: &'a Fact, name: &Label) -> Key<'a> {
    fact.label(name).map_or(Key::Nothing, Key::Label)
}

/// Every split, shared by all measures. A new one is a line.
pub(crate) const SPLITS: &[Split] = &[
    dated("day", clock::day, Some),
    dated("week", clock::week, clock::monday),
    dated("month", clock::month, clock::first_of_month),
    numbered("weekday", clock::weekday, clock::is_weekday),
    numbered("hour", clock::hour, clock::is_hour),
    topics(topic::BOOK),
    topics(topic::CHAPTER),
    topics(topic::SECTION),
    topics(topic::QUESTION),
    topics(topic::ROUND),
    labels(label::PRACTICE, &PRACTICE),
    labels(label::TYPE, &TYPE),
    labels(label::RESULT, &RESULT),
    given(label::CHANGE, &CHANGE),
    numbered("length", cut::length, cut::is_step),
];
