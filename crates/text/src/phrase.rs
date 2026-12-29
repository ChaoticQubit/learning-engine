use crate::clean::{normalize, words};
use crate::closeness::Closeness;
use crate::skeleton::skeleton;
use crate::word::Word;
use crate::written::{has_a_long_word, written};

/// A text as it is written, and cleaned into words.
#[derive(Clone, Debug)]
pub struct Phrase {
    written: String,
    words: Vec<Word>,
}

impl Phrase {
    pub fn new(text: &str) -> Self {
        let written = written(text);
        let words = words(&normalize(&written)).map(Word::new).collect();
        Self { written, words }
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// How close `typed` is to `self`, the expected answer. The work can grow with
    /// the words of one text times those of the other, so limit the length of at
    /// least one of them first.
    pub fn compare(&self, typed: &Phrase) -> Closeness {
        if self.is_written_as(typed) {
            return Closeness::Same;
        }
        match self.compare_words(typed) {
            Closeness::Different if self.shares_the_skeleton(typed) => Closeness::Unclear,
            closeness => closeness,
        }
    }

    fn is_written_as(&self, typed: &Phrase) -> bool {
        let (expected, typed) = (self.written.as_str(), typed.written.as_str());
        let in_any_case = || expected.to_lowercase() == typed.to_lowercase();
        expected == typed || (has_a_long_word(expected) && in_any_case())
    }

    /// Never `Same`: words that agree are only near when written differently.
    fn compare_words(&self, typed: &Phrase) -> Closeness {
        let (expected, typed) = (self.words.as_slice(), typed.words.as_slice());
        let by_word = (expected.len() == typed.len()).then(|| worst(expected, typed));
        if by_word == Some(Closeness::Same) {
            Closeness::Typo
        } else if expected.is_empty() || typed.is_empty() {
            Closeness::Different
        } else if letters(expected).eq(letters(typed)) {
            joined(expected)
        } else if let Some(closeness) = by_word {
            closeness
        } else if holds_the_other(expected, typed) {
            Closeness::Unclear
        } else {
            Closeness::Different
        }
    }

    fn shares_the_skeleton(&self, typed: &Phrase) -> bool {
        let bones = |phrase: &Phrase| skeleton(phrase.words.iter().map(Word::text));
        let expected = bones(self);
        !expected.is_empty() && expected == bones(typed)
    }
}

fn worst(expected: &[Word], typed: &[Word]) -> Closeness {
    let pairs = expected.iter().zip(typed);
    let closeness = pairs.map(|(expected, typed)| expected.compare(typed));
    closeness.fold(Closeness::Same, Closeness::max)
}

fn letters(words: &[Word]) -> impl Iterator<Item = char> {
    words.iter().flat_map(|word| word.text().chars())
}

fn joined(expected: &[Word]) -> Closeness {
    if expected.iter().any(Word::holds_a_digit) {
        Closeness::Unclear
    } else {
        Closeness::Typo
    }
}

/// Whether the shorter phrase stands unbroken in the longer one, typos allowed.
fn holds_the_other(expected: &[Word], typed: &[Word]) -> bool {
    let length = expected.len().min(typed.len());
    expected.windows(length).any(|expected| {
        let mut runs = typed.windows(length);
        runs.any(|typed| all_close(expected, typed))
    })
}

fn all_close(expected: &[Word], typed: &[Word]) -> bool {
    let mut pairs = expected.iter().zip(typed);
    pairs.all(|(expected, typed)| expected.compare(typed) <= Closeness::Typo)
}
