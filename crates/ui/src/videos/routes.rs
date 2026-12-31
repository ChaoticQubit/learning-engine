use contract::{BookId, CaptureId, HighlightId};

use crate::routes::book;

pub fn videos_state() -> String {
    "/v1/videos/state".to_owned()
}

/// The videos of a book, and where a new one is sent to.
pub fn videos(of: BookId) -> String {
    format!("{}/videos", book(of))
}

pub fn video(video: CaptureId) -> String {
    format!("/v1/videos/{}", video.uuid())
}

pub fn stop_video(of: CaptureId) -> String {
    format!("{}/stop", video(of))
}

pub fn resume_video(of: CaptureId) -> String {
    format!("{}/resume", video(of))
}

pub fn marks(of: BookId) -> String {
    format!("{}/marks", book(of))
}

pub fn mark_questions(of: BookId) -> String {
    format!("{}/questions", marks(of))
}

pub fn video_pages(of: CaptureId) -> String {
    format!("{}/pages", video(of))
}

pub fn keep_mark(mark: HighlightId) -> String {
    format!("/v1/marks/{}/keep", mark.uuid())
}

pub fn remove_mark(mark: HighlightId) -> String {
    format!("/v1/marks/{}/remove", mark.uuid())
}

pub fn stop_mark_questions(of: BookId) -> String {
    format!("{}/stop", mark_questions(of))
}
