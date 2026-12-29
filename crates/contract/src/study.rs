use serde::{Deserialize, Serialize};

/// Where a piece of study material came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Origin {
    Book,
    CrossBook,
    UserNote,
    BeyondBook,
}

/// How a learner's answer went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Grade {
    Again,
    Good,
    Unsure,
}

/// What became of one page of a capture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PageState {
    Captured,
    LowQuality(QualityIssue),
    NotMatched,
    NoUsableFrame,
}

/// What is wrong with a page image.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QualityIssue {
    Blurred,
    Glare,
    CutOff,
    TooDark,
}
