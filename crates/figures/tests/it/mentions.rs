//! The sentences of a book that name a figure by its number.

use contract::PageIndex;
use figures::parts::{named, start};
use figures::{Kind, MOST_AROUND_LETTERS, MOST_MENTIONS, MOST_SENTENCE_LETTERS, Mention};

use crate::frames::book;
use crate::grows::drawing;
use crate::hand::{page, written};

fn labels(text: &str) -> Vec<(Kind, String)> {
    let found = named(text).into_iter();
    found.map(|one| (one.kind, one.label)).collect()
}

#[test]
fn a_sentence_names_every_number_after_the_word() {
    let text = "Both work (see Figures 3 and 4-2). As Table IV shows, not all do.";
    let expected = [
        (Kind::Figure, "3".to_owned()),
        (Kind::Figure, "4-2".to_owned()),
        (Kind::Table, "IV".to_owned()),
    ];
    assert_eq!(labels(text), expected);
    assert!(labels("Figures are useful. Tables too.").is_empty());
    assert!(start(text).is_none());
}

#[test]
fn a_sentence_ends_at_its_point_and_not_at_an_abbreviation() {
    let text = "Pumps fail. In Fig. 2 the valve, e.g. this one, stays shut. Tanks do not.";
    let found = named(text);
    assert_eq!(
        &text[found[0].sentence.clone()],
        "In Fig. 2 the valve, e.g. this one, stays shut."
    );
}

#[test]
fn a_figure_knows_the_sentences_of_the_whole_book_that_name_it() {
    let before = written("The tanks of Figure 1 feed the pumps.", 50.0, 100.0, 10.0);
    let caption = written("Figure 1. Two tanks", 100.0, 250.0, 9.0);
    let after = written("Figure 1 is read from left to right.", 50.0, 300.0, 10.0);
    let found = book(&[
        page(vec![before], Vec::new()),
        page(vec![caption, after], drawing(160.0)),
    ]);
    let mention = |at, sentence: &str| Mention {
        page: PageIndex::new(at),
        sentence: sentence.to_owned(),
    };
    let expected = [
        mention(0, "The tanks of Figure 1 feed the pumps."),
        mention(1, "Figure 1 is read from left to right."),
    ];
    assert_eq!(found.figures[0].mentions, expected);
    assert!(found.figures[0].around.starts_with("The tanks of Figure 1"));
    assert!(found.figures[0].around.contains("left to right"));
}

#[test]
fn sentences_and_the_text_around_them_are_cut() {
    let long = "é ".repeat(MOST_SENTENCE_LETTERS);
    let named: Vec<_> = (0..2 * MOST_MENTIONS)
        .map(|at| format!("Sentence {at} of {long} names Figure 1 here. {long}"))
        .collect();
    let mut pages: Vec<_> = named
        .iter()
        .map(|text| page(vec![written(text, 0.0, 100.0, 0.02)], Vec::new()))
        .collect();
    let caption = written("Figure 1. Two tanks", 100.0, 250.0, 9.0);
    pages.push(page(vec![caption], drawing(160.0)));
    let found = book(&pages);
    let figure = &found.figures[0];
    assert_eq!(figure.mentions.len(), MOST_MENTIONS);
    let longest = figure
        .mentions
        .iter()
        .map(|one| one.sentence.chars().count())
        .max();
    assert!(longest <= Some(MOST_SENTENCE_LETTERS));
    assert!(figure.around.chars().count() <= MOST_AROUND_LETTERS);
    assert!(figure.around.chars().count() > MOST_AROUND_LETTERS / 2);
}

#[test]
fn a_sentence_that_starts_like_the_caption_of_a_framed_figure_is_kept() {
    let caption = written("Figure 1. Two tanks", 100.0, 250.0, 9.0);
    let text = written(
        "Figure 1. These pumps are explained below.",
        50.0,
        600.0,
        10.0,
    );
    let found = book(&[page(vec![caption, text], drawing(160.0))]);
    let said: Vec<&str> = found.figures[0]
        .mentions
        .iter()
        .map(|one| one.sentence.as_str())
        .collect();
    assert!(said.concat().contains("explained below"), "{said:?}");
    assert!(!said.concat().contains("Two tanks"), "{said:?}");
}
