use contract::{BookId, PageIndex, Place, Scope, Timestamp};
use gateway_store::{PlacedQuestion, StoreError};
use rusqlite::{Connection, Row, params};

use crate::record::{all, blob, column, damaged, named, owner};

pub(crate) fn of_book(
    connection: &Connection,
    scope: &Scope,
    book: BookId,
) -> Result<Vec<PlacedQuestion>, StoreError> {
    let sql = "SELECT quote_page, quote_start, state, due FROM questions
               WHERE tenant = ?1 AND learner = ?2 AND book = ?3
               ORDER BY quote_page, quote_start, id";
    let (tenant, learner) = owner(scope);
    all(
        connection,
        sql,
        params![tenant, learner, blob(book)],
        placed_from,
    )
}

fn placed_from(row: &Row<'_>) -> Result<PlacedQuestion, StoreError> {
    let page: Option<u32> = column(row, "quote_page")?;
    let start: Option<u32> = column(row, "quote_start")?;
    let place = match (page, start) {
        (None, None) => None,
        (Some(page), Some(character)) => Some(Place {
            page: PageIndex::new(page),
            character,
        }),
        _ => return Err(damaged("the place of a question")),
    };
    let due: Option<i64> = column(row, "due")?;
    Ok(PlacedQuestion {
        place,
        state: named(row, "state")?,
        due: due.map(Timestamp::from_millis),
    })
}
