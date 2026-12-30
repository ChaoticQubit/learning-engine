use std::ops::Range;

use crate::words::{Kind, kind_of, number_of};

/// How many words a sentence may have on each side of the word that names a
/// figure.
const REACH: usize = 80;
const MOST_NUMBERS: usize = 6;
const AND: [&str; 6] = ["and", "y", "und", "et", "to", "through"];
const SHORT: [&str; 10] = [
    "fig.", "figs.", "e.g.", "i.e.", "vs.", "al.", "no.", "eq.", "sec.", "p.",
];

/// A number that a text names, and where the sentence that does so stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub kind: Kind,
    pub label: String,
    pub sentence: Range<usize>,
}

/// The figures and tables that a text names by number.
pub fn named(text: &str) -> Vec<Named> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let offset = |word: &str| word.as_ptr() as usize - text.as_ptr() as usize;
    let mut found = Vec::new();
    let mut from = 0;
    for at in 0..words.len() {
        if at > from && ends(words[at - 1]) && begins(words[at]) {
            from = at;
        }
        let Some(kind) = naming(words[at]) else {
            continue;
        };
        let first = words[from.max(at.saturating_sub(REACH))];
        let titled = end_of(&words, at, at + 2);
        let listed = words[at..=titled].iter().any(|word| word.contains("...."));
        let last = words[if from == at || listed {
            titled
        } else {
            end_of(&words, at, at + 1)
        }];
        let sentence = offset(first)..offset(last) + last.len();
        let labels = numbers(&words[at + 1..]).into_iter();
        found.extend(labels.map(|label| Named {
            kind,
            label,
            sentence: sentence.clone(),
        }));
    }
    found
}

fn naming(word: &str) -> Option<Kind> {
    let word = word.trim_start_matches(['(', '[']).trim_end_matches('.');
    kind_of(word).or_else(|| kind_of(word.trim_end_matches(['s', 'S'])))
}

/// `3`, or `3 and 4`, or `3, 4 and 5`.
fn numbers(after: &[&str]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut goes_on = true;
    for word in after.iter().take(MOST_NUMBERS) {
        let word = word.trim_start_matches(['(', '[']);
        if AND.contains(&word) && !found.is_empty() {
            goes_on = true;
            continue;
        }
        let Some((number, behind)) = number_of(word).filter(|_| goes_on) else {
            break;
        };
        let part = found.is_empty() && number.contains(|sign: char| sign.is_ascii_digit());
        if behind.starts_with(char::is_alphanumeric) && !part {
            break;
        }
        found.push(number);
        goes_on = [",", ";"].contains(&behind);
        if !goes_on && !behind.is_empty() {
            break;
        }
    }
    found
}

/// The last word of the sentence that goes through `at` and does not end
/// before `least`.
fn end_of(words: &[&str], at: usize, least: usize) -> usize {
    let last = (words.len() - 1).min(at + REACH);
    let closes =
        |end: usize| ends(words[end]) && words.get(end + 1).is_none_or(|next| begins(next));
    (least..last).find(|&end| closes(end)).unwrap_or(last)
}

fn ends(word: &str) -> bool {
    let word = word.trim_end_matches([')', '"', '\u{201d}', ']']);
    let short = || {
        let word = word.trim_start_matches('(').to_lowercase();
        SHORT.contains(&word.as_str())
    };
    word.ends_with(['.', '?', '!']) && !short()
}

fn begins(word: &str) -> bool {
    let first = word.chars().find(|letter| letter.is_alphanumeric());
    first.is_some_and(|first| first.is_uppercase() || first.is_numeric())
}
