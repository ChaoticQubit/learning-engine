use async_trait::async_trait;
use contract::{
    BookId, CaptureId, HighlightId, Mark, MarkQuestions, VideoCard, VideoPage, VideoProgress,
    VideosState,
};

use crate::error::BackendError;

/// What a screen asks the program about videos and the marks found in them.
/// Sending a video is not here: it goes from the browser's file.
#[async_trait(?Send)]
pub trait VideoBackend {
    async fn videos_state(&self) -> Result<VideosState, BackendError>;
    async fn videos(&self, book: BookId) -> Result<Vec<VideoCard>, BackendError>;
    async fn video(&self, video: CaptureId) -> Result<VideoProgress, BackendError>;
    async fn stop_video(&self, video: CaptureId) -> Result<(), BackendError>;
    async fn resume_video(&self, video: CaptureId) -> Result<(), BackendError>;
    async fn video_pages(&self, video: CaptureId) -> Result<Vec<VideoPage>, BackendError>;
    async fn keep_mark(&self, mark: HighlightId) -> Result<(), BackendError>;
    async fn remove_mark(&self, mark: HighlightId) -> Result<(), BackendError>;
    /// Writes questions for every kept mark that has none.
    async fn write_mark_questions(&self, book: BookId) -> Result<(), BackendError>;
    async fn stop_mark_questions(&self, book: BookId) -> Result<(), BackendError>;
    async fn marks(&self, book: BookId) -> Result<Vec<Mark>, BackendError>;
    async fn mark_questions(&self, book: BookId) -> Result<MarkQuestions, BackendError>;
}
