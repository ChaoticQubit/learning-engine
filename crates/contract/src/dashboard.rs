use serde::{Deserialize, Serialize};

use crate::card::Card;
use crate::table::Table;
use crate::time::UtcOffset;

/// The cards a screen asks for, and how far the learner's clock stands from
/// UTC, which says what day today is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedCards {
    pub offset_minutes: UtcOffset,
    pub cards: Vec<Card>,
}

/// Why one card has no table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CardRefusal {
    UnknownMeasure,
    UnknownSplit,
    RepeatedSplit,
    UnfitFilter,
    TooManyRows,
    TooManyCards,
    /// A reason of a newer engine.
    #[serde(other)]
    Unknown,
}

/// What one card gets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CardAnswer {
    Table(Table),
    Refused(CardRefusal),
}
