use std::collections::BTreeSet;

use crate::error::PromptError;

const DEEPEST: usize = 5;

/// The form a reply has to take: an object holds all of its fields and nothing
/// more. No provider holds a reply to a length or a count, so whoever asks has
/// to check those.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    Text,
    /// A whole number.
    Whole,
    OneOf(Words),
    List(Items),
    Object(Fields),
}

impl Shape {
    /// The number of lists and objects on the longest way down.
    fn depth(&self) -> usize {
        match self {
            Self::Text | Self::Whole | Self::OneOf(_) => 0,
            Self::List(items) => 1 + items.shape().depth(),
            Self::Object(fields) => {
                let inside = fields.0.iter().map(|field| field.shape.depth());
                1 + inside.max().unwrap_or(0)
            }
        }
    }
}

/// The fixed words of which a reply is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words(Vec<String>);

impl Words {
    pub fn new(words: Vec<String>) -> Result<Self, PromptError> {
        if words.is_empty() {
            return Err(PromptError::Empty("the list of words"));
        }
        if words.iter().any(|word| word.trim().is_empty()) {
            return Err(PromptError::Blank("a word"));
        }
        if holds_a_repeat(words.iter()) {
            return Err(PromptError::Repeated("a word"));
        }
        Ok(Self(words))
    }

    pub fn as_slice(&self) -> &[String] {
        &self.0
    }
}

/// The one shape of every entry of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Items(Box<Shape>);

impl Items {
    /// Refused when the list would nest more than 5 lists and objects.
    pub fn new(shape: Shape) -> Result<Self, PromptError> {
        room_around(shape.depth())?;
        Ok(Self(Box::new(shape)))
    }

    pub fn shape(&self) -> &Shape {
        &self.0
    }
}

/// One field of an object, with a short note that tells the model its meaning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub note: String,
    pub shape: Shape,
}

impl Field {
    pub fn new(name: &str, note: &str, shape: Shape) -> Self {
        Self {
            name: name.into(),
            note: note.into(),
            shape,
        }
    }
}

/// The fields of an object, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fields(Vec<Field>);

impl Fields {
    /// A name holds small letters, digits and `_` and starts with a letter.
    /// The object may nest at most 5 lists and objects, itself included.
    pub fn new(fields: Vec<Field>) -> Result<Self, PromptError> {
        if fields.is_empty() {
            return Err(PromptError::Empty("the list of fields"));
        }
        if !fields.iter().all(|field| is_name(&field.name)) {
            return Err(PromptError::BadName);
        }
        if holds_a_repeat(fields.iter().map(|field| &field.name)) {
            return Err(PromptError::Repeated("a field name"));
        }
        for field in &fields {
            room_around(field.shape.depth())?;
        }
        Ok(Self(fields))
    }

    pub fn as_slice(&self) -> &[Field] {
        &self.0
    }
}

fn room_around(depth: usize) -> Result<(), PromptError> {
    if depth < DEEPEST {
        return Ok(());
    }
    Err(PromptError::TooDeep)
}

fn is_name(name: &str) -> bool {
    let allowed = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_';
    name.starts_with(|first: char| first.is_ascii_lowercase()) && name.bytes().all(allowed)
}

fn holds_a_repeat<'a>(mut texts: impl Iterator<Item = &'a String>) -> bool {
    let mut seen = BTreeSet::new();
    !texts.all(|text| seen.insert(text))
}
