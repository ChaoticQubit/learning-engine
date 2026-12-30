use std::fmt;

use serde::{Deserialize, Serialize};

use crate::card::Topic;
use crate::label::Label;
use crate::measure::Unit;
use crate::period::Day;

/// The most rows of a table.
pub const MOST_ROWS: usize = 1200;
/// The most columns of a table.
pub const MOST_COLUMNS: usize = 8;

/// A column of a table. It has no unit when its cells are not numbers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Column {
    pub name: Label,
    pub unit: Option<Unit>,
}

impl Column {
    /// The column of a split, whose cells are not numbers.
    #[must_use]
    pub fn split(name: Label) -> Self {
        Self { name, unit: None }
    }

    /// A column of numbers of this unit.
    #[must_use]
    pub fn value(name: Label, unit: Unit) -> Self {
        Self {
            name,
            unit: Some(unit),
        }
    }
}

/// One value of a row. A number is in the unit of its column.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cell {
    Label(Label),
    Topic(Topic),
    Day(Day),
    Number(i64),
    Nothing,
}

/// Why a table was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableError {
    TooManyColumns,
    TooManyRows,
    Ragged,
    /// The count of rows in all is less than the rows given.
    FoundTooFew,
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyColumns => write!(f, "a table has more than {MOST_COLUMNS} columns"),
            Self::TooManyRows => write!(f, "a table has more than {MOST_ROWS} rows"),
            Self::Ragged => f.write_str("a row of a table is not as wide as its columns"),
            Self::FoundTooFew => f.write_str("a table counts fewer rows in all than it has"),
        }
    }
}

impl std::error::Error for TableError {}

/// What an engine answers to a card, for a screen to draw.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "UncheckedTable")]
pub struct Table {
    columns: Vec<Column>,
    rows: Vec<Vec<Cell>>,
    found: usize,
}

impl Table {
    pub fn new(columns: Vec<Column>, rows: Vec<Vec<Cell>>) -> Result<Self, TableError> {
        if columns.len() > MOST_COLUMNS {
            return Err(TableError::TooManyColumns);
        }
        if rows.len() > MOST_ROWS {
            return Err(TableError::TooManyRows);
        }
        if rows.iter().any(|row| row.len() != columns.len()) {
            return Err(TableError::Ragged);
        }
        let found = rows.len();
        Ok(Self {
            columns,
            rows,
            found,
        })
    }

    /// The same table, as the few rows out of `found` rows in all.
    pub fn out_of(self, found: usize) -> Result<Self, TableError> {
        if found < self.rows.len() {
            return Err(TableError::FoundTooFew);
        }
        Ok(Self { found, ..self })
    }

    /// How many rows there were in all, those not given among them.
    pub fn found(&self) -> usize {
        self.found
    }

    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    pub fn rows(&self) -> &[Vec<Cell>] {
        &self.rows
    }
}

#[derive(Deserialize)]
struct UncheckedTable {
    columns: Vec<Column>,
    rows: Vec<Vec<Cell>>,
    found: usize,
}

impl TryFrom<UncheckedTable> for Table {
    type Error = TableError;

    fn try_from(raw: UncheckedTable) -> Result<Self, TableError> {
        Self::new(raw.columns, raw.rows)?.out_of(raw.found)
    }
}
