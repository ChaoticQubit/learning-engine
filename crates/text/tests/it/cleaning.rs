use std::time::{Duration, Instant};

use text::{Closeness, Phrase};

use crate::check;

#[test]
fn spelling_that_means_little_leaves_a_text_near() {
    check(&[
        ("Mitochondria", " mitochondria. ", Closeness::Same),
        ("caf\u{e9}", "cafe\u{301}", Closeness::Same),
        ("\u{fb01}nal", "final", Closeness::Typo),
        ("x\u{b2}", "x2", Closeness::Typo),
        ("well-known", "well known", Closeness::Typo),
        ("well\u{2014}known", "well known", Closeness::Typo),
        ("\u{2212}5", "-5", Closeness::Same),
        (
            "co\u{ad}op\u{200b}er\u{feff}ate",
            "cooperate",
            Closeness::Same,
        ),
        ("don\u{2019}t", "don't", Closeness::Same),
        ("\u{201c}(cell)?!\u{201d};:", "cell,", Closeness::Typo),
        ("\u{2018}cell\u{2019}", "[{cell}]", Closeness::Typo),
    ]);
}

#[test]
fn symbols_that_carry_meaning_are_never_the_same() {
    check(&[
        ("5", "-5", Closeness::Unclear),
        ("C++", "C", Closeness::Unclear),
        ("10%", "10", Closeness::Unclear),
        ("a^b", "ab", Closeness::Unclear),
        ("^", "", Closeness::Different),
        ("-.x", "-0.x", Closeness::Different),
    ]);
}

#[test]
fn a_raised_number_is_not_part_of_the_number_before_it() {
    check(&[
        ("10\u{2075}", "10^5", Closeness::Typo),
        ("10\u{2075}", "105", Closeness::Unclear),
        ("10\u{207b}\u{b2}\u{b3}", "10^-23", Closeness::Typo),
        ("10\u{200b}\u{2075}", "10^5", Closeness::Typo),
        ("x\u{b2}", "x^2", Closeness::Typo),
        ("Ca\u{b2}\u{207a}", "Ca2+", Closeness::Typo),
        ("H\u{2082}O", "h2o", Closeness::Typo),
        ("\u{b2}\u{b3}\u{2075}U", "235U", Closeness::Typo),
        ("(\u{b2}\u{b3}\u{2075}U)", "235U", Closeness::Typo),
        ("x^\u{b2}", "x\u{b2}", Closeness::Typo),
        ("10^\u{b2}", "10\u{b2}", Closeness::Typo),
        ("\u{e9}\u{b2}", "e\u{301}\u{b2}", Closeness::Same),
        ("(a+b)\u{b2}", "(a+b)^2", Closeness::Typo),
        ("2\u{207f}", "2^n", Closeness::Typo),
        ("x\u{207f}", "x^n", Closeness::Typo),
    ]);
}

#[test]
fn parts_of_a_number_keep_their_value() {
    check(&[
        ("5", ".5", Closeness::Different),
        ("0.5", "(.5)", Closeness::Typo),
        ("-0.5", "\u{2212}.5", Closeness::Typo),
        ("+0.5", "+.5", Closeness::Typo),
        ("5", "...5", Closeness::Typo),
        ("\u{bd}", "1/2", Closeness::Typo),
        ("1\u{bd}", "1 1/2", Closeness::Typo),
        ("1\u{bd}", "11/2", Closeness::Unclear),
        ("1\u{200b}\u{bd}", "1 1/2", Closeness::Typo),
    ]);
}

#[test]
fn a_dash_on_its_own_is_no_word() {
    check(&[("cell \u{2013} wall", "cell wall", Closeness::Typo)]);
}

#[test]
fn only_punctuation_is_empty() {
    for text in [
        "",
        "   ",
        "?!.,;:",
        "\"()[]{}\"",
        "- \u{2014}",
        "\u{2018}\u{201d} \u{2026}",
    ] {
        assert!(Phrase::new(text).is_empty(), "{text:?}");
    }
    assert!(!Phrase::new("a").is_empty());
}

#[test]
fn every_text_is_the_same_as_itself() {
    let texts = [
        "",
        "?",
        "-",
        "Mitochondria",
        "the cell wall",
        "3.5 and 1,000",
        "\u{5149}\u{5408}\u{4f5c}\u{7528}",
        "\u{395}\u{3bb}\u{3bb}\u{3ac}\u{3b4}\u{3b1}",
    ];
    for text in texts {
        check(&[(text, text, Closeness::Same)]);
    }
}

#[test]
fn a_long_text_finishes_in_time() {
    let one_word = "\u{e9}".repeat(200_000);
    let many_words = "\u{e9}t\u{e9} ".repeat(50_000);
    for long in [one_word, many_words] {
        within_the_limit(|| {
            let phrase = Phrase::new(&long);
            assert_eq!(phrase.compare(&phrase), Closeness::Same);
        });
        within_the_limit(|| {
            let longer = format!("{long} z");
            let found = Phrase::new(&long).compare(&Phrase::new(&longer));
            assert_ne!(found, Closeness::Same);
        });
        within_the_limit(|| check(&[("the cell wall", &long, Closeness::Different)]));
        within_the_limit(|| check(&[(&long, "the cell wall", Closeness::Different)]));
    }
}

/// Work that grows with the square of these lengths takes minutes.
fn within_the_limit(run: impl FnOnce()) {
    let start = Instant::now();
    run();
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
}
