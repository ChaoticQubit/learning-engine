use std::collections::BTreeMap;

use async_trait::async_trait;
use contract::{BookId, PageIndex, Scope, Timestamp};
use gateway_store::{
    Book, ContentHash, LibraryStore, NewJob, PageText, StoreError, StoredSection, Unfilled,
};
use rusqlite::{Connection, Row, params};

use crate::SqliteStore;
use crate::jobs::add_jobs;
use crate::labels;
use crate::open::{READ, WRITE};
use crate::record::{all, blob, column, exists, id, known, of_learner, one, owner, require, run};
use crate::removal;
use crate::sections;
use crate::unfilled;

type Pages = BTreeMap<PageIndex, String>;

#[async_trait]
impl LibraryStore for SqliteStore {
    async fn add_book(
        &self,
        scope: &Scope,
        book: &Book,
        pages: &[PageText],
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        let pages = by_index(pages)?;
        self.step(WRITE, |connection| {
            if already_shelved(connection, scope, book, &pages)? {
                return Ok(());
            }
            shelve(connection, scope, book, &pages)?;
            add_jobs(connection, scope, announce).map(drop)
        })
    }

    async fn books(&self, scope: &Scope) -> Result<Vec<Book>, StoreError> {
        let sql = "SELECT * FROM books
                   WHERE tenant = ?1 AND learner = ?2 ORDER BY added, id";
        self.step(READ, |connection| {
            all(connection, sql, owner(scope), book_from)
        })
    }

    async fn book(&self, scope: &Scope, id: BookId) -> Result<Option<Book>, StoreError> {
        self.step(READ, |connection| find(connection, scope, id))
    }

    async fn page(
        &self,
        scope: &Scope,
        book: BookId,
        page: PageIndex,
    ) -> Result<PageText, StoreError> {
        let sql = "SELECT text FROM pages
                   WHERE tenant = ?1 AND learner = ?2 AND book = ?3 AND page = ?4";
        let (tenant, learner) = owner(scope);
        let values = params![tenant, learner, blob(book), page.get()];
        let text = self
            .step(READ, |connection| {
                one(connection, sql, values, |row| column(row, "text"))
            })?
            .ok_or(StoreError::NotFound)?;
        Ok(PageText { page, text })
    }

    async fn labels(&self, scope: &Scope, book: BookId) -> Result<Vec<Option<String>>, StoreError> {
        self.step(READ, |connection| labels::read(connection, scope, book))
    }

    async fn set_labels(
        &self,
        scope: &Scope,
        book: BookId,
        labels: &[Option<String>],
    ) -> Result<(), StoreError> {
        self.step(WRITE, |connection| {
            labels::keep(connection, scope, book, labels)
        })
    }

    async fn sections(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Vec<StoredSection>, StoreError> {
        self.step(READ, |connection| sections::read(connection, scope, book))
    }

    async fn set_sections(
        &self,
        scope: &Scope,
        book: BookId,
        sections: &[StoredSection],
    ) -> Result<(), StoreError> {
        self.step(WRITE, |connection| {
            sections::keep(connection, scope, book, sections)
        })
    }

    async fn remove_book(&self, scope: &Scope, id: BookId) -> Result<(), StoreError> {
        self.step(WRITE, |connection| removal::book(connection, scope, id))
    }

    async fn unfilled(&self) -> Result<Vec<Unfilled>, StoreError> {
        self.step(READ, unfilled::waiting)
    }
}

/// The pages of a new book, where the same page twice counts once.
fn by_index(pages: &[PageText]) -> Result<Pages, StoreError> {
    let mut indexed = Pages::new();
    for page in pages {
        let text = indexed
            .entry(page.page)
            .or_insert_with(|| page.text.clone());
        if *text != page.text {
            return Err(StoreError::Duplicate);
        }
    }
    Ok(indexed)
}

fn already_shelved(
    connection: &Connection,
    scope: &Scope,
    book: &Book,
    pages: &Pages,
) -> Result<bool, StoreError> {
    let taken = "SELECT 1 FROM books WHERE id = ?1";
    known(connection, taken, blob(book.id), || {
        let same = find(connection, scope, book.id)?.is_some_and(|old| old == *book);
        Ok(same && pages_of(connection, scope, book.id)? == *pages)
    })
}

fn shelve(
    connection: &Connection,
    scope: &Scope,
    book: &Book,
    pages: &Pages,
) -> Result<(), StoreError> {
    let (tenant, learner) = owner(scope);
    let hash = book.hash.as_bytes();
    let same_file = "SELECT 1 FROM books WHERE tenant = ?1 AND learner = ?2 AND hash = ?3";
    let held = exists(connection, same_file, params![tenant, learner, hash])?;
    require(!held, StoreError::Duplicate)?;
    let insert = "INSERT INTO books (id, tenant, learner, title, hash, added)
                  VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
    let added = book.added.as_millis();
    let values = params![blob(book.id), tenant, learner, book.title, hash, added];
    run(connection, insert, values)?;
    let insert = "INSERT INTO pages (book, tenant, learner, page, text)
                  VALUES (?1, ?2, ?3, ?4, ?5)";
    for (page, text) in pages {
        let values = params![blob(book.id), tenant, learner, page.get(), text];
        run(connection, insert, values)?;
    }
    Ok(())
}

/// Runs `mark`, which writes on one book of the learner that its file was
/// looked at. `NotFound` for an unknown one.
pub(crate) fn looked_at(
    connection: &Connection,
    scope: &Scope,
    book: BookId,
    mark: &str,
) -> Result<(), StoreError> {
    let (tenant, learner) = owner(scope);
    let marked = run(connection, mark, params![tenant, learner, blob(book)])?;
    require(marked == 1, StoreError::NotFound)
}

pub(crate) fn find(
    connection: &Connection,
    scope: &Scope,
    book: BookId,
) -> Result<Option<Book>, StoreError> {
    let sql = "SELECT * FROM books
               WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
    of_learner(connection, sql, scope, blob(book), book_from)
}

fn pages_of(connection: &Connection, scope: &Scope, book: BookId) -> Result<Pages, StoreError> {
    let sql = "SELECT page, text FROM pages
               WHERE tenant = ?1 AND learner = ?2 AND book = ?3";
    let (tenant, learner) = owner(scope);
    let rows = all(
        connection,
        sql,
        params![tenant, learner, blob(book)],
        |row| Ok((PageIndex::new(column(row, "page")?), column(row, "text")?)),
    )?;
    Ok(rows.into_iter().collect())
}

fn book_from(row: &Row<'_>) -> Result<Book, StoreError> {
    Ok(Book {
        id: id(row, "id")?,
        title: column(row, "title")?,
        hash: ContentHash::from_bytes(column(row, "hash")?),
        added: Timestamp::from_millis(column(row, "added")?),
    })
}
