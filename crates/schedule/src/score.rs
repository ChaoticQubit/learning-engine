use std::fmt;

use contract::Timestamp;

use crate::history::DAY_MILLIS;
use crate::recall::Recall;
use crate::schedule::Schedule;

const MONTH_MILLIS: i64 = 30 * DAY_MILLIS as i64;

impl Schedule {
    /// Like `chance`, but looks 30 days ahead of `now`, stopping at the latest
    /// moment a `Timestamp` can hold.
    pub fn chance_in_a_month(&self, recall: &Recall, now: Timestamp) -> f64 {
        let later = now.as_millis().saturating_add(MONTH_MILLIS);
        self.chance(recall, Timestamp::from_millis(later))
    }
}

/// One item of a score: how much it matters and how well it is known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScoreItem {
    pub weight: f64,
    /// Recall probability a month ahead. Use `None` for an item that only has
    /// `Unsure` answers or none at all.
    pub chance: Option<f64>,
}

/// How well a set of weighted items will be remembered in a month.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Score {
    points: f64,
    coverage: f64,
}

impl Score {
    /// `None` when there are no items. An error names the first bad item,
    /// counted from 0.
    pub fn of(items: impl IntoIterator<Item = ScoreItem>) -> Result<Option<Self>, ScoreError> {
        let items = items.into_iter().enumerate().map(checked);
        let items = items.collect::<Result<Vec<_>, _>>()?;
        Ok((!items.is_empty()).then(|| Self::sum(&items)))
    }

    /// From 0 to 100, where an item without a chance counts as 0.
    pub const fn points(&self) -> f64 {
        self.points
    }

    /// The share of items that have a chance, from 0 to 1, without weights.
    pub const fn coverage(&self) -> f64 {
        self.coverage
    }

    /// Weights are divided by the largest one, so no sum can reach infinity
    /// and the total weight never drops below 1.
    fn sum(items: &[ScoreItem]) -> Self {
        let largest = items.iter().map(|item| item.weight).fold(0.0, f64::max);
        let (mut total, mut known, mut answered) = (0.0, 0.0, 0.0);
        for item in items {
            let weight = item.weight / largest;
            total += weight;
            known += weight * item.chance.unwrap_or(0.0);
            answered += f64::from(u8::from(item.chance.is_some()));
        }
        Self {
            points: 100.0 * (known / total),
            coverage: answered / items.len() as f64,
        }
    }
}

/// Why the items have no score.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScoreError {
    /// The weight of this item is not a finite number above 0.
    Weight { position: usize },
    /// The chance of this item is not between 0 and 1.
    Chance { position: usize },
}

impl fmt::Display for ScoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Weight { position } => write!(
                f,
                "the weight of the item at position {position} is not a finite number above 0"
            ),
            Self::Chance { position } => write!(
                f,
                "the chance of the item at position {position} is not from 0 to 1"
            ),
        }
    }
}

impl std::error::Error for ScoreError {}

fn checked((position, item): (usize, ScoreItem)) -> Result<ScoreItem, ScoreError> {
    if !(item.weight.is_finite() && item.weight > 0.0) {
        return Err(ScoreError::Weight { position });
    }
    match item.chance {
        Some(chance) if !(0.0..=1.0).contains(&chance) => Err(ScoreError::Chance { position }),
        _ => Ok(item),
    }
}
