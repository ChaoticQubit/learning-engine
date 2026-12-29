use std::ops::Range;

/// Marks that end a sentence only before a space.
const STOPS: [char; 4] = ['.', '!', '?', '\u{2026}'];
/// Marks of writing without spaces between sentences.
const WIDE_STOPS: [char; 3] = ['\u{3002}', '\u{ff01}', '\u{ff1f}'];
const CLOSERS: [char; 6] = ['"', '\'', ')', ']', '\u{201d}', '\u{2019}'];
const OPENERS: [char; 5] = ['"', '\'', '(', '\u{201c}', '\u{2018}'];
/// Signs that divide a word at the end of a line.
const DIVIDERS: [char; 3] = ['-', '\u{2010}', '\u{ad}'];
const SHORTENED: [&str; 18] = [
    "Mr", "Mrs", "Ms", "Dr", "Prof", "St", "Fig", "Figs", "Eq", "Eqs", "No", "Vol", "Sec", "vs",
    "cf", "e.g", "i.e", "pp",
];

/// The words of a text as byte ranges. Writing without spaces is also parted
/// after its own full stops, and a word divided at a line end stays whole.
pub(crate) fn words(text: &str) -> Vec<Range<usize>> {
    let mut words = Vec::new();
    let mut start = None;
    for (at, letter) in text.char_indices() {
        if letter == '\n' && start.is_some() && text[..at].ends_with(DIVIDERS) {
            continue;
        }
        if letter.is_whitespace() {
            words.extend(start.take().map(|from| from..at));
            continue;
        }
        let from = *start.get_or_insert(at);
        if WIDE_STOPS.contains(&letter) {
            words.push(from..at + letter.len_utf8());
            start = None;
        }
    }
    words.extend(start.map(|from| from..text.len()));
    words
}

/// The sentences of a text as byte ranges. A boundary that is missed only
/// makes a sentence longer.
pub(crate) fn sentences(text: &str) -> Vec<Range<usize>> {
    let words = words(text);
    let mut sentences = Vec::new();
    let mut start = None;
    for (at, word) in words.iter().enumerate() {
        let from = *start.get_or_insert(word.start);
        let next = words.get(at + 1).map(|next| &text[next.clone()]);
        if next.is_none_or(|next| ends_sentence(&text[word.clone()], next)) {
            sentences.push(from..word.end);
            start = None;
        }
    }
    sentences
}

fn ends_sentence(word: &str, next: &str) -> bool {
    let bare = word.trim_end_matches(CLOSERS);
    if bare.ends_with(WIDE_STOPS) {
        return true;
    }
    let goes_on = next.starts_with(char::is_lowercase);
    bare.ends_with(STOPS) && !goes_on && !is_shortened(bare)
}

/// Whether the full stop of `word` belongs to an abbreviation or an initial.
fn is_shortened(word: &str) -> bool {
    let Some(stem) = word.strip_suffix('.') else {
        return false;
    };
    let stem = stem.trim_start_matches(OPENERS);
    let mut letters = stem.chars();
    let initial = letters.next().is_some_and(char::is_uppercase) && letters.next().is_none();
    initial || SHORTENED.contains(&stem)
}
