use serde::{Deserialize, Serialize};

/// A part of the product that can be switched on by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum Feature {
    Capture,
    Questions,
    Ideas,
    Notes,
    MindMap,
    Reminders,
    Sync,
}

impl Feature {
    pub const ALL: &'static [Self] = &[
        Self::Capture,
        Self::Questions,
        Self::Ideas,
        Self::Notes,
        Self::MindMap,
        Self::Reminders,
        Self::Sync,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Capture => "capture",
            Self::Questions => "questions",
            Self::Ideas => "ideas",
            Self::Notes => "notes",
            Self::MindMap => "mind-map",
            Self::Reminders => "reminders",
            Self::Sync => "sync",
        }
    }

    /// The features this one cannot work without.
    pub const fn needs(self) -> &'static [Self] {
        match self {
            Self::MindMap => &[Self::Ideas],
            Self::Capture
            | Self::Questions
            | Self::Ideas
            | Self::Notes
            | Self::Reminders
            | Self::Sync => &[],
        }
    }
}
