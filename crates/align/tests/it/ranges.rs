use align::{BookText, PageMatch};
use contract::CharRange;

use crate::books::{Seeded, Traced, as_strs, book, reading, traced};
use crate::one;

fn matched(page: &str, read: &[&str]) -> PageMatch {
    let index = BookText::new(vec![page.to_owned()]);
    one(index.page_of(read))
}

/// The characters of the page that the read words `first` to `last` stand for.
fn said(page: &str, found: &PageMatch, first: usize, last: usize) -> String {
    let passage = found.range_of(first, last).expect("a range");
    let [(_, range)] = passage.parts.as_slice() else {
        panic!("expected one part, got {:?}", passage.parts);
    };
    let letters = page.chars().skip(range.start() as usize);
    letters
        .take((range.end() - range.start()) as usize)
        .collect()
}

const PAGE: &str = "The phenomena of habit in living beings are due to the \
plas-\nticity of the organic materials of which their bodies are com\u{ad}\nposed. \
\u{201c}Plasticity,\u{201d} then, in the wide sense of the word, means the \
posses-\nsion of a structure weak enough to yield to an in\u{fb02}uence, but \
strong enough not to yield all at once. The organic matter, especially the \
ner vous tissue, seems endowed with it.";

#[test]
fn ends_lie_on_whole_words_without_the_punctuation_around_them() {
    let read: Vec<&str> = PAGE.split_whitespace().collect();
    let found = matched(PAGE, &read);

    assert_eq!(said(PAGE, &found, 0, 3), "The phenomena of habit");
    assert_eq!(said(PAGE, &found, 10, 13), "the plas-\nticity of");
    let start = read.iter().position(|word| word.contains("Plasticity"));
    let start = start.expect("the word");
    assert_eq!(said(PAGE, &found, start, start), "Plasticity");
}

#[test]
fn ligatures_split_words_and_wrong_letters_keep_the_range_in_place() {
    let read = "due to the plasticity of the organ1c materials of which their \
        bodies are composed Plasticity then in the wide sense of the word rneans \
        the possession of a structure weak enough to yie1d to an influence but \
        strong enough not to yield all at once The organic matter especially the \
        nervous tissue seems endowed";
    let read: Vec<&str> = read.split_whitespace().collect();
    let found = matched(PAGE, &read);
    let at = |word: &str| read.iter().position(|&read| read == word).expect("read");

    let range = said(PAGE, &found, at("organ1c"), at("materials"));
    assert_eq!(range, "organic materials");
    assert_eq!(
        said(PAGE, &found, at("influence"), at("influence")),
        "in\u{fb02}uence"
    );
    assert_eq!(said(PAGE, &found, at("rneans"), at("rneans")), "means");
    assert_eq!(
        said(PAGE, &found, at("nervous"), at("tissue")),
        "ner vous tissue"
    );
}

#[test]
fn a_phrase_that_stands_twice_is_found_where_it_was_read() {
    let sentence = "a new pathway is formed in the brain";
    let page = format!(
        "When an act is first done {sentence} and it costs much effort. \
         Later the current goes more easily, because the second time that \
         {sentence} no longer, it is only deepened."
    );
    let read: Vec<&str> = page.split_whitespace().collect();
    let found = matched(&page, &read);
    let second = read.iter().rposition(|&word| word == "new").expect("new");

    let passage = found.range_of(second, second + 2).expect("a range");

    let wanted = page.rfind("new pathway is").expect("twice") as u32;
    let wanted = CharRange::new(wanted, wanted + 14).expect("a range");
    assert_eq!(passage.parts[0].1, wanted);
}

#[test]
fn columns_in_another_order_than_the_page_text_are_both_found() {
    let pages = book(2);
    let columns: Vec<&str> = pages[0].lines().collect();
    let (left, right) = columns.split_at(columns.len() / 2);
    let page = format!("{}\n{}", right.join("\n"), left.join("\n"));
    let read: Vec<&str> = pages[0].split_whitespace().collect();
    let found = matched(&page, &read);

    for first in [6, 40, read.len() - 30] {
        let expected = read[first..first + 4].join(" ");
        assert_eq!(
            said(&page, &found, first, first + 3).replace('\n', " "),
            expected
        );
    }
}

#[test]
fn both_copies_of_a_line_read_twice_stand_on_that_line() {
    let pages = book(1);
    let mut lines: Vec<&str> = pages[0].lines().collect();
    lines.insert(9, lines[9]);
    let lines = lines.join("\n");
    let read: Vec<&str> = lines.split_whitespace().collect();
    let found = matched(&pages[0], &read);
    let line = pages[0].lines().nth(9).expect("a line");
    let before: usize = pages[0]
        .lines()
        .take(9)
        .map(|line| line.split(' ').count())
        .sum();

    for first in [before, before + 9] {
        assert_eq!(said(&pages[0], &found, first, first + 8), line);
    }
}

#[test]
fn words_that_are_not_on_the_page_have_no_range() {
    let pages = book(3);
    let mut read = reading(&pages[1], 2, 8);
    let junk = ["qqqq", "zzzz", "xxxx"].map(str::to_owned);
    let at = read.len();
    read.extend(junk);
    let found = matched(&pages[1], &as_strs(&read));

    assert!(found.range_of(at, at + 2).is_none());
    assert!(found.range_of(3, 2).is_none());
    assert!(found.range_of(0, read.len()).is_none());
    let sure = found.range_of(2, 8).expect("a range").confidence;
    assert!(sure > 0.8, "{sure}");
}

/// Start and end of each word between spaces, counted here and not by the crate.
fn spans(page: &str) -> Vec<(u32, u32)> {
    let mut spans = Vec::new();
    let mut start = 0;
    for piece in page.split_inclusive([' ', '\n']) {
        let length = piece.trim_end().len() as u32;
        spans.push((start, start + length));
        start += piece.len() as u32;
    }
    spans
}

fn truth(spans: &[(u32, u32)], run: &[Traced]) -> (u32, u32) {
    let first = run.iter().map(|word| word.first).min().unwrap_or(0);
    let last = run.iter().map(|word| word.last).max().unwrap_or(0);
    (spans[first].0, spans[last].1)
}

#[test]
fn most_runs_of_a_bad_reading_are_exact_and_the_rest_one_word_off() {
    let pages = book(8);
    let index = BookText::new(pages.clone());
    let mut seeded = Seeded::new(21);
    let (mut exact, mut near, mut all) = (0, 0, 0);
    for (page, text) in pages.iter().enumerate() {
        let read = traced(text, 10, page as u64);
        let words: Vec<&str> = read.iter().map(|word| word.text.as_str()).collect();
        let found = one(index.page_of(&words));
        let spans = spans(text);
        for _ in 0..50 {
            let first = seeded.below(read.len() - 8);
            let last = first + seeded.below(8);
            let expected = truth(&spans, &read[first..=last]);
            let range = found
                .range_of(first, last)
                .map(|passage| passage.parts[0].1);
            let got = range.map_or((0, 0), |range| (range.start(), range.end()));
            exact += u32::from(got == expected);
            near += u32::from(got.0.abs_diff(expected.0) <= 10 && got.1.abs_diff(expected.1) <= 10);
            all += 1;
        }
    }
    assert!(exact * 100 >= all * 90, "{exact} of {all} exact");
    assert!(near * 100 >= all * 97, "{near} of {all} within a word");
}

#[test]
fn a_reading_of_a_very_long_page_is_still_laid_on_it() {
    let page = book(8).join("\n");
    let read: Vec<&str> = page.split_whitespace().collect();
    let found = matched(&page, &read);
    let last = read.len() - 1;

    assert_eq!(said(&page, &found, 20, 22), read[20..=22].join(" "));
    assert_eq!(
        said(&page, &found, last - 1, last),
        read[last - 1..].join(" ")
    );
}

/// Long enough to be cut, with a last word too short to be found alone.
#[test]
fn the_last_letters_of_a_very_long_page_have_a_place() {
    let text = book(8).join(" ").to_lowercase();
    let mut letters: String = text.chars().filter(char::is_ascii_lowercase).collect();
    letters.truncate(8191);
    let words: Vec<&str> = letters.as_bytes().chunks(7).map(as_word).collect();
    let page = format!("{} oz", words.join(" "));
    let read: Vec<&str> = page.split_whitespace().collect();
    let last = read.len() - 1;

    assert_eq!(said(&page, &matched(&page, &read), last, last), "oz");
}

fn as_word(letters: &[u8]) -> &str {
    std::str::from_utf8(letters).expect("plain letters")
}
