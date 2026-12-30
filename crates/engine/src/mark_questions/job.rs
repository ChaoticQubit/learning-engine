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
    /// How many marks are settled, with a question or without one.
    pub(super) done: usize,
    /// The marks thrown out once, which are asked once more after all others.
    #[serde(default)]
    pub(super) again: Vec<HighlightId>,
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

impl Progress {
    /// The mark to ask about now: each in its turn, then those thrown out.
    pub(super) fn next(&self) -> Option<HighlightId> {
        let fresh = self.marks.get(self.done + self.again.len());
        fresh.or_else(|| self.again.first()).copied()
    }

    pub(super) fn is_second_try(&self) -> bool {
        self.done + self.again.len() >= self.marks.len()
    }

    /// The mark of [`Self::next`] is done with.
    pub(super) fn settle(&mut self) {
        assert!(self.done < self.marks.len(), "no mark is left to settle");
        if self.is_second_try() {
            self.again.remove(0);
        }
        self.done += 1;
    }

    /// The mark of [`Self::next`] gave nothing: it is asked once more, and
    /// told so only after that.
    pub(super) fn none(&mut self, mark: HighlightId, why: String) {
        if self.is_second_try() {
            self.without.push(Without { mark, why });
            self.settle();
        } else {
            self.again.push(mark);
        }
    }
}

pub(super) fn kind() -> TaskKind {
    KIND.parse().expect("a name of letters and a hyphen")
}

/// Only one such job of a book waits or runs at a time.
pub(super) fn new_job(input: &Input, id: JobId, ready: Timestamp) -> NewJob {
    let written = serde_json::to_string(input).expect("plain data is written");
    NewJob::task(id, kind(), input.book.uuid(), written, ready)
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
