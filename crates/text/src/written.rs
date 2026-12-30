use unicode_normalization::UnicodeNormalization;

use crate::clean::{is_invisible, straighten_marks};

/// The text trimmed and in normal form NFC: equal for two ways of storing it.
pub fn composed(text: &str) -> String {
    text.trim().nfc().collect()
}

/// One line of NFC text to show: every run of white space is one space, and
/// control characters and invisible ones are gone.
pub fn one_line(text: &str) -> String {
    let seen = |letter: char| !(letter.is_control() || is_invisible(letter));
    let shown: String = text
        .chars()
        .filter(|&letter| letter.is_whitespace() || seen(letter))
        .nfc()
        .collect();
    shown.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text without the differences that never change what it says.
pub(crate) fn written(text: &str) -> String {
    let shown = text.chars().filter(|&letter| !is_invisible(letter));
    let composed: String = shown.nfc().collect();
    let spaced = composed.split_whitespace().collect::<Vec<_>>().join(" ");
    let straight: String = spaced.chars().map(straighten_marks).collect();
    let ended = straight.strip_suffix(['.', ',', ';', ':']);
    ended.unwrap_or(&straight).trim_end().to_owned()
}

/// Whether case is free to differ: some word has more than three letters.
pub(crate) fn has_a_long_word(written: &str) -> bool {
    let letters = |word: &str| word.chars().filter(|letter| letter.is_alphabetic()).count();
    written.split(' ').any(|word| letters(word) > 3)
}
