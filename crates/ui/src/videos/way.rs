use contract::{
    BookId, Mark, MarkQuestions, MarkQuestionsState, MarkState, VideoProgress, VideoState,
};

use crate::error::BackendError;
use crate::videos::backend::VideoBackend;
use crate::videos::sureness::is_sure;

/// The step a book's videos are at, worked out from what the program holds, so
/// that it is the same after a reload or a restart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Way {
    /// No video can be read here, and why.
    Off(String),
    Add,
    Reading(VideoProgress),
    /// Stopped or failed, with no mark to look over.
    Halted(VideoProgress),
    Look {
        halted: Option<VideoProgress>,
    },
    Writing(MarkQuestions),
    Written {
        /// The last run, with the questions of all kept marks as its count.
        asked: MarkQuestions,
        /// The kept marks without a question.
        left: u32,
    },
}

/// Asks the program no more than the step needs.
pub async fn way(backend: &dyn VideoBackend, book: BookId) -> Result<Way, BackendError> {
    let able = backend.videos_state().await?;
    if !able.ready {
        return Ok(Way::Off(able.why.unwrap_or_default()));
    }
    let cards = backend.videos(book).await?;
    if cards.is_empty() {
        return Ok(Way::Add);
    }
    let mut videos = Vec::new();
    for card in cards {
        videos.push(backend.video(card.id).await?);
    }
    if let Some(busy) = busy(&videos) {
        return Ok(Way::Reading(busy.clone()));
    }
    let marks = backend.marks(book).await?;
    let asked = backend.mark_questions(book).await?;
    Ok(way_of(&videos, &marks, &asked))
}

/// `videos` are those of the book, oldest first.
pub fn way_of(videos: &[VideoProgress], marks: &[Mark], asked: &MarkQuestions) -> Way {
    if let Some(busy) = busy(videos) {
        return Way::Reading(busy.clone());
    }
    let idle = asked.state == MarkQuestionsState::Idle;
    if !idle && asked.state != MarkQuestionsState::Done {
        return Way::Writing(asked.clone());
    }
    let halted = videos
        .last()
        .filter(|video| matches!(video.state, VideoState::Stopped | VideoState::Failed));
    let waits = |mark: &Mark| fresh(mark, idle) && (idle || is_sure(mark));
    if marks.iter().any(waits) {
        let halted = halted.cloned();
        return Way::Look { halted };
    }
    match halted {
        Some(video) => Way::Halted(video.clone()),
        None if !idle || marks.iter().any(|mark| mark.questions > 0) => written(marks, asked),
        None => Way::Look { halted: None },
    }
}

/// Whether the learner has yet to say something of a mark. A kept one that no
/// run has seen counts too, so that it is not left without a question.
pub fn fresh(mark: &Mark, idle: bool) -> bool {
    let unasked = idle && mark.state == MarkState::Kept && mark.questions == 0;
    mark.state == MarkState::Waiting || unasked
}

fn written(marks: &[Mark], asked: &MarkQuestions) -> Way {
    let kept = marks.iter().filter(|mark| mark.state == MarkState::Kept);
    let (mut questions, mut left) = (0, 0);
    for mark in kept {
        questions += mark.questions;
        left += u32::from(mark.questions == 0);
    }
    let asked = MarkQuestions {
        questions,
        ..asked.clone()
    };
    Way::Written { asked, left }
}

fn busy(videos: &[VideoProgress]) -> Option<&VideoProgress> {
    let busy = [VideoState::Waiting, VideoState::Reading];
    videos.iter().find(|video| busy.contains(&video.state))
}
