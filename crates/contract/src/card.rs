use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::label::Label;
use crate::period::Period;
use crate::table::Cell;
use crate::top::Top;

/// The most splits of a card: a heat map of weekday by hour needs two.
pub const MOST_SPLITS: usize = 2;
/// The most filters of a card.
pub const MOST_FILTERS: usize = 8;

/// One thing that something is about, such as a book or a question. A list of
/// topics goes from the widest to the narrowest.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Topic {
    pub kind: Label,
    pub id: Uuid,
}

impl Topic {
    /// `None` for a kind that is no label.
    pub fn named(kind: &str, id: Uuid) -> Option<Self> {
        let kind = Label::new(kind).ok()?;
        Some(Self { kind, id })
    }
}

/// What a card keeps in: what stands in the row of `value` when a table is
/// split by `split`, so that a screen hands back what was pressed.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Filter {
    pub split: Label,
    pub value: Cell,
}

impl Filter {
    pub fn new(split: Label, value: Cell) -> Self {
        Self { split, value }
    }
}

/// Why a card was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardError {
    TooManySplits,
    TooManyFilters,
}

impl fmt::Display for CardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManySplits => write!(f, "a card has more than {MOST_SPLITS} splits"),
            Self::TooManyFilters => write!(f, "a card has more than {MOST_FILTERS} filters"),
        }
    }
}

impl std::error::Error for CardError {}

/// What a screen asks for: one measure, how it is split, over which days, of
/// what, and whether only a few rows of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "UncheckedCard")]
pub struct Card {
    measure: Label,
    splits: Vec<Label>,
    period: Period,
    filters: Vec<Filter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top: Option<Top>,
}

impl Card {
    pub fn new(
        measure: Label,
        splits: Vec<Label>,
        period: Period,
        filters: Vec<Filter>,
    ) -> Result<Self, CardError> {
        if splits.len() > MOST_SPLITS {
            return Err(CardError::TooManySplits);
        }
        if filters.len() > MOST_FILTERS {
            return Err(CardError::TooManyFilters);
        }
        Ok(Self {
            measure,
            splits,
            period,
            filters,
            top: None,
        })
    }

    /// The same card, asking only for the rows of `top`.
    pub fn with_top(self, top: Top) -> Self {
        Self {
            top: Some(top),
            ..self
        }
    }

    pub fn top(&self) -> Option<Top> {
        self.top
    }

    pub fn measure(&self) -> &Label {
        &self.measure
    }

    pub fn splits(&self) -> &[Label] {
        &self.splits
    }

    pub fn period(&self) -> Period {
        self.period
    }

    pub fn filters(&self) -> &[Filter] {
        &self.filters
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UncheckedCard {
    measure: Label,
    splits: Vec<Label>,
    period: Period,
    filters: Vec<Filter>,
    #[serde(default)]
    top: Option<Top>,
}

impl TryFrom<UncheckedCard> for Card {
    type Error = CardError;

    fn try_from(raw: UncheckedCard) -> Result<Self, CardError> {
        let card = Self::new(raw.measure, raw.splits, raw.period, raw.filters)?;
        Ok(Self {
            top: raw.top,
            ..card
        })
    }
}
