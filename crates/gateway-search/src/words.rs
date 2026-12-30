use std::collections::HashSet;
use std::ops::RangeInclusive;

use unicode_normalization::char::is_combining_mark;

/// Thai, Lao, Myanmar, Khmer, kana and Chinese letters, whose words stand
/// without spaces.
const JOINED: [RangeInclusive<char>; 9] = [
    '\u{e00}'..='\u{eff}',
    '\u{1000}'..='\u{109f}',
    '\u{1780}'..='\u{17ff}',
    '\u{3040}'..='\u{30ff}',
    '\u{3400}'..='\u{4dbf}',
    '\u{4e00}'..='\u{9fff}',
    '\u{f900}'..='\u{faff}',
    '\u{20000}'..='\u{2ffff}',
    '\u{30000}'..='\u{3ffff}',
];

/// The joiners that stay in words.
const JOINERS: RangeInclusive<char> = '\u{200b}'..='\u{200d}';

/// Letters of a font's own, which some books are set in.
const PRIVATE: RangeInclusive<char> = '\u{e000}'..='\u{f8ff}';

fn within(ranges: &[RangeInclusive<char>], letter: char) -> bool {
    ranges.iter().any(|range| range.contains(&letter))
}

/// Whether a word can be this letter alone.
fn speaks(letter: char) -> bool {
    letter.is_alphanumeric() || PRIVATE.contains(&letter)
}

/// All but letters, numbers and what is joined to them, as in the index.
fn separates(letter: char) -> bool {
    !(speaks(letter) || is_combining_mark(letter) || JOINERS.contains(&letter))
}

/// A word, or each pair of neighbours in a run of a script without spaces.
fn pieces_of(chunk: &str) -> Vec<String> {
    let letters: Vec<char> = chunk.chars().collect();
    let mut found = Vec::new();
    for run in letters.chunk_by(|a, b| within(&JOINED, *a) == within(&JOINED, *b)) {
        match run {
            [first, _, ..] if within(&JOINED, *first) => {
                found.extend(run.windows(2).map(String::from_iter));
            }
            _ => found.push(run.iter().collect()),
        }
    }
    found
}

/// The searched words of a text, each once whatever its capitals. A run of a
/// script without spaces gives its pairs of neighbours.
pub fn words(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    text.split(separates)
        .filter(|chunk| chunk.contains(speaks))
        .flat_map(pieces_of)
        .filter(|word| seen.insert(word.to_lowercase()))
        .collect()
}

/// The text with each letter of a script without spaces on its own, as an
/// index of words needs it, both for a piece and for a searched word.
pub fn spaced(text: &str) -> String {
    let mut apart = String::with_capacity(text.len());
    for letter in text.chars() {
        if within(&JOINED, letter) {
            apart.extend([' ', letter, ' ']);
        } else {
            apart.push(letter);
        }
    }
    apart
}
