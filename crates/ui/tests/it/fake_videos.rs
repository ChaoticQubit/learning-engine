use async_trait::async_trait;
use contract::{
    BookId, CaptureId, HighlightId, Mark, MarkQuestions, MarkQuestionsState, Timestamp, VideoCard,
    VideoPage, VideoProgress, VideosState,
};
use ui::{BackendError, VideoBackend};

use crate::fake::Fake;
use crate::marks::writing;

/// What the program in memory holds about videos, and what was asked of it.
#[derive(Default)]
pub(crate) struct Held {
    /// `None` when videos can be read.
    pub(crate) state: Option<VideosState>,
    pub(crate) videos: Vec<VideoProgress>,
    pub(crate) marks: Vec<Mark>,
    pub(crate) questions: Option<MarkQuestions>,
    pub(crate) log: Vec<String>,
}

#[async_trait(?Send)]
impl VideoBackend for Fake {
    async fn videos_state(&self) -> Result<VideosState, BackendError> {
        let mut held = self.videos.borrow_mut();
        held.log.push("state".to_owned());
        let able = VideosState {
            ready: true,
            why: None,
        };
        Ok(held.state.clone().unwrap_or(able))
    }

    async fn videos(&self, book: BookId) -> Result<Vec<VideoCard>, BackendError> {
        let mut held = self.videos.borrow_mut();
        held.log.push("videos".to_owned());
        let card = |one: &VideoProgress| VideoCard {
            id: one.id,
            book,
            added: Timestamp::from_millis(0),
        };
        Ok(held.videos.iter().map(card).collect())
    }

    async fn video(&self, video: CaptureId) -> Result<VideoProgress, BackendError> {
        let held = self.videos.borrow();
        let found = held.videos.iter().find(|one| one.id == video);
        found.cloned().ok_or(BackendError::NotThere)
    }

    async fn stop_video(&self, _: CaptureId) -> Result<(), BackendError> {
        Err(BackendError::NotThere)
    }

    async fn resume_video(&self, _: CaptureId) -> Result<(), BackendError> {
        Err(BackendError::NotThere)
    }

    async fn marks(&self, _: BookId) -> Result<Vec<Mark>, BackendError> {
        Ok(self.videos.borrow().marks.clone())
    }

    async fn video_pages(&self, _: CaptureId) -> Result<Vec<VideoPage>, BackendError> {
        Err(BackendError::NotThere)
    }

    async fn keep_mark(&self, mark: HighlightId) -> Result<(), BackendError> {
        let id = mark.uuid().as_u128();
        self.videos.borrow_mut().log.push(format!("keep {id}"));
        Ok(())
    }

    async fn remove_mark(&self, _: HighlightId) -> Result<(), BackendError> {
        Err(BackendError::NotThere)
    }

    async fn write_mark_questions(&self, _: BookId) -> Result<(), BackendError> {
        self.videos.borrow_mut().log.push("write".to_owned());
        Ok(())
    }

    async fn stop_mark_questions(&self, _: BookId) -> Result<(), BackendError> {
        Err(BackendError::NotThere)
    }

    async fn mark_questions(&self, _: BookId) -> Result<MarkQuestions, BackendError> {
        let held = self.videos.borrow().questions.clone();
        Ok(held.unwrap_or_else(|| writing(MarkQuestionsState::Idle)))
    }
}
