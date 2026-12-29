use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::skeleton::spelled_out;

/// A word of a text as its bare letters, lowered and without accents or signs,
/// with the characters it stands at; `end` is not part of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spelled {
    pub letters: String,
    pub start: u32,
    pub end: u32,
}

/// The words of a text in its order, for finding them again in a text that was
/// written or read in another way. A word cut by a hyphen at a line end is one.
pub fn spelled(text: &str) -> Vec<Spelled> {
    let mut words = Vec::new();
    let mut word = Unfinished::default();
    for (at, sign) in (0..).zip(text.chars()) {
        if sign.is_whitespace() || parts_words(sign) {
            word.space(sign, &mut words);
        } else {
            word.sign(at, sign, &mut words);
        }
    }
    word.finish(&mut words);
    words
}

/// A long dash or a slash stands between two words without a space.
fn parts_words(sign: char) -> bool {
    matches!(sign, '/' | '\u{2012}'..='\u{2015}')
}

#[derive(Default)]
struct Unfinished {
    letters: String,
    start: u32,
    end: u32,
    spaced: bool,
    hyphen: bool,
    broken: bool,
}

impl Unfinished {
    fn space(&mut self, sign: char, words: &mut Vec<Spelled>) {
        self.spaced = true;
        self.broken |= matches!(sign, '\n' | '\r' | '\u{2028}');
        if !self.hyphen {
            self.finish(words);
        }
    }

    fn sign(&mut self, at: u32, sign: char, words: &mut Vec<Spelled>) {
        if self.spaced && !(self.hyphen && self.broken) {
            self.finish(words);
        }
        (self.spaced, self.broken) = (false, false);
        self.hyphen = matches!(sign, '-' | '\u{2010}' | '\u{ad}');
        let before = self.letters.len();
        for letter in std::iter::once(sign).nfkd() {
            self.push(letter);
        }
        if before == 0 && !self.letters.is_empty() {
            self.start = at;
        }
        if self.letters.len() > before || (is_combining_mark(sign) && self.end == at) {
            self.end = at + 1;
        }
    }

    fn push(&mut self, letter: char) {
        if !letter.is_alphanumeric() || is_combining_mark(letter) {
            return;
        }
        for low in letter.to_lowercase().filter(|&low| !is_combining_mark(low)) {
            match spelled_out(low) {
                Some(spelling) => self.letters.push_str(spelling),
                None => self.letters.push(low),
            }
        }
    }

    fn finish(&mut self, words: &mut Vec<Spelled>) {
        if !self.letters.is_empty() {
            words.push(Spelled {
                letters: std::mem::take(&mut self.letters),
                start: self.start,
                end: self.end,
            });
        }
        (self.spaced, self.hyphen, self.broken) = (false, false, false);
    }
}
