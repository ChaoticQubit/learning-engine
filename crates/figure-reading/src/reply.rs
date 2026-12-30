use std::error::Error;
use std::fmt;

use serde_json::Value;
use text::one_line;

/// Well above the 4,000 tokens that a reply may take.
const MOST_BYTES: usize = 65_536;

/// The longest word of a figure that is taken, above the 234 letters of the
/// longest one that the trial read.
const MOST_LETTERS: usize = 250;

/// Why a whole reply is not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    TooLong,
    NotTheShape,
    TooMany,
}

impl fmt::Display for Refusal {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(match self {
            Self::TooLong => "the reply is too long",
            Self::NotTheShape => "the reply is not of the shape that was asked for",
            Self::TooMany => "the reply lists more than a figure may hold",
        })
    }
}

impl Error for Refusal {}

pub(crate) fn parsed(reply: &str) -> Result<Value, Refusal> {
    if reply.len() > MOST_BYTES {
        return Err(Refusal::TooLong);
    }
    serde_json::from_str(reply).map_err(|_| Refusal::NotTheShape)
}

/// The list in the field `name` of `object`, with at most `most` entries.
pub(crate) fn list<'a>(object: &'a Value, name: &str, most: usize) -> Result<&'a [Value], Refusal> {
    let entries = object.get(name).and_then(Value::as_array);
    let entries = entries.ok_or(Refusal::NotTheShape)?;
    if entries.len() > most {
        return Err(Refusal::TooMany);
    }
    Ok(entries)
}

/// The words of a value, on one line. None when it is no text or too long.
pub(crate) fn word(value: Option<&Value>) -> Option<String> {
    let word = one_line(value?.as_str()?);
    (word.chars().count() <= MOST_LETTERS).then_some(word)
}

/// What two spellings of one name share: its letters and digits in small
/// letters, and `+` and `#`, which tell names apart.
pub(crate) fn key(word: &str) -> String {
    let kept = |letter: &char| letter.is_alphanumeric() || matches!(letter, '+' | '#');
    word.chars()
        .filter(kept)
        .flat_map(char::to_lowercase)
        .collect()
}
