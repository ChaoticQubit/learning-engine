use text::{Closeness, Phrase};

use crate::check;

#[test]
fn words_forgive_accents_and_typos() {
    check(&[
        ("caf\u{e9}", "cafe", Closeness::Typo),
        ("photosynthesis", "photosynthesys", Closeness::Typo),
        ("receive", "recieve", Closeness::Typo),
        ("photosynthesis", "fotosynthesis", Closeness::Unclear),
        ("hypertension", "hypotension", Closeness::Unclear),
        ("mitosis", "meiosis", Closeness::Different),
        ("cat", "car", Closeness::Different),
        (
            "\u{395}\u{3bb}\u{3bb}\u{3ac}\u{3b4}\u{3b1}",
            "\u{395}\u{3bb}\u{3bb}\u{3b1}\u{3b4}\u{3b1}",
            Closeness::Typo,
        ),
    ]);
}

#[test]
fn the_expected_word_sets_how_many_edits_pass() {
    check(&[
        ("cell", "cells", Closeness::Different),
        ("cells", "cell", Closeness::Typo),
        ("mitosis", "mitsoi", Closeness::Different),
        ("membrane", "membarn", Closeness::Different),
        ("ribosomes", "ribosmoe", Closeness::Unclear),
        ("chloroplast", "klorplast", Closeness::Different),
    ]);
}

#[test]
fn numbers_and_uncased_scripts_are_not_typos() {
    check(&[
        ("1945", "1946", Closeness::Different),
        ("3.5", "35", Closeness::Unclear),
        ("1,000", "1000", Closeness::Unclear),
        ("1'000", "1\u{2019}000", Closeness::Same),
        ("5.", "5", Closeness::Same),
        (
            "\u{5149}\u{5408}\u{4f5c}\u{7528}",
            "\u{5149}\u{5408}\u{4f5c}\u{70ba}",
            Closeness::Different,
        ),
    ]);
}

#[test]
fn a_long_word_needs_every_letter() {
    let longest = "a".repeat(64);
    let longer = "a".repeat(65);
    let slipped = |word: &str| format!("{}b", &word[1..]);
    check(&[
        (&longest, &slipped(&longest), Closeness::Typo),
        (&longer, &slipped(&longer), Closeness::Different),
        (&longer, &longer, Closeness::Same),
    ]);
}

#[test]
fn phrases_compare_word_by_word_and_as_a_run() {
    check(&[
        ("", "?", Closeness::Typo),
        ("cell", "", Closeness::Different),
        ("", "cell", Closeness::Different),
        ("receive energy", "recieve enrgy", Closeness::Typo),
        (
            "receive photosynthesis",
            "recieve fotosynthesis",
            Closeness::Unclear,
        ),
        ("cell wall", "cell ball", Closeness::Different),
        ("black bird", "blackbird", Closeness::Typo),
        ("ice cream", "icec ream", Closeness::Typo),
        ("1 23", "12 3", Closeness::Unclear),
        ("5kg", "5 kg", Closeness::Unclear),
        ("mitosis", "not mitosis", Closeness::Unclear),
        ("the cell wall", "cell wall", Closeness::Unclear),
        ("plant wall", "the plnt wall", Closeness::Unclear),
        ("cell wall", "nucleus of cells", Closeness::Different),
        ("the plant cell wall", "the wall", Closeness::Different),
    ]);
}

#[test]
fn whether_two_texts_are_the_same_is_asked_without_their_words() {
    for (expected, typed, same) in [
        ("The Cell", "the  cell.", true),
        ("Aa", "aa", false),
        ("cell wall", "cellwall", false),
        ("mitochondria", "mitocondria", false),
    ] {
        let found = Phrase::new(expected).is_same(&Phrase::new(typed));
        assert_eq!(found, same, "{expected} {typed}");
    }
}

#[test]
fn a_part_is_looked_for_in_up_to_a_hundred_words() {
    let answer = "cell wall";
    let around = |words: usize| format!("{answer}{}", " and".repeat(words - 2));
    check(&[
        (answer, &around(100), Closeness::Unclear),
        (&around(100), answer, Closeness::Unclear),
        (answer, &around(101), Closeness::Different),
        (&around(101), answer, Closeness::Different),
    ]);
}
