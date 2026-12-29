use std::fmt;

use gateway_model::ModelError;

/// Why an answer got no reading. No message repeats what was judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JudgeError {
    Model(ModelError),
    /// The model replied, but not with a verdict and a sentence.
    Unreadable,
}

impl fmt::Display for JudgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Model(why) => why.fmt(f),
            Self::Unreadable => f.write_str("the model gave no verdict"),
        }
    }
}

impl std::error::Error for JudgeError {}
