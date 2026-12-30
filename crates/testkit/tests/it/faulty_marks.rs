use async_trait::async_trait;
use contract::{BookId, CaptureId, HighlightId, Mark, MarkState, Scope, VideoPage};
use gateway_store::{FilmedPage, MarkStore, NewJob, StoreError, Video};

use crate::Faulty;

#[async_trait]
impl MarkStore for Faulty {
    async fn add_video(
        &self,
        scope: &Scope,
        video: &Video,
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        let announce = self.announced(announce);
        self.real
            .add_video(&self.scope(scope), video, announce)
            .await
    }

    async fn set_video_stopped(
        &self,
        scope: &Scope,
        video: CaptureId,
        stopped: bool,
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        let announce = self.announced(announce);
        let scope = self.scope(scope);
        self.real
            .set_video_stopped(&scope, video, stopped, announce)
            .await
    }

    async fn video(&self, scope: &Scope, id: CaptureId) -> Result<Option<Video>, StoreError> {
        self.real.video(&self.scope(scope), id).await
    }

    async fn videos(&self, scope: &Scope, book: BookId) -> Result<Vec<Video>, StoreError> {
        self.real.videos(&self.scope(scope), book).await
    }

    async fn keep_page(
        &self,
        scope: &Scope,
        video: CaptureId,
        page: &FilmedPage,
    ) -> Result<(), StoreError> {
        self.real.keep_page(&self.scope(scope), video, page).await
    }

    async fn video_pages(
        &self,
        scope: &Scope,
        video: CaptureId,
    ) -> Result<Vec<VideoPage>, StoreError> {
        self.real.video_pages(&self.scope(scope), video).await
    }

    async fn marks(&self, scope: &Scope, book: BookId) -> Result<Vec<Mark>, StoreError> {
        self.real.marks(&self.scope(scope), book).await
    }

    async fn set_mark_state(
        &self,
        scope: &Scope,
        mark: HighlightId,
        state: MarkState,
    ) -> Result<(), StoreError> {
        self.real
            .set_mark_state(&self.scope(scope), mark, state)
            .await
    }

    async fn remove_video(&self, scope: &Scope, video: CaptureId) -> Result<(), StoreError> {
        self.real.remove_video(&self.scope(scope), video).await
    }
}
