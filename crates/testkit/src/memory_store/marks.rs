use async_trait::async_trait;
use contract::{BookId, CaptureId, Scope};
use gateway_store::{MarkStore, NewJob, StoreError, Video};

use super::MemoryStore;
use super::jobs::add_jobs;
use super::store::{State, find, known, owned};

#[async_trait]
impl MarkStore for MemoryStore {
    async fn add_video(
        &self,
        scope: &Scope,
        video: &Video,
        announce: &[NewJob],
    ) -> Result<(), StoreError> {
        self.step(|state| add_video(state, scope, video, announce))
    }

    async fn video(&self, scope: &Scope, id: CaptureId) -> Result<Option<Video>, StoreError> {
        self.step(|state| Ok(find(&state.videos, scope, &id).copied()))
    }

    async fn videos(&self, scope: &Scope, book: BookId) -> Result<Vec<Video>, StoreError> {
        self.step(|state| {
            find(&state.books, scope, &book).ok_or(StoreError::NotFound)?;
            let mut videos: Vec<Video> = owned(&state.videos, scope)
                .filter(|video| video.book == book)
                .copied()
                .collect();
            videos.sort_by_key(|video| (video.added, video.id));
            Ok(videos)
        })
    }
}

fn add_video(
    state: &mut State,
    scope: &Scope,
    video: &Video,
    announce: &[NewJob],
) -> Result<(), StoreError> {
    find(&state.books, scope, &video.book).ok_or(StoreError::NotFound)?;
    if known(&state.videos, scope, &video.id, |old| old == video)? {
        return Ok(());
    }
    let same_file = |old: &Video| old.book == video.book && old.hash == video.hash;
    if owned(&state.videos, scope).any(same_file) {
        return Err(StoreError::Duplicate);
    }
    state.videos.insert(video.id, (*scope, *video));
    add_jobs(state, scope, announce).map(drop)
}
