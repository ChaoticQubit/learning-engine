use serde::{Deserialize, Serialize};

/// What a screen may show before the answer. It never holds the solution, the
/// accepted answers or the known wrong ones.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "format", rename_all = "snake_case")]
pub enum Ask {
    Choice {
        prompt: String,
        options: Vec<String>,
    },
    Cloze {
        before: String,
        after: String,
    },
    Typed {
        prompt: String,
    },
}

/// Whether the learner had help with a reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Help {
    None,
    /// A hint was shown, or the learner said the reply was a guess.
    Used,
}
