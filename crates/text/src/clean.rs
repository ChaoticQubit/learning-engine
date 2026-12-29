use std::borrow::Cow;

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfkc_quick};

/// Gives every way of writing the same text one spelling.
pub(crate) fn normalize(text: &str) -> String {
    let shown = text.chars().filter(|&letter| !is_invisible(letter));
    let lowered = compose(&part_numbers(shown)).to_lowercase();
    compose(&lowered).chars().map(straighten).collect()
}

/// Keeps a raised number or a fraction apart from what stands before it, which
/// NFKC would join: 10 to the power of 5 becomes "10^5", not "105". Only a raised
/// number right after a letter needs no sign, so "x^2" is "x2".
fn part_numbers(mut text: impl Iterator<Item = char> + Clone) -> String {
    let mut parted = String::new();
    let mut before = ' ';
    while let Some(letter) = text.next() {
        match letter {
            '^' if before.is_alphabetic() && starts_a_number(text.clone()) => continue,
            _ if needs_a_sign(before, letter) => parted.extend(['^', letter]),
            _ if before.is_numeric() && is_fraction(letter) => parted.extend([' ', letter]),
            _ => parted.push(letter),
        }
        if !is_combining_mark(letter) {
            before = letter;
        }
    }
    parted
}

fn starts_a_number(mut text: impl Iterator<Item = char>) -> bool {
    let first = text.next();
    let is_sign = first.is_some_and(|letter| letter == '+' || letter == '-' || is_dash(letter));
    let digit = if is_sign { text.next() } else { first };
    digit.is_some_and(char::is_numeric)
}

/// Whether a raised letter or digit has to be told apart from what it raises: a
/// digit, a closing bracket, or for a raised letter also another letter.
fn needs_a_sign(before: char, letter: char) -> bool {
    let is_letter = matches!(letter, '\u{2071}' | '\u{207f}');
    let is_base = before.is_numeric() || matches!(before, ')' | ']' | '}');
    let is_raisable = is_base || (is_letter && before.is_alphabetic());
    is_raised(letter) && !is_raised(before) && is_raisable
}

fn is_raised(letter: char) -> bool {
    matches!(
        letter,
        '\u{b2}' | '\u{b3}' | '\u{b9}' | '\u{2070}'..='\u{207f}'
    )
}

fn is_fraction(letter: char) -> bool {
    matches!(letter, '\u{bc}'..='\u{be}' | '\u{2150}'..='\u{215f}' | '\u{2189}')
}

/// The text in normal form NFKC, borrowed when it is in that form already.
fn compose(text: &str) -> Cow<'_, str> {
    match is_nfkc_quick(text.chars()) {
        IsNormalized::Yes => Cow::Borrowed(text),
        _ => Cow::Owned(text.nfkc().collect()),
    }
}

/// The words of a normalized text, without the punctuation around them.
pub(crate) fn words(text: &str) -> impl Iterator<Item = &str> {
    let parts = text.split_whitespace().flat_map(split_at_hyphens);
    let trimmed = parts.map(trim);
    trimmed.filter(|word| !word.chars().all(|letter| letter == '-'))
}

/// Drops the punctuation around a word, but keeps the point of ".5".
fn trim(part: &str) -> &str {
    let ended = part.trim_end_matches(is_edge_punctuation);
    let word = ended.trim_start_matches(is_edge_punctuation);
    let before = &ended[..ended.len() - word.len()];
    let is_decimal = before.ends_with('.') && !before.ends_with("..");
    if is_decimal && word.starts_with(char::is_numeric) {
        &ended[before.len() - 1..]
    } else {
        word
    }
}

fn is_invisible(letter: char) -> bool {
    matches!(
        letter,
        '\u{ad}' | '\u{180e}' | '\u{200b}'..='\u{200d}' | '\u{2060}' | '\u{feff}'
    )
}

fn straighten(letter: char) -> char {
    match letter {
        '\u{2018}'..='\u{201b}' => '\'',
        '\u{201c}'..='\u{201f}' => '"',
        '\u{2044}' | '\u{2215}' => '/',
        _ if is_dash(letter) => '-',
        _ => letter,
    }
}

fn is_dash(letter: char) -> bool {
    matches!(
        letter,
        '\u{58a}' | '\u{5be}' | '\u{1400}' | '\u{1806}' | '\u{2010}'
            ..='\u{2015}'
                | '\u{2212}'
                | '\u{2e17}'
                | '\u{2e1a}'
                | '\u{2e3a}'
                | '\u{2e3b}'
                | '\u{2e40}'
                | '\u{2e5d}'
                | '\u{301c}'
                | '\u{3030}'
                | '\u{30a0}'
                | '\u{fe31}'
                | '\u{fe32}'
                | '\u{fe58}'
                | '\u{fe63}'
                | '\u{ff0d}'
                | '\u{10d6e}'
                | '\u{10ead}'
    )
}

fn split_at_hyphens(chunk: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    for (at, _) in chunk.match_indices('-') {
        if joins_two_letters(chunk, at) {
            parts.push(&chunk[start..at]);
            start = at + 1;
        }
    }
    parts.push(&chunk[start..]);
    parts
}

fn joins_two_letters(chunk: &str, hyphen: usize) -> bool {
    let before = chunk[..hyphen].chars().next_back();
    let after = chunk[hyphen + 1..].chars().next();
    before.is_some_and(|letter| letter.is_alphabetic() || is_combining_mark(letter))
        && after.is_some_and(char::is_alphabetic)
}

fn is_edge_punctuation(letter: char) -> bool {
    matches!(
        letter,
        '.' | ',' | ';' | ':' | '!' | '?' | '"' | '\'' | '(' | ')' | '[' | ']' | '{' | '}'
            | '\u{ab}' | '\u{bb}' | '\u{2039}' | '\u{203a}' | '\u{3008}'..='\u{3011}'
            | '\u{3014}'..='\u{301b}'
    )
}
