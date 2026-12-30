use async_trait::async_trait;
use contract::{BookId, CaptureId, Scope, Timestamp};

use crate::{ContentHash, NewJob, StoreError};

/// A video of marked pages of one book. `hash` names its file in the store of
/// files, which the caller fills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Video {
    pub id: CaptureId,
    pub book: BookId,
    pub hash: ContentHash,
    pub added: Timestamp,
}

/// The videos of each learner and what was found in them. A write repeated
/// with the same id and content changes nothing. Ids are unique for everyone,
/// as those of books are.
#[async_trait]
pub trait MarkStore: Send + Sync {
    /// Saves the video and the `announce` jobs together, or nothing. No
    /// change saves no jobs. `NotFound` for a book the learner does not have,
    /// `Duplicate` for the file of another video of the book.
    async fn add_video(
        &self,
        scope: &Scope,
        video: &Video,
        announce: &[NewJob],
    ) -> Result<(), StoreError>;

    /// `None` for an id the learner does not have.
    async fn video(&self, scope: &Scope, id: CaptureId) -> Result<Option<Video>, StoreError>;

    /// The videos of a book by `added`, then id. `NotFound` for an unknown
    /// book.
    async fn videos(&self, scope: &Scope, book: BookId) -> Result<Vec<Video>, StoreError>;
}
