use async_trait::async_trait;
use contract::{BookId, CaptureId, HighlightId, Mark, MarkState, Scope, Timestamp, VideoPage};

use crate::{ContentHash, FilmedPage, NewJob, StoreError};

/// A video of marked pages of one book. `hash` names its file in the store of
/// files, which the caller fills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Video {
    pub id: CaptureId,
    pub book: BookId,
    pub hash: ContentHash,
    pub added: Timestamp,
    /// The learner stopped the reading of it.
    pub stopped: bool,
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

    /// Keeps whether the video is stopped and saves the `announce` jobs, all or
    /// nothing. `NotFound` for an unknown video.
    async fn set_video_stopped(
        &self,
        scope: &Scope,
        video: CaptureId,
        stopped: bool,
        announce: &[NewJob],
    ) -> Result<(), StoreError>;

    /// `None` for an id the learner does not have.
    async fn video(&self, scope: &Scope, id: CaptureId) -> Result<Option<Video>, StoreError>;

    /// The videos of a book by `added`, then id. `NotFound` for an unknown
    /// book.
    async fn videos(&self, scope: &Scope, book: BookId) -> Result<Vec<Video>, StoreError>;

    /// Keeps what became of one page of a video, all or nothing. The waiting
    /// marks that this page gave before are replaced; kept and removed ones
    /// stay, and so does one that a question names. Which marks are added is what [`unsaved`](crate::unsaved) says.
    /// `Duplicate` for the id of a mark of another page or learner.
    async fn keep_page(
        &self,
        scope: &Scope,
        video: CaptureId,
        page: &FilmedPage,
    ) -> Result<(), StoreError>;

    /// The pages of a video by number. `NotFound` for an unknown video.
    async fn video_pages(
        &self,
        scope: &Scope,
        video: CaptureId,
    ) -> Result<Vec<VideoPage>, StoreError>;

    /// The marks of a book in every state, as
    /// [`in_page_order`](crate::in_page_order) has them. `NotFound` for an
    /// unknown book.
    async fn marks(&self, scope: &Scope, book: BookId) -> Result<Vec<Mark>, StoreError>;

    /// `NotFound` for a mark the learner does not have.
    async fn set_mark_state(
        &self,
        scope: &Scope,
        mark: HighlightId,
        state: MarkState,
    ) -> Result<(), StoreError>;

    /// Removes the video, its pages, its waiting marks and its file if nothing
    /// else uses it. Kept and removed marks and those a question names stay,
    /// without a video. `NotFound` for an unknown video.
    async fn remove_video(&self, scope: &Scope, video: CaptureId) -> Result<(), StoreError>;
}
