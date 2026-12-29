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

/// A gap kept as it was saved: the word it starts in and its bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Phrase {
    pub(crate) word: usize,
    pub(crate) start: usize,
    pub(crate) end: usize,
}

impl Phrase {
    pub(crate) fn cut(self, text: &str) -> Option<(&str, &str, &str)> {
        let word = text.get(self.start..self.end)?;
        Some((&text[..self.start], word, &text[self.end..]))
    }

    pub(crate) fn holds(self, text: &str, index: usize) -> bool {
        let word = words_of(text).get(index).copied();
        word.is_some_and(|word| {
            let start = word.as_ptr() as usize - text.as_ptr() as usize;
            start < self.end && start + word.len() > self.start
        })
    }
}
