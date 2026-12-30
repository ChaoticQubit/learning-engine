use contract::{BookId, CaptureId, Scope};
use gateway_store::{ContentHash, StoreError};
use rusqlite::{Connection, params};

use crate::library;
use crate::record::{blob, owner, run};
use crate::videos;

/// Removes one video in the step of the caller.
pub(crate) fn video(
    connection: &Connection,
    scope: &Scope,
    id: CaptureId,
) -> Result<(), StoreError> {
    let removed = videos::kept(connection, scope, id)?;
    let (tenant, learner) = owner(scope);
    let statements = [
        "DELETE FROM marks WHERE tenant = ?1 AND learner = ?2 AND video = ?3
         AND state = 'waiting' AND id NOT IN
         (SELECT mark FROM questions WHERE mark IS NOT NULL)",
        "UPDATE marks SET video = NULL, number = NULL
         WHERE tenant = ?1 AND learner = ?2 AND video = ?3",
        "DELETE FROM video_pages WHERE tenant = ?1 AND learner = ?2 AND video = ?3",
        "DELETE FROM videos WHERE tenant = ?1 AND learner = ?2 AND id = ?3",
    ];
    for sql in statements {
        run(connection, sql, params![tenant, learner, blob(id)])?;
    }
    unused_file(connection, scope, removed.hash)
}

/// Removes one book and all that hangs on it, what points at a row before
/// the row.
pub(crate) fn book(connection: &Connection, scope: &Scope, id: BookId) -> Result<(), StoreError> {
    let shelved = library::find(connection, scope, id)?.ok_or(StoreError::NotFound)?;
    let videos = videos::of_book(connection, scope, id)?;
    let (tenant, learner) = owner(scope);
    let statements = [
        "DELETE FROM answers WHERE tenant = ?1 AND learner = ?2 AND question IN
         (SELECT id FROM questions WHERE tenant = ?1 AND learner = ?2 AND book = ?3)",
        "DELETE FROM questions WHERE tenant = ?1 AND learner = ?2 AND book = ?3",
        "DELETE FROM marks WHERE tenant = ?1 AND learner = ?2 AND book = ?3",
        "DELETE FROM video_pages WHERE tenant = ?1 AND learner = ?2 AND video IN
         (SELECT id FROM videos WHERE tenant = ?1 AND learner = ?2 AND book = ?3)",
        "DELETE FROM videos WHERE tenant = ?1 AND learner = ?2 AND book = ?3",
        "DELETE FROM sections WHERE tenant = ?1 AND learner = ?2 AND book = ?3",
        "DELETE FROM pages WHERE tenant = ?1 AND learner = ?2 AND book = ?3",
        "DELETE FROM books WHERE tenant = ?1 AND learner = ?2 AND id = ?3",
    ];
    for sql in statements {
        run(connection, sql, params![tenant, learner, blob(id)])?;
    }
    let hashes = videos.into_iter().map(|video| video.hash);
    for hash in hashes.chain([shelved.hash]) {
        unused_file(connection, scope, hash)?;
    }
    Ok(())
}

/// Removes the file unless a book or a video of the learner still names it.
fn unused_file(
    connection: &Connection,
    scope: &Scope,
    hash: ContentHash,
) -> Result<(), StoreError> {
    let sql = "DELETE FROM files WHERE tenant = ?1 AND learner = ?2 AND hash = ?3
        AND NOT EXISTS (SELECT 1 FROM books
            WHERE tenant = ?1 AND learner = ?2 AND books.hash = ?3)
        AND NOT EXISTS (SELECT 1 FROM videos
            WHERE tenant = ?1 AND learner = ?2 AND videos.hash = ?3)";
    let (tenant, learner) = owner(scope);
    let values = params![tenant, learner, hash.as_bytes()];
    run(connection, sql, values).map(drop)
}
