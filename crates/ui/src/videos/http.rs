use async_trait::async_trait;
use contract::{
    BookId, CaptureId, HighlightId, Mark, MarkQuestions, VideoCard, VideoPage, VideoProgress,
    VideosState,
};

use crate::error::BackendError;
use crate::http::{HttpBackend, get, post_nothing};
use crate::videos::backend::VideoBackend;
use crate::videos::routes;

#[async_trait(?Send)]
impl VideoBackend for HttpBackend {
    async fn videos_state(&self) -> Result<VideosState, BackendError> {
        get(&routes::videos_state()).await
    }

    async fn videos(&self, book: BookId) -> Result<Vec<VideoCard>, BackendError> {
        get(&routes::videos(book)).await
    }

    async fn video(&self, video: CaptureId) -> Result<VideoProgress, BackendError> {
        get(&routes::video(video)).await
    }

    async fn stop_video(&self, video: CaptureId) -> Result<(), BackendError> {
        post_nothing(&routes::stop_video(video)).await
    }

    async fn resume_video(&self, video: CaptureId) -> Result<(), BackendError> {
        post_nothing(&routes::resume_video(video)).await
    }

    async fn video_pages(&self, video: CaptureId) -> Result<Vec<VideoPage>, BackendError> {
        get(&routes::video_pages(video)).await
    }

    async fn keep_mark(&self, mark: HighlightId) -> Result<(), BackendError> {
        post_nothing(&routes::keep_mark(mark)).await
    }

    async fn remove_mark(&self, mark: HighlightId) -> Result<(), BackendError> {
        post_nothing(&routes::remove_mark(mark)).await
    }

    async fn write_mark_questions(&self, book: BookId) -> Result<(), BackendError> {
        post_nothing(&routes::mark_questions(book)).await
    }

    async fn stop_mark_questions(&self, book: BookId) -> Result<(), BackendError> {
        post_nothing(&routes::stop_mark_questions(book)).await
    }

    async fn marks(&self, book: BookId) -> Result<Vec<Mark>, BackendError> {
        get(&routes::marks(book)).await
    }

    async fn mark_questions(&self, book: BookId) -> Result<MarkQuestions, BackendError> {
        get(&routes::mark_questions(book)).await
    }
}
