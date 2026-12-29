use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::closeness::Closeness;
use crate::edits::by_edits;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Number,
    Letters,
    Symbols,
}

/// A cleaned word, with the form of it that forgives accents or digit separators.
#[derive(Clone, Debug)]
pub(crate) struct Word {
    text: String,
    bare: String,
    kind: Kind,
}

impl Word {
    pub(crate) fn new(text: &str) -> Self {
        let text = with_leading_zero(text);
        let kind = kind_of(&text);
        let bare = match kind {
            Kind::Number => without_separators(&text),
            Kind::Letters => text.nfd().filter(|&c| !is_combining_mark(c)).collect(),
            Kind::Symbols => String::new(),
        };
        Self { text, bare, kind }
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn holds_a_digit(&self) -> bool {
        self.kind == Kind::Number
    }

    /// How close `typed` is to `self`, the expected word.
    pub(crate) fn compare(&self, typed: &Word) -> Closeness {
        if self.text == typed.text {
            Closeness::Same
        } else if self.holds_a_digit() || typed.holds_a_digit() {
            self.compare_numbers(typed)
        } else if self.kind == Kind::Symbols || typed.kind == Kind::Symbols {
            Closeness::Different
        } else if self.bare == typed.bare {
            Closeness::Typo
        } else {
            by_edits(&self.text, &typed.text)
        }
    }

    fn compare_numbers(&self, typed: &Word) -> Closeness {
        if self.bare == typed.bare {
            Closeness::Unclear
        } else {
            Closeness::Different
        }
    }
}

/// Writes ".5" as "0.5", also after a sign, and leaves ".x" alone.
fn with_leading_zero(text: &str) -> String {
    let (sign, number) = text.split_at(usize::from(text.starts_with(['-', '+'])));
    let decimals = number.strip_prefix('.');
    let is_decimal = decimals.is_some_and(|rest| rest.starts_with(char::is_numeric));
    let zero = if is_decimal { "0" } else { "" };
    format!("{sign}{zero}{number}")
}

fn kind_of(text: &str) -> Kind {
    if text.chars().any(char::is_numeric) {
        Kind::Number
    } else if text.chars().all(is_part_of_a_cased_word) {
        Kind::Letters
    } else {
        Kind::Symbols
    }
}

fn is_part_of_a_cased_word(letter: char) -> bool {
    let cased = letter.is_alphabetic() && (letter.is_lowercase() || letter.is_uppercase());
    cased || letter == '\'' || is_combining_mark(letter)
}

fn without_separators(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut rest = text.chars().peekable();
    let mut after_digit = false;
    while let Some(letter) = rest.next() {
        let between = after_digit && rest.peek().is_some_and(|next| next.is_numeric());
        if !(between && matches!(letter, '.' | ',' | '\'' | '^')) {
            kept.push(letter);
        }
        after_digit = letter.is_numeric();
    }
    kept
}
