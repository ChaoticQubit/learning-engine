use contract::{BookId, PageIndex, Place, Scope};
use gateway_store::{StoreError, StoredSection};
use rusqlite::{Connection, Row, params};

use crate::library::find;
use crate::record::{all, blob, column, name, named, owner, require, run};

pub(crate) fn read(
    connection: &Connection,
    scope: &Scope,
    book: BookId,
) -> Result<Vec<StoredSection>, StoreError> {
    require(
        find(connection, scope, book)?.is_some(),
        StoreError::NotFound,
    )?;
    let sql = "SELECT title, level, role, start_page, start_character FROM sections
               WHERE tenant = ?1 AND learner = ?2 AND book = ?3 ORDER BY number";
    let (tenant, learner) = owner(scope);
    let values = params![tenant, learner, blob(book)];
    all(connection, sql, values, section_from)
}

/// Replaces the sections and writes the mark that they were looked for in one
/// step of the caller.
pub(crate) fn keep(
    connection: &Connection,
    scope: &Scope,
    book: BookId,
    sections: &[StoredSection],
) -> Result<(), StoreError> {
    let (tenant, learner) = owner(scope);
    let mark = "UPDATE books SET outline_read = 1
                WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
    let marked = run(connection, mark, params![tenant, learner, blob(book)])?;
    require(marked == 1, StoreError::NotFound)?;
    let old = "DELETE FROM sections WHERE tenant = ?1 AND learner = ?2 AND book = ?3";
    run(connection, old, params![tenant, learner, blob(book)])?;
    let sql = "INSERT INTO sections
               (tenant, learner, book, number, title, level, role, start_page, start_character)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)";
    for (number, section) in (0_u32..).zip(sections) {
        let values = params![
            tenant,
            learner,
            blob(book),
            number,
            section.title,
            section.level,
            name(&section.role)?,
            section.start.page.get(),
            section.start.character,
        ];
        run(connection, sql, values)?;
    }
    Ok(())
}

fn section_from(row: &Row<'_>) -> Result<StoredSection, StoreError> {
    Ok(StoredSection {
        title: column(row, "title")?,
        level: column(row, "level")?,
        role: named(row, "role")?,
        start: Place {
            page: PageIndex::new(column(row, "start_page")?),
            character: column(row, "start_character")?,
        },
    })
}
