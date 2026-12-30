use async_trait::async_trait;
use contract::{BookId, CaptureId, Scope};
use gateway_store::{MarkStore, NewJob, StoreError, Video};

use crate::Fake;

#[async_trait]
impl MarkStore for Fake {
    async fn add_video(&self, _: &Scope, _: &Video, _: &[NewJob]) -> Result<(), StoreError> {
        Ok(())
    }

    async fn video(&self, _: &Scope, _: CaptureId) -> Result<Option<Video>, StoreError> {
        Ok(None)
    }

    async fn videos(&self, _: &Scope, _: BookId) -> Result<Vec<Video>, StoreError> {
        Err(StoreError::NotFound)
    }
}
