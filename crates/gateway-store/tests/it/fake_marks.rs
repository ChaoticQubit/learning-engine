use async_trait::async_trait;
use contract::{BookId, CaptureId, HighlightId, Mark, MarkState, Scope, VideoPage};
use gateway_store::{FilmedPage, MarkStore, NewJob, StoreError, Video};

use crate::Fake;

#[async_trait]
impl MarkStore for Fake {
    async fn add_video(&self, _: &Scope, _: &Video, _: &[NewJob]) -> Result<(), StoreError> {
        Ok(())
    }

    async fn set_video_stopped(
        &self,
        _: &Scope,
        _: CaptureId,
        _: bool,
        _: &[NewJob],
    ) -> Result<(), StoreError> {
        Ok(())
    }

    async fn video(&self, _: &Scope, _: CaptureId) -> Result<Option<Video>, StoreError> {
        Ok(None)
    }

    async fn videos(&self, _: &Scope, _: BookId) -> Result<Vec<Video>, StoreError> {
        Err(StoreError::NotFound)
    }

    async fn keep_page(&self, _: &Scope, _: CaptureId, _: &FilmedPage) -> Result<(), StoreError> {
        Ok(())
    }

    async fn video_pages(&self, _: &Scope, _: CaptureId) -> Result<Vec<VideoPage>, StoreError> {
        Ok(Vec::new())
    }

    async fn marks(&self, _: &Scope, _: BookId) -> Result<Vec<Mark>, StoreError> {
        Ok(Vec::new())
    }

    async fn set_mark_state(
        &self,
        _: &Scope,
        _: HighlightId,
        _: MarkState,
    ) -> Result<(), StoreError> {
        Ok(())
    }

    async fn remove_video(&self, _: &Scope, _: CaptureId) -> Result<(), StoreError> {
        Ok(())
    }
}
