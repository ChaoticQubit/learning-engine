use std::ops::Range;

use align::{BookText, PageMatch};
use contract::PageIndex;

use crate::books::book;
use crate::one;

const PAGE: &str = "A river carries fine sand toward the delta, where the slow \
water drops its load\u{2014}layer upon layer\u{2014}and the infor-\nmation \
written in those layers tells a patient reader how wet each summer was.";

/// The numbers of the words of the page, by what each word holds.
const DELTA: u32 = 7;
const LOAD: u32 = 14;
const LAYER: u32 = 15;
const INFORMATION: u32 = 20;
const WORDS: u32 = 34;

fn matched(read: &[&str]) -> PageMatch {
    one(BookText::new(vec![PAGE.to_owned()]).page_of(read))
}

fn one_word(number: u32) -> Option<Range<u32>> {
    Some(number..number + 1)
}

fn spaced() -> Vec<&'static str> {
    PAGE.split_whitespace().collect()
}

fn text_of(words: Range<u32>) -> Option<String> {
    let index = BookText::new(vec![PAGE.to_owned()]);
    let range = index.chars_of(PageIndex::new(0), words)?;
    let letters = PAGE.chars().skip(range.start() as usize);
    let count = (range.end() - range.start()) as usize;
    Some(letters.take(count).collect())
}

fn at(read: &[&str], word: &str) -> usize {
    read.iter().position(|&read| read == word).expect("read")
}

#[test]
fn each_read_word_has_the_number_of_its_word_on_the_page() {
    let read = spaced();
    let found = matched(&read);

    assert_eq!(found.words_of(0), Some(0..1));
    assert_eq!(found.words_of(at(&read, "delta,")), one_word(DELTA));
    assert_eq!(found.words_of(read.len() - 1), one_word(WORDS - 1));
    assert_eq!(found.words_of(read.len()), None);
}

#[test]
fn a_read_word_over_two_words_stands_for_both() {
    let mut read = spaced();
    let join = at(&read, "the");
    read.splice(join..=join + 1, ["thedelta,"]);
    let found = matched(&read);

    assert_eq!(found.words_of(join), Some(DELTA - 1..DELTA + 1));
    assert_eq!(found.words_of(join + 1), one_word(DELTA + 1));
}

#[test]
fn words_joined_by_a_long_dash_are_all_given_to_the_one_read_word() {
    let read = spaced();
    let join = at(&read, "load\u{2014}layer");

    assert_eq!(matched(&read).words_of(join), Some(LOAD..LAYER + 1));
}

#[test]
fn a_word_of_which_a_read_word_holds_little_is_not_given_to_it() {
    let mut read = spaced();
    let join = at(&read, "load\u{2014}layer");
    read[join] = "loadla";

    assert_eq!(matched(&read).words_of(join), one_word(LOAD));
}

#[test]
fn a_read_word_over_too_many_words_has_only_the_one_with_most_letters() {
    let mut read = spaced();
    let glued: String = read.drain(..12).collect();
    read.insert(0, &glued);

    let given = matched(&read).words_of(0).expect("a word");

    assert_eq!(given.len(), 1);
}

#[test]
fn both_halves_of_a_word_have_its_number() {
    let mut read = spaced();
    let halved = at(&read, "patient");
    read.splice(halved..=halved, ["pati", "ent"]);
    let found = matched(&read);
    let number = found.words_of(halved);

    assert!(number.is_some());
    assert_eq!(found.words_of(halved + 1), number);
}

#[test]
fn a_word_divided_at_a_line_end_is_one_word_on_both_lines() {
    let read = spaced();
    let found = matched(&read);
    let first = at(&read, "infor-");

    assert_eq!(found.words_of(first), one_word(INFORMATION));
    assert_eq!(found.words_of(first + 1), one_word(INFORMATION));
    let whole = text_of(INFORMATION..INFORMATION + 1);
    assert_eq!(whole.as_deref(), Some("infor-\nmation"));
}

#[test]
fn a_read_word_that_the_page_lacks_has_no_number() {
    let mut read = spaced();
    let odd = at(&read, "patient");
    read[odd] = "qqqqqqq";

    assert_eq!(matched(&read).words_of(odd), None);
}

#[test]
fn a_word_read_mostly_wrong_has_no_number_though_it_stands_in_place() {
    let mut read = spaced();
    let poor = at(&read, "carries");
    read[poor] = "cqqqqqs";
    let found = matched(&read);

    assert_eq!(found.words_of(poor), None);
    assert!(found.words_of(poor + 1).is_some());
}

#[test]
fn words_of_the_other_page_of_a_spread_have_no_number() {
    let pages = book(12);
    let index = BookText::new(pages.clone());
    let lines = pages[4].lines().skip(10);
    let next = pages[5].lines().skip(1).take(14);
    let shown: Vec<&str> = lines.chain(next).collect();
    let shown = shown.join("\n");
    let read: Vec<&str> = shown.split_whitespace().collect();
    let found = one(index.page_of(&read));
    let other = match found.page().get() {
        4 => read.len() - 1,
        _ => 0,
    };

    assert_eq!(found.words_of(other), None);
    let own = read.len() - 1 - other;
    assert!(found.words_of(own).is_some());
}

#[test]
fn a_run_of_words_is_given_back_as_its_characters() {
    assert_eq!(text_of(0..3).as_deref(), Some("A river carries"));
    let dashed = text_of(LOAD..LAYER + 1);
    assert_eq!(dashed.as_deref(), Some("load\u{2014}layer"));
    let last = text_of(WORDS - 1..WORDS);
    assert_eq!(last.as_deref(), Some("was"));
}

#[test]
fn words_that_the_page_does_not_have_give_nothing() {
    let index = BookText::new(vec![PAGE.to_owned()]);

    assert_eq!(index.word_count(PageIndex::new(0)), Some(WORDS));
    assert_eq!(index.word_count(PageIndex::new(1)), None);
    assert_eq!(index.chars_of(PageIndex::new(1), 0..1), None);
    assert_eq!(text_of(3..3), None);
    assert_eq!(text_of(WORDS - 1..WORDS + 1), None);
}
