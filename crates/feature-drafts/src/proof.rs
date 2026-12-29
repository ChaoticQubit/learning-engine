use std::ops::Range;

use contract::{CharRange, Quote};
use text::stands_in;

use crate::sentences::{sentences, words};

/// Where `proof` stands in the passage, as ranges of its page: the sentences
/// that hold it, and the words of those sentences that it takes.
pub fn stand(passage: &Quote, proof: &str) -> Option<(CharRange, CharRange)> {
    let text = passage.text.as_str();
    let sentences = narrowest(text, &sentences(text), proof)?;
    let held = &text[sentences.clone()];
    let words = narrowest(held, &words(held), proof)?;
    let words = sentences.start + words.start..sentences.start + words.end;
    Some((of_page(passage, sentences), of_page(passage, words)))
}

/// The shortest run of `parts` that holds the first place where `proof` stands.
fn narrowest(text: &str, parts: &[Range<usize>], proof: &str) -> Option<Range<usize>> {
    let holds = |first: usize, last: usize| {
        let run = &text[parts[first].start..parts[last].end];
        stands_in(run, proof)
    };
    let last = (0..parts.len()).find(|&last| holds(0, last))?;
    let first = (0..=last).rev().find(|&first| holds(first, last))?;
    Some(parts[first].start..parts[last].end)
}

fn of_page(passage: &Quote, bytes: Range<usize>) -> CharRange {
    let characters = |upto: usize| {
        let count = passage.text[..upto].chars().count();
        passage.range.start() + u32::try_from(count).expect("a passage is short")
    };
    let range = CharRange::new(characters(bytes.start), characters(bytes.end));
    range.expect("a run of words holds a character")
}
