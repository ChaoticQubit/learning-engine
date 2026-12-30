use contract::{CaptureId, Scope};
use gateway_store::{ContentHash, StoreError};
use rusqlite::{Connection, params};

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
         AND state = 'waiting'",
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
