use crate::ReadingError;

/// The most languages of one reading.
pub const MOST_LANGUAGES: usize = 8;

/// The most characters of a language tag.
pub const LONGEST_TAG: usize = 35;

/// The languages a text may be in, as tags like `en-US`, the likeliest first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Languages(Vec<String>);

impl Languages {
    pub fn new(tags: Vec<String>) -> Result<Self, ReadingError> {
        let tidy = |tag: &String| {
            let letters = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
            (1..=LONGEST_TAG).contains(&tag.len()) && tag.bytes().all(letters)
        };
        if (1..=MOST_LANGUAGES).contains(&tags.len()) && tags.iter().all(tidy) {
            return Ok(Self(tags));
        }
        Err(ReadingError::Languages)
    }

    pub fn tags(&self) -> &[String] {
        &self.0
    }
}

impl Default for Languages {
    fn default() -> Self {
        Self(vec!["en-US".to_owned()])
    }
}
