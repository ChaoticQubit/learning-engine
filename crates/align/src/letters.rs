use text::spelled;

/// The letters of a text one after the other, so that spaces, line breaks and
/// words split or joined make no difference, each with the word it is of.
#[derive(Default)]
pub(crate) struct Letters {
    pub(crate) signs: Vec<char>,
    pub(crate) word: Vec<u32>,
}

impl Letters {
    /// The letters of a page, and the characters each of its words stands at.
    pub(crate) fn of_page(text: &str) -> (Self, Vec<(u32, u32)>) {
        let mut letters = Self::default();
        let mut spans = Vec::new();
        for (at, word) in (0..).zip(spelled(text)) {
            letters.push(at, &word.letters);
            spans.push((word.start, word.end));
        }
        (letters, spans)
    }

    /// The letters of words read one by one; a word is numbered as in `read`.
    pub(crate) fn of_read(read: &[&str]) -> Self {
        let mut letters = Self::default();
        for (at, word) in (0..).zip(read) {
            for part in spelled(word) {
                letters.push(at, &part.letters);
            }
        }
        letters
    }

    fn push(&mut self, at: u32, word: &str) {
        self.signs.extend(word.chars());
        self.word.resize(self.signs.len(), at);
    }
}
