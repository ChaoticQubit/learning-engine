use contract::{
    BookId, HighlightId, Mark, MarkState, MarkWords, NewMark, PageIndex, Scope, Sureness,
};
use gateway_store::{FilmedPage, Question, StoreError, Video, in_page_order, unsaved};
use rusqlite::{Connection, Row, params};

use crate::library::find as find_book;
use crate::record::{
    all, blob, column, damaged, exists, id, json, name, named, optional_id, owner, parsed, require,
    run,
};

pub(crate) fn read(
    connection: &Connection,
    scope: &Scope,
    book: BookId,
) -> Result<Vec<Mark>, StoreError> {
    let found = find_book(connection, scope, book)?;
    require(found.is_some(), StoreError::NotFound)?;
    let sql = "SELECT * FROM marks WHERE tenant = ?1 AND learner = ?2 AND book = ?3";
    let (tenant, learner) = owner(scope);
    let values = params![tenant, learner, blob(book)];
    let mut marks = all(connection, sql, values, mark_from)?;
    in_page_order(&mut marks);
    Ok(marks)
}

/// Saves as waiting the marks of a page that the learner does not have yet.
pub(crate) fn add(
    connection: &Connection,
    scope: &Scope,
    video: &Video,
    filmed: &FilmedPage,
) -> Result<(), StoreError> {
    let Some(page) = filmed.page() else {
        return Ok(());
    };
    let sql = "SELECT * FROM marks
               WHERE tenant = ?1 AND learner = ?2 AND book = ?3 AND page = ?4";
    let (tenant, learner) = owner(scope);
    let values = params![tenant, learner, blob(video.book), page.get()];
    let saved = all(connection, sql, values, mark_from)?;
    for mark in unsaved(page, filmed.marks(), &saved) {
        let taken = "SELECT 1 FROM marks WHERE id = ?1";
        let held = exists(connection, taken, [blob(mark.id)])?;
        require(!held, StoreError::Duplicate)?;
        insert(connection, scope, (video, filmed.number()), page, mark)?;
    }
    Ok(())
}

fn insert(
    connection: &Connection,
    scope: &Scope,
    (video, number): (&Video, u32),
    page: PageIndex,
    mark: &NewMark,
) -> Result<(), StoreError> {
    let (tenant, learner) = owner(scope);
    let sql = "INSERT INTO marks
        (id, tenant, learner, book, video, number, page, kind, ranges, words, sure, state)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)";
    let values = params![
        blob(mark.id),
        tenant,
        learner,
        blob(video.book),
        blob(video.id),
        number,
        page.get(),
        name(&mark.kind)?,
        json(&mark.ranges)?,
        mark.words.as_str(),
        mark.sure.get(),
        name(&MarkState::Waiting)?,
    ];
    run(connection, sql, values)?;
    Ok(())
}

pub(crate) fn set_state(
    connection: &Connection,
    scope: &Scope,
    mark: HighlightId,
    state: MarkState,
) -> Result<(), StoreError> {
    let sql = "UPDATE marks SET state = ?4
               WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
    let (tenant, learner) = owner(scope);
    let values = params![tenant, learner, blob(mark), name(&state)?];
    let changed = run(connection, sql, values)?;
    require(changed > 0, StoreError::NotFound)
}

/// `NotFound` when the question names a mark that is not one of the learner's
/// marks of its book.
pub(crate) fn named_by(
    connection: &Connection,
    scope: &Scope,
    question: &Question,
) -> Result<(), StoreError> {
    let Some(mark) = question.mark else {
        return Ok(());
    };
    let sql = "SELECT 1 FROM marks
               WHERE tenant = ?1 AND learner = ?2 AND id = ?3 AND book = ?4";
    let (tenant, learner) = owner(scope);
    let values = params![tenant, learner, blob(mark), question.book.map(blob)];
    require(exists(connection, sql, values)?, StoreError::NotFound)
}

fn mark_from(row: &Row<'_>) -> Result<Mark, StoreError> {
    let words: String = column(row, "words")?;
    let page = PageIndex::new(column(row, "page")?);
    Ok(Mark {
        video: optional_id(row, "video")?,
        book: id(row, "book")?,
        page,
        state: named(row, "state")?,
        questions: 0,
        found: NewMark {
            id: id(row, "id")?,
            kind: named(row, "kind")?,
            ranges: parsed(row, "ranges")?,
            words: MarkWords::try_from(words).map_err(|_| damaged("words"))?,
            sure: Sureness::try_from(column::<f32>(row, "sure")?)
                .map_err(|_| damaged("how sure a mark is"))?,
        },
    })
}
