use align::{BookText, Passage};
use contract::PageIndex;

use crate::books::{as_strs, book, reading};
use crate::{one, pages_of};

/// The lines of one page of another edition: the end of page 4 and the start of
/// page 5 here.
fn across(pages: &[String]) -> String {
    let lines: Vec<&str> = pages[4].lines().collect();
    let next = pages[5].lines().skip(1).take(14);
    let both = lines.iter().skip(16).copied().chain(next);
    both.collect::<Vec<_>>().join("\n")
}

fn texts(pages: &[String], passage: &Passage) -> Vec<(u32, String)> {
    let parts = passage.parts.iter().map(|&(page, range)| {
        let chars = pages[page.get() as usize].chars();
        let chars = chars.skip(range.start() as usize);
        let text = chars.take((range.end() - range.start()) as usize);
        (page.get(), text.collect())
    });
    parts.collect()
}

#[test]
fn a_reading_that_lies_over_two_pages_has_ranges_on_both() {
    let pages = book(12);
    let index = BookText::new(pages.clone());
    let shown = across(&pages);
    let read: Vec<&str> = shown.split_whitespace().collect();
    let found = one(index.page_of(&read));
    let border = 15 * 9;
    let said = |first: usize, last: usize| {
        let passage = found.range_of(first, last).expect("a range");
        texts(&pages, &passage)
    };

    assert!(found.confidence() > 0.9, "{}", found.confidence());
    assert_eq!(said(0, 2), [(4, read[..3].join(" "))]);
    let after = read[border + 5..border + 8].join(" ");
    assert_eq!(said(border + 5, border + 7), [(5, after)]);
    let parts = said(border - 2, border + 1);
    let expected = [
        (4, read[border - 2..border].join(" ")),
        (5, read[border..border + 2].join(" ")),
    ];
    assert_eq!(parts, expected);
}

#[test]
fn a_bad_reading_over_two_pages_is_still_one_match() {
    let pages = book(12);
    let index = BookText::new(pages.clone());
    let read = reading(&across(&pages), 5, 2);

    let found = one(index.page_near(&as_strs(&read), PageIndex::new(3)));

    let passage = found.range_of(0, read.len() - 1).expect("a range");
    let on: Vec<u32> = passage.parts.iter().map(|part| part.0.get()).collect();
    assert_eq!(on, [4, 5]);
}

#[test]
fn a_word_cut_by_the_end_of_a_page_has_a_part_on_each() {
    let mut pages = book(4);
    pages[1].push_str("\nthe doctrine of plas-");
    pages[2] = format!("ticity holds for the nerves\n{}", pages[2]);
    let index = BookText::new(pages.clone());
    let mut read: Vec<&str> = pages[1]
        .lines()
        .skip(20)
        .flat_map(str::split_whitespace)
        .collect();
    read.pop();
    let at = read.len();
    read.push("plasticity");
    read.extend(
        pages[2]
            .lines()
            .take(12)
            .flat_map(str::split_whitespace)
            .skip(1),
    );

    let found = one(index.page_of(&read));
    let passage = found.range_of(at, at).expect("a range");

    let expected = [(1, "plas".to_owned()), (2, "ticity".to_owned())];
    assert_eq!(texts(&pages, &passage), expected);
}

/// A long page stands before and after a short one, so either pair fits.
#[test]
fn two_pairs_of_pages_that_share_one_are_both_named() {
    let pages = book(2);
    let short: Vec<&str> = pages[1].split_whitespace().take(40).collect();
    let short = short.join(" ");
    let index = BookText::new(vec![pages[0].clone(), short.clone(), pages[0].clone()]);
    let both = format!("{} {short}", pages[0]);
    let read: Vec<&str> = both.split_whitespace().collect();

    assert_eq!(pages_of(&index.page_of(&read)), [0, 2]);
    let found = index.page_near(&read, PageIndex::new(2));
    assert_eq!(one(found).page().get(), 2);
}
