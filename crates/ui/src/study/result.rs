use contract::{Grade, Ruling, Timestamp, Verdict};

use crate::scenery::light::Light;
use crate::scenery::mood::Mood;
use crate::study::when::when;

/// How a reply went, which the title, the colour, the lamp and Wick all show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Right,
    Partly,
    /// Right, and given as a guess, so it counts as forgotten.
    Guessed,
    Wrong,
}

impl Tone {
    pub fn of(verdict: &Verdict) -> Self {
        let ruling = verdict.reading.as_ref().map(|reading| reading.ruling);
        if verdict.right_guess {
            return Self::Guessed;
        }
        match (ruling, verdict.grade) {
            (Some(Ruling::Partly), _) => Self::Partly,
            (_, Grade::Good) => Self::Right,
            (_, Grade::Again | Grade::Unsure) => Self::Wrong,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Right => "Right",
            Self::Partly => "Partly right",
            Self::Wrong => "Not right",
            Self::Guessed => "Right, but a guess",
        }
    }

    /// What the button says that leaves this verdict as it is.
    pub fn kept(self) -> &'static str {
        match self {
            Self::Right | Self::Guessed => "Keep it as right",
            Self::Partly => "Keep it as partly right",
            Self::Wrong => "Keep it as wrong",
        }
    }

    /// The name the style sheet colours the mark by.
    pub fn class(self) -> &'static str {
        match self {
            Self::Right => "good",
            Self::Partly => "partly",
            Self::Wrong => "bad",
            Self::Guessed => "guessed",
        }
    }

    /// Only a whole answer lights the lamp.
    pub fn light(self) -> Light {
        match self {
            Self::Right => Light::Lit,
            Self::Partly | Self::Wrong | Self::Guessed => Light::Out,
        }
    }

    pub fn mood(self) -> Mood {
        match self {
            Self::Right => Mood::Glad,
            Self::Partly | Self::Guessed => Mood::Idle,
            Self::Wrong => Mood::Sad,
        }
    }
}

/// What one option is, once the answer is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Right,
    /// The learner took it, and it is not the answer.
    Yours,
    Rest,
}

pub fn marks(options: &[String], said: Option<&str>, solution: &str) -> Vec<Mark> {
    let mark = |option: &String| {
        if option == solution {
            Mark::Right
        } else if said == Some(option.as_str()) {
            Mark::Yours
        } else {
            Mark::Rest
        }
    };
    options.iter().map(mark).collect()
}

/// When the question comes back, said from `now` in milliseconds.
pub fn back(due: Option<Timestamp>, now: i64) -> Option<String> {
    let due = due?;
    if due.as_millis() <= now {
        return Some("Back now".to_owned());
    }
    Some(format!("Back {}", when(Some(due), now)))
}

/// How one card ended, and when it comes back if that is known.
pub fn ended_line(mark: &str, due: Option<Timestamp>, now: i64) -> String {
    match due {
        Some(_) => format!("{mark}, {}", when(due, now)),
        None => mark.to_owned(),
    }
}

/// When the first of `dues` comes, `None` when none is known.
pub fn next_question(
    dues: impl IntoIterator<Item = Option<Timestamp>>,
    now: i64,
) -> Option<String> {
    let soonest = dues
        .into_iter()
        .flatten()
        .min_by_key(|due| due.as_millis())?;
    Some(format!(
        "The first comes back {}.",
        when(Some(soonest), now)
    ))
}
