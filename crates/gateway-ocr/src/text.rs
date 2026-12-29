use crate::ReadingError;

/// Refuses a text that is blank, holds a control character or has more than
/// `longest` characters.
pub(crate) fn check_text(text: &str, longest: usize) -> Result<(), ReadingError> {
    let fits = text.chars().nth(longest).is_none();
    if fits && !text.trim().is_empty() && !text.chars().any(char::is_control) {
        return Ok(());
    }
    Err(ReadingError::Text)
}

pub(crate) fn check_confidence(confidence: f32) -> Result<(), ReadingError> {
    if (0.0..=1.0).contains(&confidence) {
        return Ok(());
    }
    Err(ReadingError::Confidence)
}
