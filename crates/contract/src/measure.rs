use serde::{Deserialize, Serialize};

use crate::label::Label;

/// What the numbers of a measure count. A share is in ten-thousandths, so
/// 10000 is all of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Unit {
    Count,
    Milliseconds,
    Share,
    /// A unit of a newer engine.
    #[serde(other)]
    Unknown,
}

/// How a screen can draw a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Shape {
    Figure,
    Bars,
    Line,
    Ring,
    HeatMap,
    Table,
    /// A shape of a newer engine.
    #[serde(other)]
    Unknown,
}

/// One thing an engine can work out, with what it can be split by and the
/// shapes that suit it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Measure {
    pub id: Label,
    pub unit: Unit,
    pub splits: Vec<Label>,
    pub shapes: Vec<Shape>,
}
