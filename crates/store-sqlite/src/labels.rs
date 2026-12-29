use contract::{BookId, Scope};
use gateway_store::StoreError;
use rusqlite::{Connection, params};

use crate::library::find;
use crate::record::{all, blob, column, id, owner, require, run};

pub(crate) fn read(
    connection: &Connection,
    scope: &Scope,
    book: BookId,
) -> Result<Vec<Option<String>>, StoreError> {
    require(
        find(connection, scope, book)?.is_some(),
        StoreError::NotFound,
    )?;
    let sql = "SELECT label FROM pages
               WHERE tenant = ?1 AND learner = ?2 AND book = ?3 ORDER BY page";
    let (tenant, learner) = owner(scope);
    let values = params![tenant, learner, blob(book)];
    all(connection, sql, values, |row| column(row, "label"))
}

/// Writes the labels and the mark that they were looked for in one step of the
/// caller, so that a stop between them leaves the book waiting.
pub(crate) fn keep(
    connection: &Connection,
    scope: &Scope,
    book: BookId,
    labels: &[Option<String>],
) -> Result<(), StoreError> {
    let (tenant, learner) = owner(scope);
    let mark = "UPDATE books SET labels_read = 1
                WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
    let marked = run(connection, mark, params![tenant, learner, blob(book)])?;
    require(marked == 1, StoreError::NotFound)?;
    let sql = "UPDATE pages SET label = ?5
               WHERE tenant = ?1 AND learner = ?2 AND book = ?3 AND page = ?4";
    for (page, label) in (0_u32..).zip(labels) {
        run(
            connection,
            sql,
            params![tenant, learner, blob(book), page, label],
        )?;
    }
    Ok(())
}

pub(crate) fn waiting(connection: &Connection) -> Result<Vec<(Scope, BookId)>, StoreError> {
    let sql = "SELECT id, tenant, learner FROM books WHERE labels_read = 0";
    all(connection, sql, [], |row| {
        let scope = Scope {
            tenant: id(row, "tenant")?,
            learner: id(row, "learner")?,
        };
        Ok((scope, id(row, "id")?))
    })
}
