/// The words of `text`, to pick the one to blank.
pub fn words_of(text: &str) -> Vec<&str> {
    text.split_whitespace().collect()
}

/// `text` cut around the word at `index`: what stands before it, the word
/// without its punctuation, and what stands after.
pub(crate) fn cut(text: &str, index: usize) -> Option<(&str, &str, &str)> {
    let word = words_of(text).get(index).copied()?;
    let core = word.trim_matches(|c: char| !c.is_alphanumeric());
    if core.is_empty() {
        return None;
    }
    let start = core.as_ptr() as usize - text.as_ptr() as usize;
    let end = start + core.len();
    Some((&text[..start], core, &text[end..]))
}

/// The index of the word of `text` that reaches past the byte at `at`.
pub(crate) fn word_at(text: &str, at: usize) -> Option<usize> {
    words_of(text).iter().position(|word| {
        let start = word.as_ptr() as usize - text.as_ptr() as usize;
        start + word.len() > at
    })
}
