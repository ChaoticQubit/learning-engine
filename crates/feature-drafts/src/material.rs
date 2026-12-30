use std::ops::Range;

use contract::{CharRange, Quote};

use crate::sentences::sentences;

/// How many characters of the page on each side help to understand a mark.
const BEFORE: usize = 700;
const AFTER: usize = 500;

/// What questions are written from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Material {
    /// The sentences of the mark. A proof stands in them.
    pub passage: Quote,
    /// The words the learner marked.
    pub marked: String,
    pub before: String,
    pub after: String,
    pub title: String,
    /// The section of the book, once books are cut into sections.
    pub section: Option<String>,
}

/// The sentences of a page that a mark touches, and what stands around them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surroundings {
    pub sentences: CharRange,
    pub before: String,
    pub after: String,
}

/// `None` when the mark touches no sentence of the page.
pub fn surroundings(page: &str, mark: CharRange) -> Option<Surroundings> {
    let all = sentences(page);
    let at = |character: u32| byte_of(page, character);
    let (from, to) = (at(mark.start()), at(mark.end()));
    let first = all.iter().position(|sentence| sentence.end > from)?;
    let last = all.iter().rposition(|sentence| sentence.start < to)?;
    let held = all.get(first..=last)?;
    let held = held.first()?.start..held.last()?.end;
    let before = all[..first].iter().rev();
    let after = all[last + 1..].iter();
    Some(Surroundings {
        sentences: characters(page, &held)?,
        before: near(page, before, |sentence| sentence.start..held.start, BEFORE),
        after: near(page, after, |sentence| held.end..sentence.end, AFTER),
    })
}

/// The whole sentences of `outward` whose way to the mark, given in bytes by
/// `way`, is `most` characters at most.
fn near<'a>(
    page: &str,
    outward: impl Iterator<Item = &'a Range<usize>>,
    way: impl Fn(&Range<usize>) -> Range<usize>,
    most: usize,
) -> String {
    let within = outward.take_while(|sentence| page[way(sentence)].chars().count() <= most);
    let mut within: Vec<&Range<usize>> = within.collect();
    within.sort_by_key(|sentence| sentence.start);
    let (Some(first), Some(last)) = (within.first(), within.last()) else {
        return String::new();
    };
    page[first.start..last.end].to_owned()
}

fn byte_of(text: &str, character: u32) -> usize {
    let found = text.char_indices().nth(character as usize);
    found.map_or(text.len(), |(at, _)| at)
}

fn characters(text: &str, bytes: &Range<usize>) -> Option<CharRange> {
    let count = |upto: usize| u32::try_from(text[..upto].chars().count()).ok();
    CharRange::new(count(bytes.start)?, count(bytes.end)?).ok()
}
