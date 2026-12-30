use contract::{CaptureId, PageIndex, Scope, VideoPage};
use gateway_store::{FilmedPage, StoreError};
use rusqlite::{Connection, Row, params};

use crate::book_marks;
use crate::record::{all, blob, column, name, named, owner, require, run};
use crate::videos;

/// Keeps one page of a video in the step of the caller.
pub(crate) fn keep(
    connection: &Connection,
    scope: &Scope,
    video: CaptureId,
    filmed: &FilmedPage,
) -> Result<(), StoreError> {
    let video = videos::find(connection, scope, video)?.ok_or(StoreError::NotFound)?;
    let (tenant, learner) = owner(scope);
    let number = filmed.number();
    let replaced = "DELETE FROM marks WHERE tenant = ?1 AND learner = ?2
                    AND video = ?3 AND number = ?4 AND state = 'waiting'";
    let values = params![tenant, learner, blob(video.id), number];
    run(connection, replaced, values)?;
    let sql = "INSERT OR REPLACE INTO video_pages
               (video, tenant, learner, number, page, state)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6)";
    let page = filmed.page().map(PageIndex::get);
    let state = name(&filmed.state())?;
    let values = params![blob(video.id), tenant, learner, number, page, state];
    run(connection, sql, values)?;
    book_marks::add(connection, scope, &video, filmed)
}

pub(crate) fn read(
    connection: &Connection,
    scope: &Scope,
    video: CaptureId,
) -> Result<Vec<VideoPage>, StoreError> {
    let found = videos::find(connection, scope, video)?;
    require(found.is_some(), StoreError::NotFound)?;
    let sql = "SELECT number, page, state FROM video_pages
               WHERE tenant = ?1 AND learner = ?2 AND video = ?3 ORDER BY number";
    let (tenant, learner) = owner(scope);
    let values = params![tenant, learner, blob(video)];
    all(connection, sql, values, page_from)
}

fn page_from(row: &Row<'_>) -> Result<VideoPage, StoreError> {
    let page: Option<u32> = column(row, "page")?;
    Ok(VideoPage {
        number: column(row, "number")?,
        page: page.map(PageIndex::new),
        state: named(row, "state")?,
    })
}
