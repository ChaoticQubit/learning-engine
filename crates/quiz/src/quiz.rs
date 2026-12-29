use contract::Grade;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::choice::{Choice, UncheckedChoice};
use crate::cloze::{Cloze, UncheckedCloze};
use crate::error::QuizError;
use crate::format::{Ask, Format, Help};
use crate::typed::{Typed, UncheckedTyped};

/// One stored question of any format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quiz {
    Choice(Choice),
    Cloze(Cloze),
    Typed(Typed),
}

impl Quiz {
    /// Reads a question from the name of its format and its content as JSON.
    pub fn read(format: &str, content: &str) -> Result<Self, QuizError> {
        match format {
            "choice" => parse::<UncheckedChoice, _>(content).map(Self::Choice),
            "cloze" => parse::<UncheckedCloze, _>(content).map(Self::Cloze),
            "typed" => parse::<UncheckedTyped, _>(content).map(Self::Typed),
            _ => Err(QuizError::UnknownFormat),
        }
    }

    pub fn format(&self) -> &'static str {
        match self {
            Self::Choice(_) => "choice",
            Self::Cloze(_) => "cloze",
            Self::Typed(_) => "typed",
        }
    }

    pub fn content(&self) -> String {
        match self {
            Self::Choice(choice) => write(choice),
            Self::Cloze(cloze) => write(cloze),
            Self::Typed(typed) => write(typed),
        }
    }

    pub fn ask(&self) -> Ask {
        self.question().ask()
    }

    pub fn solution(&self) -> &str {
        self.question().solution()
    }

    pub fn grade(&self, reply: &str, help: Help) -> Result<Grade, QuizError> {
        self.question().grade(reply, help)
    }

    fn question(&self) -> &dyn Format {
        match self {
            Self::Choice(choice) => choice,
            Self::Cloze(cloze) => cloze,
            Self::Typed(typed) => typed,
        }
    }
}

/// Parses in two steps, so a broken rule keeps its own error and the message of
/// the JSON reader, which can quote the content, is dropped.
fn parse<U, T>(content: &str) -> Result<T, QuizError>
where
    U: DeserializeOwned,
    T: TryFrom<U, Error = QuizError>,
{
    let unchecked: U = serde_json::from_str(content).map_err(|error| QuizError::Malformed {
        line: error.line(),
        column: error.column(),
    })?;
    T::try_from(unchecked)
}

fn write(content: &impl Serialize) -> String {
    serde_json::to_string(content).expect("strings and numbers are always written")
}
