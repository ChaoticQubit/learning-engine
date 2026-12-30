use contract::{BookId, HighlightId, JobId, Timestamp};
use gateway_store::{Job, NewJob, TaskKind, Work};
use serde::{Deserialize, Serialize};

const KIND: &str = "mark-questions";

/// What a job that writes the questions of the marks of a book is given.
#[derive(Serialize, Deserialize)]
pub(super) struct Input {
    pub(super) book: BookId,
    /// Which job of this book it is: the latest has the highest.
    pub(super) run: u32,
    /// What it had done before it was saved as a new job.
    pub(super) start: Progress,
}

/// How far a job is. It names marks and holds no text of the book.
#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Progress {
    pub(super) marks: Vec<HighlightId>,
    pub(super) done: usize,
    pub(super) without: Vec<Without>,
    /// The learner is being served, and the next mark waits for that.
    pub(super) waiting: bool,
    /// Why it does not go on now.
    pub(super) note: Option<String>,
}

/// A mark that gave no question.
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Without {
    pub(super) mark: HighlightId,
    pub(super) why: String,
}

pub(super) fn kind() -> TaskKind {
    KIND.parse().expect("a name of letters and a hyphen")
}

/// Only one such job of a book waits or runs at a time.
pub(super) fn new_job(input: &Input, id: JobId, ready: Timestamp) -> NewJob {
    NewJob {
        id,
        key: format!("{KIND}:{}", input.book.uuid()),
        work: Work::Task {
            kind: kind(),
            input: serde_json::to_string(input).expect("plain data is written"),
        },
        ready,
    }
}

/// The input of a job and how far it is. Nothing for a job that is not one of
/// these or cannot be read.
pub(super) fn read(job: &Job) -> Option<(Input, Progress)> {
    let Work::Task { kind, input } = &job.work else {
        return None;
    };
    if kind.as_str() != KIND {
        return None;
    }
    let input: Input = serde_json::from_str(input).ok()?;
    let progress = match job.progress.as_deref() {
        Some(saved) => serde_json::from_str(saved).ok()?,
        None => input.start.clone(),
    };
    Some((input, progress))
}
