use crate::question::Question;

/// What a question about lines asks. The part that fails, or the goal of the
/// ways, is [`LineProof::other`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Fails,
    Still,
    Way,
}

/// What decides a question, by the names of parts. `ways` holds for each option,
/// in their order, a way along certain lines from `from`: to the option, or to
/// `other` for [`LineKind::Way`]. It leads around the part taken away where
/// that shows the answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineProof {
    pub from: String,
    pub other: String,
    pub ways: Vec<Vec<String>>,
}

pub type LineQuestion = Question<LineKind, LineProof>;
