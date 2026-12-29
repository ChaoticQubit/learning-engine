use std::fmt;

use gateway_model::ModelError;

/// Why no questions were proposed. A reply with nothing good in it is not an
/// error: it gives no questions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftsError {
    Model(ModelError),
}

impl fmt::Display for DraftsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Model(why) => write!(f, "the model gave no reply: {why}"),
        }
    }
}

impl std::error::Error for DraftsError {}
