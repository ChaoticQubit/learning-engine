/// How the goat feels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Idle,
    Glad,
    Sad,
    Chewing,
    Asleep,
}

impl Mood {
    /// What a screen reader is told.
    pub fn words(self) -> &'static str {
        match self {
            Self::Idle => "waiting",
            Self::Glad => "delighted, lantern lit",
            Self::Sad => "ears down, lantern out",
            Self::Chewing => "chewing on a page",
            Self::Asleep => "asleep",
        }
    }

    /// The name the style sheet moves the goat by.
    pub fn class(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Glad => "up",
            Self::Sad => "down",
            Self::Chewing => "chew",
            Self::Asleep => "nap",
        }
    }
}
