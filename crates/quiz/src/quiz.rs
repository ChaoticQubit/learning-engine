use contract::{Ask, ChoiceContent, ClozeContent, Content, Grade, Help, TypedContent};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::choice::Choice;
use crate::cloze::Cloze;
use crate::error::QuizError;
use crate::format::Format;
use crate::typed::Typed;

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
            "choice" => parse::<ChoiceContent, _>(content).map(Self::Choice),
            "cloze" => parse::<ClozeContent, _>(content).map(Self::Cloze),
            "typed" => parse::<TypedContent, _>(content).map(Self::Typed),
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

    /// Whether `reply` is a right answer, however much help it was given with.
    pub fn matches(&self, reply: &str) -> bool {
        self.question().matches(reply)
    }

    /// Whether `reply` needs someone to judge it, however much help it was
    /// given with.
    pub fn cannot_tell(&self, reply: &str) -> bool {
        self.question().cannot_tell(reply)
    }

    fn question(&self) -> &dyn Format {
        match self {
            Self::Choice(choice) => choice,
            Self::Cloze(cloze) => cloze,
            Self::Typed(typed) => typed,
        }
    }
}

impl TryFrom<Content> for Quiz {
    type Error = QuizError;

    fn try_from(content: Content) -> Result<Self, QuizError> {
        match content {
            Content::Choice(choice) => Choice::try_from(choice).map(Self::Choice),
            Content::Cloze(cloze) => Cloze::try_from(cloze).map(Self::Cloze),
            Content::Typed(typed) => Typed::try_from(typed).map(Self::Typed),
        }
    }
}

impl From<&Quiz> for Content {
    fn from(quiz: &Quiz) -> Self {
        match quiz {
            Quiz::Choice(choice) => Self::Choice(choice.content.clone()),
            Quiz::Cloze(cloze) => Self::Cloze(cloze.content.clone()),
            Quiz::Typed(typed) => Self::Typed(typed.content.clone()),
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
