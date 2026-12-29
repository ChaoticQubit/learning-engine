use serde::{Deserialize, Serialize};

/// What kind of failure a screen is told about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Code {
    NotFound,
    Refused,
    TooLarge,
    BadFile,
    Locked,
    NotReadable,
    Unavailable,
    Internal,
    /// The request itself could not be read.
    BadRequest,
    WrongContentType,
    /// The caller may not use the app.
    NotAllowed,
    /// No model is set up, or the one set up is not there.
    NoModel,
    /// What the request names has changed since the screen read it, so the
    /// screen reads it again.
    OutOfDate,
    /// A code of a newer app.
    #[serde(other)]
    Unknown,
}

/// What a failed request answers. The message holds no book text, path or SQL.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub code: Code,
    pub message: String,
}
