use crate::letters::Letters;

/// The text of one page, or of two that follow each other, as a reading is laid
/// on it. A paper book of another edition can show the end of one page of the
/// text and the start of the next.
pub(crate) struct Spread {
    pub(crate) letters: Letters,
    spans: Vec<(u32, u32)>,
    lengths: Vec<u32>,
    second: usize,
}

impl Spread {
    pub(crate) fn new(pages: &[Box<str>]) -> Self {
        let mut letters = Letters::default();
        let mut spans = Vec::new();
        let mut second = usize::MAX;
        for text in pages {
            letters.add_page(text, &mut spans);
            second = second.min(spans.len());
        }
        let mut lengths = vec![0; spans.len()];
        for &word in &letters.word {
            lengths[word as usize] += 1;
        }
        Self {
            letters,
            spans,
            lengths,
            second,
        }
    }

    /// The number that the word of the letter at `at` has on its own page.
    pub(crate) fn number(&self, at: usize) -> u32 {
        let word = self.letters.word[at] as usize;
        (if word >= self.second {
            word - self.second
        } else {
            word
        }) as u32
    }

    /// How many letters the word of the letter at `at` has.
    pub(crate) fn length(&self, at: usize) -> u32 {
        self.lengths[self.letters.word[at] as usize]
    }

    /// Where the word of the letter at `at` stands: on the first or the second
    /// page, and from which of its characters to which.
    pub(crate) fn place(&self, at: usize) -> (usize, (u32, u32)) {
        let word = self.letters.word[at] as usize;
        (usize::from(word >= self.second), self.spans[word])
    }
}
