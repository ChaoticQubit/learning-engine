use std::fmt;

use serde::{Deserialize, Serialize};

use crate::time::Timestamp;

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

/// What a model said of an answer in own words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ruling {
    Right,
    Partly,
    Wrong,
}

impl Ruling {
    /// For the plan of repeats, partly counts as not known.
    pub fn grade(self) -> Grade {
        match self {
            Self::Right => Grade::Good,
            Self::Partly | Self::Wrong => Grade::Again,
        }
    }
}

/// A ruling and the one sentence that says why, as plain text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reading {
    pub ruling: Ruling,
    pub reason: String,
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

/// How well a learner holds one question, and when to ask it next.
/// `stability` and `difficulty` are finite and above 0.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "UncheckedMemory")]
pub struct Memory {
    stability: f64,
    difficulty: f64,
    due: Timestamp,
}

impl Eq for Memory {}

impl Memory {
    pub fn new(stability: f64, difficulty: f64, due: Timestamp) -> Result<Self, MemoryError> {
        if !is_positive(stability) {
            return Err(MemoryError::Stability);
        }
        if !is_positive(difficulty) {
            return Err(MemoryError::Difficulty);
        }
        Ok(Self {
            stability,
            difficulty,
            due,
        })
    }

    pub const fn stability(self) -> f64 {
        self.stability
    }

    pub const fn difficulty(self) -> f64 {
        self.difficulty
    }

    pub const fn due(self) -> Timestamp {
        self.due
    }
}

/// Which value of a [`Memory`] was not a finite number above 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryError {
    Stability,
    Difficulty,
}

impl fmt::Display for MemoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Stability => "stability",
            Self::Difficulty => "difficulty",
        };
        write!(f, "{name} is not a finite number above 0")
    }
}

impl std::error::Error for MemoryError {}

#[derive(Deserialize)]
struct UncheckedMemory {
    stability: f64,
    difficulty: f64,
    due: Timestamp,
}

impl TryFrom<UncheckedMemory> for Memory {
    type Error = MemoryError;

    fn try_from(raw: UncheckedMemory) -> Result<Self, MemoryError> {
        Self::new(raw.stability, raw.difficulty, raw.due)
    }
}

fn is_positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}
