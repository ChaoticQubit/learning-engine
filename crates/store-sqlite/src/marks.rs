use async_trait::async_trait;
use contract::{BookId, CaptureId, Scope};
use gateway_store::{MarkStore, NewJob, StoreError, Video};

use crate::SqliteStore;
use crate::jobs::add_jobs;
use crate::open::{READ, WRITE};
use crate::videos;

#[async_trait]
impl MarkStore for SqliteStore {
    async fn add_video(
        &self,
        scope: &Scope,
        video: &Video,
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        self.step(WRITE, |connection| {
            if videos::add(connection, scope, video)? {
                add_jobs(connection, scope, announce)?;
            }
            Ok(())
        })
    }

    async fn video(&self, scope: &Scope, id: CaptureId) -> Result<Option<Video>, StoreError> {
        self.step(READ, |connection| videos::find(connection, scope, id))
    }

    async fn videos(&self, scope: &Scope, book: BookId) -> Result<Vec<Video>, StoreError> {
        self.step(READ, |connection| videos::of_book(connection, scope, book))
    }
}
