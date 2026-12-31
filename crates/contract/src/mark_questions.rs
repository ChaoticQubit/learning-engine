use serde::{Deserialize, Serialize};

/// Where the writing of questions for the kept marks of a book stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MarkQuestionsState {
    Idle,
    Waiting,
    Writing,
    /// Not finished, and not written until the learner asks again.
    Stopped,
    Done,
    Failed,
}

/// How far the questions for the kept marks of a book are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkQuestions {
    pub state: MarkQuestionsState,
    /// The kept marks in this run.
    pub marks: u32,
    pub marks_done: u32,
    /// The questions saved.
    pub questions: u32,
    /// The marks that gave no question.
    pub without: u32,
    /// Why the last try failed, with no text of the book.
    pub failure: Option<String>,
}
