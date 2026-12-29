use align::{BookText, Found};
use contract::PageIndex;

use crate::books::{Seeded, as_strs, book, reading};
use crate::{one, pages_of};

#[test]
fn a_reading_with_mistakes_is_found_on_its_page() {
    let pages = book(60);
    let index = BookText::new(pages.clone());
    for (percent, page) in [(0, 0), (2, 7), (5, 30), (10, 59), (10, 41)] {
        let read = reading(&pages[page], percent, page as u64);

        let found = one(index.page_of(&as_strs(&read)));

        assert_eq!(found.page().get(), page as u32, "{percent}% wrong");
        assert!(found.confidence() > 0.5, "{}", found.confidence());
    }
}

#[test]
fn the_edge_of_the_facing_page_and_handwriting_do_not_move_it() {
    let pages = book(40);
    let index = BookText::new(pages.clone());
    let mut read = reading(&pages[12], 5, 3);
    let edge: Vec<String> = pages[13]
        .lines()
        .map(|line| line.chars().take(8).collect())
        .collect();
    read.extend(edge);
    let at = read.len() / 2;
    read.splice(at..at, ["cf.".into(), "Locke!".into(), "??".into()]);

    assert_eq!(one(index.page_of(&as_strs(&read))).page().get(), 12);
}

#[test]
fn a_few_lines_of_a_page_are_enough() {
    let pages = book(60);
    let index = BookText::new(pages.clone());
    let lines: Vec<&str> = pages[23].lines().skip(9).take(4).collect();
    let read = reading(&lines.join("\n"), 5, 11);

    assert_eq!(one(index.page_of(&as_strs(&read))).page().get(), 23);
}

#[test]
fn a_reading_of_another_book_fits_none() {
    let index = BookText::new(book(30));
    let mut seeded = Seeded::new(99);
    let other: Vec<String> = (0..200)
        .map(|_| format!("zq{}vx", seeded.below(99999)))
        .collect();

    assert!(matches!(index.page_of(&as_strs(&other)), Found::NoneFits));
    assert!(matches!(index.page_of(&["the", "of"]), Found::NoneFits));
    assert!(matches!(index.page_of(&[]), Found::NoneFits));
    let near = index.page_near(&as_strs(&other), PageIndex::new(4));
    assert!(matches!(near, Found::NoneFits));
}

#[test]
fn a_book_without_pages_fits_none() {
    let index = BookText::new(Vec::new());

    let found = index.page_near(&["anything", "at", "all"], PageIndex::new(3));

    assert!(matches!(found, Found::NoneFits));
}

/// Twenty pages of which page 4 and page 15 say the same.
fn with_one_page_twice() -> (Vec<String>, BookText) {
    let mut pages = book(20);
    pages[15] = pages[4].clone();
    (pages.clone(), BookText::new(pages))
}

#[test]
fn pages_with_the_same_words_are_all_named() {
    let (pages, index) = with_one_page_twice();
    let read = reading(&pages[4], 2, 5);

    let found = index.page_of(&as_strs(&read));

    assert!(matches!(found, Found::Several(_)), "{found:?}");
    assert_eq!(pages_of(&found), [4, 15]);
}

/// The index cannot tell these pages apart, so none may go unseen.
#[test]
fn a_page_repeated_many_times_is_named_each_time() {
    let mut pages = book(20);
    let again = pages[7].clone();
    pages.extend(std::iter::repeat_n(again, 8));
    let read = reading(&pages[7], 2, 5);
    let found = BookText::new(pages).page_of(&as_strs(&read));
    assert_eq!(pages_of(&found), [7, 20, 21, 22, 23, 24, 25, 26, 27]);
}

#[test]
fn the_last_page_decides_only_between_pages_the_text_cannot_tell_apart() {
    let (pages, index) = with_one_page_twice();
    let twice = reading(&pages[4], 2, 5);
    let once = reading(&pages[9], 5, 5);

    let found = index.page_near(&as_strs(&twice), PageIndex::new(14));
    assert_eq!(one(found).page().get(), 15);

    let found = index.page_near(&as_strs(&once), PageIndex::new(17));
    assert_eq!(one(found).page().get(), 9);
    let found = index.page_near(&as_strs(&once), PageIndex::new(900));
    assert_eq!(one(found).page().get(), 9);
}

#[test]
fn a_rare_line_outweighs_what_every_page_says() {
    let shared = book(2)[0].clone();
    let mut pages: Vec<String> = (0..30).map(|_| shared.clone()).collect();
    let rare = "quixotic zephyrs vex the jovial blacksmith beyond measure";
    pages[22] = format!("{shared}\n{rare}");
    let index = BookText::new(pages);
    let mut read: Vec<&str> = shared.split_whitespace().take(40).collect();
    read.extend(rare.split_whitespace());

    assert_eq!(one(index.page_of(&read)).page().get(), 22);
}

#[test]
fn the_printed_page_number_is_no_proof() {
    let pages = book(40);
    let index = BookText::new(pages.clone());
    let read = pages[12].replace("PSYCHOLOGY 12", "PSYCHOLOGY 31");
    let read: Vec<&str> = read.split_whitespace().collect();

    assert_eq!(one(index.page_of(&read)).page().get(), 12);
}
