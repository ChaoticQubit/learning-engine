use contract::{CharRange, PageIndex, PageView, PageWord, Quote, Rect};
use feature_library::{LibraryError, passage, quote};

/// One word: its characters in the text, then its left and top in hundredths.
/// Every word is 10 wide and 4 high.
type Placed = (u32, u32, u32, u32);

fn rect(left: u32, top: u32, right: u32, bottom: u32) -> Rect {
    let [left, top, right, bottom] = [left, top, right, bottom].map(|edge| f64::from(edge) / 100.0);
    Rect::new(left, top, right, bottom).expect("on the page")
}

fn range(start: u32, end: u32) -> CharRange {
    CharRange::new(start, end).expect("not empty")
}

fn view(text: &str, words: &[Placed]) -> PageView {
    let words = words.iter().map(|&(start, end, left, top)| PageWord {
        range: range(start, end),
        place: rect(left, top, left + 10, top + 4),
    });
    PageView {
        text: text.to_owned(),
        words: words.collect(),
    }
}

fn pick(view: &PageView, start: u32, end: u32) -> Result<Quote, LibraryError> {
    quote(PageIndex::new(3), view, range(start, end))
}

fn three_lines() -> PageView {
    view(
        "one two\nthree four\nfive six",
        &[
            (0, 3, 10, 10),
            (4, 7, 22, 10),
            (8, 13, 10, 20),
            (14, 18, 22, 20),
            (19, 23, 10, 30),
            (24, 27, 22, 30),
        ],
    )
}

#[test]
fn quotes_words_of_one_line() {
    let quoted = pick(&three_lines(), 0, 7).unwrap();
    let expected = Quote {
        text: "one two".to_owned(),
        page: PageIndex::new(3),
        range: range(0, 7),
        boxes: vec![rect(10, 10, 32, 14)],
    };
    assert_eq!(quoted, expected);
}

#[test]
fn gives_one_box_for_each_line() {
    let quoted = pick(&three_lines(), 4, 23).unwrap();
    assert_eq!(quoted.text, "two\nthree four\nfive");
    let boxes = [
        rect(22, 10, 32, 14),
        rect(10, 20, 32, 24),
        rect(10, 30, 20, 34),
    ];
    assert_eq!(quoted.boxes, boxes);
}

#[test]
fn widens_half_words_at_both_ends() {
    let quoted = pick(&three_lines(), 2, 9).unwrap();
    assert_eq!(
        (quoted.range, quoted.text.as_str()),
        (range(0, 13), "one two\nthree")
    );
}

#[test]
fn starts_a_new_box_in_the_next_column() {
    let view = view(
        "left foot right top",
        &[
            (0, 4, 10, 80),
            (5, 9, 22, 80),
            (10, 15, 60, 10),
            (16, 19, 72, 10),
        ],
    );
    let quoted = pick(&view, 0, 19).unwrap();
    assert_eq!(quoted.boxes, [rect(10, 80, 32, 84), rect(60, 10, 82, 14)]);
}

#[test]
fn does_not_join_a_word_that_is_to_the_left() {
    let view = view("to do", &[(0, 2, 50, 10), (3, 5, 10, 10)]);
    let boxes = pick(&view, 0, 5).unwrap().boxes;
    assert_eq!(boxes, [rect(50, 10, 60, 14), rect(10, 10, 20, 14)]);
}

#[test]
fn joins_words_that_overlap_by_half_of_the_lower_one() {
    for (top, lines) in [(12, 1), (13, 2)] {
        let view = view("up down", &[(0, 2, 10, 10), (3, 7, 22, top)]);
        assert_eq!(pick(&view, 0, 7).unwrap().boxes.len(), lines, "top {top}");
    }
    let mut small = view("H 2", &[(0, 1, 10, 10), (2, 3, 22, 13)]);
    small.words[1].place = rect(22, 13, 26, 15);
    let boxes = pick(&small, 0, 3).unwrap().boxes;
    assert_eq!(boxes, [rect(10, 10, 26, 15)]);
}

#[test]
fn counts_characters_not_bytes() {
    let view = view(
        "naïve café 漢字 🧬x",
        &[
            (0, 5, 10, 10),
            (6, 10, 22, 10),
            (11, 13, 34, 10),
            (14, 16, 46, 10),
        ],
    );
    let quoted = pick(&view, 8, 12).unwrap();
    assert_eq!(
        (quoted.range, quoted.text.as_str()),
        (range(6, 13), "café 漢字")
    );
    assert_eq!(pick(&view, 15, 16).unwrap().text, "🧬x");
}

#[test]
fn refuses_a_range_without_a_word() {
    for (start, end) in [(3, 4), (7, 8), (27, 40)] {
        let refused = pick(&three_lines(), start, end);
        assert_eq!(refused, Err(LibraryError::NoWords), "{start} to {end}");
    }
}

#[test]
fn takes_2000_characters_and_no_more() {
    for (length, expected) in [
        (2000, Ok(2000)),
        (2001, Err(LibraryError::PassageTooLong(2000))),
    ] {
        let quoted = pick(&one_word(length), 0, 1).map(|quote| quote.text.chars().count());
        assert_eq!(quoted, expected, "{length} characters");
    }
}

#[test]
fn a_passage_to_ask_about_may_be_a_whole_dense_page() {
    for (length, expected) in [
        (2001, Ok(2001)),
        (12_000, Ok(12_000)),
        (12_001, Err(LibraryError::PassageTooLong(12_000))),
    ] {
        let asked = passage(PageIndex::new(3), &one_word(length), range(0, 1));
        let asked = asked.map(|passage| passage.text.chars().count());
        assert_eq!(asked, expected, "{length} characters");
    }
    let message = LibraryError::PassageTooLong(12_000).to_string();
    assert_eq!(message, "the passage is over 12000 characters");
}

fn one_word(length: usize) -> PageView {
    view(&"é".repeat(length), &[(0, length as u32, 10, 10)])
}
