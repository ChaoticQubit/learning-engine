use contract::{BookId, CaptureId, Scope, Timestamp};
use gateway_store::{ContentHash, StoreError, Video};
use rusqlite::{Connection, Row, params};

use crate::library::find as find_book;
use crate::record::{all, blob, column, exists, id, known, of_learner, owner, require, run};

/// Saves the video, and says whether it is new.
pub(crate) fn add(
    connection: &Connection,
    scope: &Scope,
    video: &Video,
) -> Result<bool, StoreError> {
    let book = find_book(connection, scope, video.book)?;
    require(book.is_some(), StoreError::NotFound)?;
    let taken = "SELECT 1 FROM videos WHERE id = ?1";
    let same = || {
        let old = find(connection, scope, video.id)?;
        let stopped = video.stopped;
        Ok(old.map(|old| Video { stopped, ..old }) == Some(*video))
    };
    if known(connection, taken, blob(video.id), same)? {
        return Ok(false);
    }
    let (tenant, learner) = owner(scope);
    let hash = video.hash.as_bytes();
    let same_file = "SELECT 1 FROM videos
                     WHERE tenant = ?1 AND learner = ?2 AND book = ?3 AND hash = ?4";
    let values = params![tenant, learner, blob(video.book), hash];
    let held = exists(connection, same_file, values)?;
    require(!held, StoreError::Duplicate)?;
    let insert = "INSERT INTO videos (id, tenant, learner, book, hash, added, stopped)
                  VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";
    let added = video.added.as_millis();
    let values = params![
        blob(video.id),
        tenant,
        learner,
        blob(video.book),
        hash,
        added,
        video.stopped
    ];
    run(connection, insert, values)?;
    Ok(true)
}

pub(crate) fn set_stopped(
    connection: &Connection,
    scope: &Scope,
    video: CaptureId,
    stopped: bool,
) -> Result<(), StoreError> {
    let sql = "UPDATE videos SET stopped = ?4
               WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
    let (tenant, learner) = owner(scope);
    let values = params![tenant, learner, blob(video), stopped];
    let changed = run(connection, sql, values)?;
    require(changed > 0, StoreError::NotFound)
}

pub(crate) fn find(
    connection: &Connection,
    scope: &Scope,
    video: CaptureId,
) -> Result<Option<Video>, StoreError> {
    let sql = "SELECT * FROM videos WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
    of_learner(connection, sql, scope, blob(video), video_from)
}

/// The video, or `NotFound`.
pub(crate) fn kept(
    connection: &Connection,
    scope: &Scope,
    video: CaptureId,
) -> Result<Video, StoreError> {
    find(connection, scope, video)?.ok_or(StoreError::NotFound)
}

pub(crate) fn of_book(
    connection: &Connection,
    scope: &Scope,
    book: BookId,
) -> Result<Vec<Video>, StoreError> {
    let found = find_book(connection, scope, book)?;
    require(found.is_some(), StoreError::NotFound)?;
    let sql = "SELECT * FROM videos
               WHERE tenant = ?1 AND learner = ?2 AND book = ?3 ORDER BY added, id";
    let (tenant, learner) = owner(scope);
    all(
        connection,
        sql,
        params![tenant, learner, blob(book)],
        video_from,
    )
}

fn video_from(row: &Row<'_>) -> Result<Video, StoreError> {
    Ok(Video {
        id: id(row, "id")?,
        book: id(row, "book")?,
        hash: ContentHash::from_bytes(column(row, "hash")?),
        added: Timestamp::from_millis(column(row, "added")?),
        stopped: column(row, "stopped")?,
    })
}
