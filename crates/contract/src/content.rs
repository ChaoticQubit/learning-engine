use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChoiceContent {
    pub prompt: String,
    pub options: Vec<String>,
    /// The index of the right option, counted from 0.
    pub right: usize,
}

/// A text with one gap, kept as what stands before and after the gap.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClozeContent {
    pub before: String,
    pub after: String,
    /// The first is the solution.
    pub accepted: Vec<String>,
    pub wrong: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypedContent {
    pub prompt: String,
    /// The first is the solution.
    pub accepted: Vec<String>,
    pub wrong: Vec<String>,
}

/// What a question holds, answers included. A screen needs it to show and to
/// edit a question; `Ask` is what it shows before an answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "format", rename_all = "lowercase")]
pub enum Content {
    Choice(ChoiceContent),
    Cloze(ClozeContent),
    Typed(TypedContent),
}
