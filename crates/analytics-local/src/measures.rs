use std::collections::{BTreeSet, HashSet};

use contract::{Day, Label, Measure, Period, Shape, Timestamp, Unit};
use gateway_analytics::Fact;
use uuid::Uuid;

use crate::splits::SPLITS;

mod days;
mod lapses;
mod pace;
mod questions;
mod share;
mod time;

const MEASURES: &[&dyn Measuring] = &[
    &time::Time,
    &questions::Questions,
    &share::Share,
    &pace::Pace,
    &lapses::Lapses,
    &days::DaysInARow,
];

/// What one fact adds to its row.
#[derive(Default)]
pub(crate) struct Mark {
    pub(crate) amount: i64,
    pub(crate) day: Option<Day>,
}

impl Mark {
    pub(crate) fn of(amount: i64) -> Self {
        Self { amount, day: None }
    }
}

/// What the facts of one row add up to.
#[derive(Default)]
pub(crate) struct Sum {
    pub(crate) total: i64,
    pub(crate) count: i64,
    pub(crate) days: BTreeSet<Day>,
    /// The moment of the newest fact of the row.
    pub(crate) newest: Option<Timestamp>,
}

impl Sum {
    pub(crate) fn add(&mut self, mark: Mark, at: Timestamp) {
        self.newest = self.newest.max(Some(at));
        self.total = self.total.saturating_add(mark.amount);
        self.count += 1;
        self.recall(mark);
    }

    /// Keeps the day of a mark from before the period.
    pub(crate) fn recall(&mut self, mark: Mark) {
        self.days.extend(mark.day);
    }

    /// `scale` times the total for each fact, to the nearest whole number.
    pub(crate) fn mean(&self, scale: i64) -> i64 {
        let whole = self.total.saturating_mul(scale);
        whole.saturating_add(self.count / 2) / self.count.max(1)
    }
}

/// The questions that the answers a card has seen show as known.
#[derive(Default)]
pub(crate) struct Earlier {
    pub(crate) known: HashSet<Uuid>,
}

/// Which facts, up to the last day of the period, a measure is given.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reach {
    /// Those of the period that pass the filters.
    Period,
    /// Those that pass the filters, also from before the period. What they mark
    /// counts towards the days of a row.
    Filtered,
    /// Every one. What a fact outside the card marks is dropped.
    Everything,
}

/// One thing the engine works out. A new one is a file and its line in the list.
pub(crate) trait Measuring: Sync {
    fn id(&self) -> &'static str;

    fn unit(&self) -> Unit;

    fn shapes(&self) -> &'static [Shape];

    fn splittable(&self) -> bool {
        true
    }

    /// The names of the counts that stand in columns after the value.
    fn beside(&self) -> &'static [&'static str] {
        &[]
    }

    fn reach(&self) -> Reach {
        Reach::Period
    }

    /// What a fact adds to its row, or nothing if the measure leaves it out.
    /// A card sees its facts in the order they happened.
    fn mark(&self, fact: &Fact, earlier: &mut Earlier) -> Option<Mark>;

    /// The value of a row, then the counts of [`Measuring::beside`].
    fn finish(&self, sum: &Sum, _: Period) -> Vec<i64> {
        vec![sum.total]
    }
}

pub(crate) fn named(id: &Label) -> Option<&'static dyn Measuring> {
    MEASURES
        .iter()
        .copied()
        .find(|measure| measure.id() == id.as_str())
}

pub(crate) fn catalogue() -> Vec<Measure> {
    let label = |name: &str| Label::new(name).ok();
    let splits = |measure: &dyn Measuring| {
        let names = SPLITS.iter().filter(|_| measure.splittable());
        names.filter_map(|&(name, ..)| label(name)).collect()
    };
    let listed = |&measure: &&dyn Measuring| {
        Some(Measure {
            id: label(measure.id())?,
            unit: measure.unit(),
            splits: splits(measure),
            shapes: measure.shapes().to_vec(),
        })
    };
    MEASURES.iter().filter_map(listed).collect()
}
