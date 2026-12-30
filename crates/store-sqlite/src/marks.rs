use async_trait::async_trait;
use contract::{BookId, CaptureId, HighlightId, Mark, MarkState, Scope, VideoPage};
use gateway_store::{FilmedPage, MarkStore, NewJob, StoreError, Video};

use crate::SqliteStore;
use crate::book_marks;
use crate::filmed_pages;
use crate::jobs::add_jobs;
use crate::open::{READ, WRITE};
use crate::removal;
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

    async fn set_video_stopped(
        &self,
        scope: &Scope,
        video: CaptureId,
        stopped: bool,
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        self.step(WRITE, |connection| {
            videos::set_stopped(connection, scope, video, stopped)?;
            add_jobs(connection, scope, announce).map(drop)
        })
    }

    async fn video(&self, scope: &Scope, id: CaptureId) -> Result<Option<Video>, StoreError> {
        self.step(READ, |connection| videos::find(connection, scope, id))
    }

    async fn videos(&self, scope: &Scope, book: BookId) -> Result<Vec<Video>, StoreError> {
        self.step(READ, |connection| videos::of_book(connection, scope, book))
    }

    async fn keep_page(
        &self,
        scope: &Scope,
        video: CaptureId,
        page: &FilmedPage,
    ) -> Result<(), StoreError> {
        self.step(WRITE, |connection| {
            filmed_pages::keep(connection, scope, video, page)
        })
    }

    async fn video_pages(
        &self,
        scope: &Scope,
        video: CaptureId,
    ) -> Result<Vec<VideoPage>, StoreError> {
        self.step(READ, |connection| {
            filmed_pages::read(connection, scope, video)
        })
    }

    async fn marks(&self, scope: &Scope, book: BookId) -> Result<Vec<Mark>, StoreError> {
        self.step(READ, |connection| book_marks::read(connection, scope, book))
    }

    async fn set_mark_state(
        &self,
        scope: &Scope,
        mark: HighlightId,
        state: MarkState,
    ) -> Result<(), StoreError> {
        self.step(WRITE, |connection| {
            book_marks::set_state(connection, scope, mark, state)
        })
    }

    async fn remove_video(&self, scope: &Scope, video: CaptureId) -> Result<(), StoreError> {
        self.step(WRITE, |connection| removal::video(connection, scope, video))
    }
}
