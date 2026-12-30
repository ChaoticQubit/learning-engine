use contract::{BookId, JobId, MarkQuestions, MarkQuestionsState, Scope};
use gateway_store::{Job, JobState};

use super::job::{Input, Progress, read};
use super::writer::MarkWriter;
use crate::EngineError;

const NO_MODEL: &str = "the model is not there";

/// The latest job of a book.
pub(super) struct Latest {
    pub(super) id: JobId,
    pub(super) input: Input,
    state: JobState,
    error: Option<String>,
    progress: Progress,
}

impl Latest {
    fn of(job: Job) -> Option<Self> {
        let (input, progress) = read(&job)?;
        Some(Self {
            id: job.id,
            input,
            state: job.state,
            error: job.error,
            progress,
        })
    }

    pub(super) fn is_queued(&self) -> bool {
        self.state == JobState::Queued
    }

    fn order(&self) -> (bool, u32) {
        let active = matches!(self.state, JobState::Queued | JobState::Running);
        (active, self.input.run)
    }

    fn stands(&self) -> MarkQuestionsState {
        let all = self.progress.done == self.progress.marks.len();
        match self.state {
            JobState::Queued => MarkQuestionsState::Waiting,
            JobState::Running if self.progress.waiting => MarkQuestionsState::Waiting,
            JobState::Running => MarkQuestionsState::Writing,
            JobState::Done if all => MarkQuestionsState::Done,
            JobState::Done => MarkQuestionsState::Stopped,
            JobState::Failed => MarkQuestionsState::Failed,
        }
    }
}

impl MarkWriter {
    /// The job of the book that waits or runs, and else the last one.
    pub(super) async fn latest(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<Option<Latest>, EngineError> {
        let jobs = self.store.jobs(scope).await?;
        let of_book = jobs.into_iter().filter_map(Latest::of);
        let of_book = of_book.filter(|latest| latest.input.book == book);
        Ok(of_book.max_by_key(Latest::order))
    }

    /// How far the latest wish for the book is.
    pub async fn progress(
        &self,
        scope: &Scope,
        book: BookId,
    ) -> Result<MarkQuestions, EngineError> {
        self.known(scope, book).await?;
        let Some(latest) = self.latest(scope, book).await? else {
            return Ok(MarkQuestions {
                state: MarkQuestionsState::Idle,
                marks: 0,
                marks_done: 0,
                questions: 0,
                without: 0,
                failure: None,
            });
        };
        let questions = self.store.questions(scope, book).await?;
        let marks = &latest.progress.marks;
        let written = questions
            .iter()
            .filter(|one| one.mark.is_some_and(|mark| marks.contains(&mark)));
        Ok(MarkQuestions {
            state: latest.stands(),
            marks: count(marks.len()),
            marks_done: count(latest.progress.done),
            questions: count(written.count()),
            without: count(latest.progress.without.len()),
            failure: self.failure(latest).await,
        })
    }

    async fn failure(&self, latest: Latest) -> Option<String> {
        let waits = latest.is_queued();
        let said = latest.error.or(latest.progress.note);
        match said {
            None if waits && !self.drafts.model_is_there().await => Some(NO_MODEL.to_owned()),
            said => said,
        }
    }
}

fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}
