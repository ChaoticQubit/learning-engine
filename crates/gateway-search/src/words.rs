use std::collections::HashSet;
use std::ops::RangeInclusive;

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

/// Punctuation outside ASCII. The joiners U+200B to U+200D stay in words.
const MARKS: [RangeInclusive<char>; 11] = [
    '\u{a1}'..='\u{bf}',
    '\u{d7}'..='\u{d7}',
    '\u{f7}'..='\u{f7}',
    '\u{964}'..='\u{965}',
    '\u{2000}'..='\u{200a}',
    '\u{200e}'..='\u{206f}',
    '\u{3000}'..='\u{303f}',
    '\u{ff01}'..='\u{ff0f}',
    '\u{ff1a}'..='\u{ff20}',
    '\u{ff3b}'..='\u{ff40}',
    '\u{ff5b}'..='\u{ff65}',
];

fn within(ranges: &[RangeInclusive<char>], letter: char) -> bool {
    ranges.iter().any(|range| range.contains(&letter))
}

fn separates(letter: char) -> bool {
    letter.is_whitespace()
        || letter.is_control()
        || letter.is_ascii_punctuation()
        || (!letter.is_alphanumeric() && within(&MARKS, letter))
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
