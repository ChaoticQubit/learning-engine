use contract::{CharRange, Quote};
use feature_drafts::stand;

use crate::scripted::quote;

/// Where the passage of these tests begins on its page.
const FROM: u32 = 100;

fn passage(text: &str) -> Quote {
    let length = u32::try_from(text.chars().count()).expect("short");
    let range = CharRange::new(FROM, FROM + length).expect("not empty");
    Quote {
        range,
        ..quote(text)
    }
}

/// The characters of `text` that `range` of its page names.
fn cut(text: &str, range: CharRange) -> String {
    let start = (range.start() - FROM) as usize;
    let length = (range.end() - range.start()) as usize;
    text.chars().skip(start).take(length).collect()
}

/// The sentences and then the words of `text` that `proof` stands in.
fn quoted(text: &str, proof: &str) -> (String, String) {
    let found = stand(&passage(text), proof);
    let (sentences, words) = found.expect("the proof stands");
    (cut(text, sentences), cut(text, words))
}

const TEXT: &str = "Prof. W. James wrote this in 1890. Habit is thus the enormous\nfly-wheel of soci-\nety, its most precious conservative agent. It alone keeps us in bounds, e.g. the poor. \u{201c}Is it so?\u{201d} He thought so.";

#[test]
fn the_quote_is_the_sentence_the_proof_stands_in() {
    let (sentences, words) = quoted(TEXT, "the enormous fly-wheel of society");
    assert_eq!(
        sentences,
        "Habit is thus the enormous\nfly-wheel of soci-\nety, its most precious conservative agent."
    );
    assert_eq!(words, "the enormous\nfly-wheel of soci-\nety,");
}

#[test]
fn an_abbreviation_and_an_initial_do_not_end_a_sentence() {
    let (first, _) = quoted(TEXT, "wrote this in 1890");
    assert_eq!(first, "Prof. W. James wrote this in 1890.");
    let (bounds, _) = quoted(TEXT, "keeps us in bounds");
    assert_eq!(bounds, "It alone keeps us in bounds, e.g. the poor.");
}

#[test]
fn a_proof_over_two_sentences_quotes_both() {
    let (sentences, words) = quoted(TEXT, "the poor. \"Is it so");
    assert_eq!(
        sentences,
        "It alone keeps us in bounds, e.g. the poor. \u{201c}Is it so?\u{201d}"
    );
    assert_eq!(words, "the poor. \u{201c}Is it so?\u{201d}");
}

#[test]
fn the_range_counts_characters_with_accents_and_line_breaks() {
    let text = "Caf\u{e9} na\u{ef}ve \u{1f9ec}. L'\u{e9}lan vital\nest une cre\u{301}ation impre\u{301}visible. Fin.";
    let (sentences, words) = quoted(text, "est une cr\u{e9}ation impr\u{e9}visible");
    assert_eq!(
        sentences,
        "L'\u{e9}lan vital\nest une cre\u{301}ation impre\u{301}visible."
    );
    assert_eq!(words, "est une cre\u{301}ation impre\u{301}visible.");
}

#[test]
fn a_sentence_cut_by_the_picked_words_stays_inside_them() {
    let picked = "enormous fly-wheel of society, its most";
    let (sentences, _) = quoted(picked, "enormous fly-wheel of society");
    assert_eq!(sentences, picked);
}

#[test]
fn a_proof_that_does_not_stand_has_no_place() {
    assert_eq!(stand(&passage(TEXT), "habit is a brake"), None);
}

#[test]
fn the_first_half_of_a_divided_word_is_not_the_word() {
    let text = "The very common-\nplace example differs from the very common example.";
    let (_, words) = quoted(text, "the very common");
    assert_eq!(words, "the very common");
}
