use std::cmp::Reverse;

use contract::{MOST_SPLITS, Timestamp, Top};

use crate::measures::Sum;
use crate::splits::Key;

/// One row before it becomes cells, so that a dropped row costs no cell.
pub(crate) struct Row<'facts> {
    pub(crate) keys: [Key<'facts>; MOST_SPLITS],
    pub(crate) numbers: Vec<i64>,
    /// Whether a fact of the card is in the row.
    pub(crate) counted: bool,
    newest: Option<Timestamp>,
}

impl<'facts> Row<'facts> {
    pub(crate) fn new(keys: [Key<'facts>; MOST_SPLITS], sum: &Sum, numbers: Vec<i64>) -> Self {
        Self {
            keys,
            numbers,
            counted: sum.count > 0,
            newest: sum.newest,
        }
    }
}

/// Keeps the rows of `top`, in its order. Rows that tie stay as they stood.
pub(crate) fn cut(rows: &mut Vec<Row>, top: Top) {
    let count = match top {
        Top::Most(count) => {
            rows.sort_by_key(|row| Reverse(row.numbers.first().copied()));
            count
        }
        Top::Last(count) => {
            rows.sort_by_key(|row| Reverse(row.newest));
            count
        }
    };
    rows.truncate(count.get());
}
