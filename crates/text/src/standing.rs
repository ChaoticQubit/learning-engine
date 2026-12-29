use std::iter::Peekable;
use std::str::Chars;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::clean::{is_invisible, straighten_marks};

const SOFT_HYPHEN: char = '\u{ad}';
/// The sigma at the end of a Greek word, which has the same capital letter as
/// the one within a word.
const FINAL_SIGMA: char = 'ς';
const SIGMA: char = 'σ';

/// A character to compare. A hyphen at a line end may be there or not: the
/// line break cannot say whether it belongs to the word.
#[derive(Clone, Copy)]
struct Sign {
    letter: char,
    optional: bool,
}

/// Whether `words` stand in `passage` letter for letter, as whole words. Case,
/// spaces, line breaks, hyphens at a line end, the forms of quotation marks and
/// dashes, and punctuation around `words` make no difference.
pub fn stands_in(passage: &str, words: &str) -> bool {
    let passage = signs(passage);
    let words = signs(words);
    let words = bare(&words);
    let stands_at = |start| {
        let end = ends_at(&passage, start, words);
        parts_words(&passage, start) && end.is_some_and(|end| parts_words(&passage, end))
    };
    !words.is_empty() && (0..passage.len()).any(stands_at)
}

fn signs(text: &str) -> Vec<Sign> {
    let kept = |&letter: &char| letter == SOFT_HYPHEN || !is_invisible(letter);
    let composed: String = text.chars().filter(kept).nfc().collect();
    let mut signs = Vec::new();
    let mut rest = composed.chars().peekable();
    while let Some(letter) = rest.next() {
        if letter.is_whitespace() {
            push_space(&mut signs);
        } else if matches!(letter, '-' | '\u{2010}' | SOFT_HYPHEN) {
            push_hyphen(&mut signs, letter, &mut rest);
        } else {
            let lowered = straighten_marks(letter).to_lowercase();
            signs.extend(lowered.map(|letter| Sign {
                letter: if letter == FINAL_SIGMA { SIGMA } else { letter },
                optional: false,
            }));
        }
    }
    signs
}

fn push_space(signs: &mut Vec<Sign>) {
    if signs.last().is_some_and(|sign| sign.letter != ' ') {
        signs.push(Sign {
            letter: ' ',
            optional: false,
        });
    }
}

/// Joins the two lines when the hyphen ends one after a letter.
fn push_hyphen(signs: &mut Vec<Sign>, hyphen: char, rest: &mut Peekable<Chars<'_>>) {
    let after_letter = signs.last().is_some_and(|sign| sign.letter.is_alphabetic());
    let (mut spaced, mut broken) = (false, false);
    while let Some(space) = rest.next_if(|next| next.is_whitespace()) {
        spaced = true;
        broken |= matches!(space, '\n' | '\r' | '\u{2028}');
    }
    let optional = after_letter && broken;
    if hyphen != SOFT_HYPHEN {
        signs.push(Sign {
            letter: '-',
            optional,
        });
    }
    if spaced && !optional {
        push_space(signs);
    }
}

const AROUND: [char; 14] = [
    ' ', '.', ',', ';', ':', '!', '?', '\u{2026}', '"', '\'', '(', ')', '[', ']',
];

/// Without the spaces, quotation marks and punctuation around them.
fn bare(words: &[Sign]) -> &[Sign] {
    let is_edge = |sign: &Sign| AROUND.contains(&sign.letter);
    let start = words.iter().position(|sign| !is_edge(sign));
    let end = words.iter().rposition(|sign| !is_edge(sign));
    match (start, end) {
        (Some(start), Some(end)) => &words[start..=end],
        _ => &[],
    }
}

/// Where `words` end when they begin at `start` of `passage`.
fn ends_at(passage: &[Sign], start: usize, words: &[Sign]) -> Option<usize> {
    let (mut at, mut next) = (start, 0);
    while let Some(word) = words.get(next) {
        let here = passage.get(at)?;
        if here.letter == word.letter {
            (at, next) = (at + 1, next + 1);
        } else if here.optional {
            at += 1;
        } else if word.optional {
            next += 1;
        } else {
            return None;
        }
    }
    Some(at)
}

/// Whether no word, and no word with an apostrophe, goes on across `at`.
fn parts_words(passage: &[Sign], at: usize) -> bool {
    let sure = |sign: &&Sign| !sign.optional;
    let mut before = passage[..at].iter().rev().filter(sure).map(|s| s.letter);
    let mut after = passage[at..].iter().filter(sure).map(|s| s.letter);
    let (last, first) = (before.next(), after.next());
    let in_word = |letter: char| letter.is_alphanumeric() || is_combining_mark(letter);
    let goes_on = |letter: Option<char>| letter.is_some_and(in_word);
    let joined = goes_on(last) && goes_on(first)
        || goes_on(last) && first == Some('\'') && goes_on(after.next())
        || goes_on(first) && last == Some('\'') && goes_on(before.next());
    !joined
}
