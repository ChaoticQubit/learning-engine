use async_trait::async_trait;
use contract::{BookId, CaptureId, Scope};
use gateway_store::{MarkStore, NewJob, StoreError, Video};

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

    async fn video(&self, scope: &Scope, id: CaptureId) -> Result<Option<Video>, StoreError> {
        self.real.video(&self.scope(scope), id).await
    }

    async fn videos(&self, scope: &Scope, book: BookId) -> Result<Vec<Video>, StoreError> {
        self.real.videos(&self.scope(scope), book).await
    }
}
