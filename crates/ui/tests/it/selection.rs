use contract::{CharRange, PageView, PageWord, Rect};
use ui::{Point, Selection, Step};

fn word(start: u32, end: u32, left: f64, top: f64) -> PageWord {
    PageWord {
        range: CharRange::new(start, end).expect("a range"),
        place: Rect::new(left, top, left + 0.2, top + 0.02).expect("a place"),
    }
}

/// Two lines: `Über die` and `große Stadt.`, counted in characters.
fn page() -> PageView {
    PageView {
        text: "\u{dc}ber die\ngro\u{df}e Stadt.".to_owned(),
        words: vec![
            word(0, 4, 0.1, 0.10),
            word(5, 8, 0.4, 0.10),
            word(9, 14, 0.1, 0.14),
            word(15, 21, 0.4, 0.14),
        ],
    }
}

fn at(x: f64, y: f64) -> Point {
    Point { x, y }
}

fn range(selection: Option<Selection>) -> Option<(u32, u32)> {
    let range = selection?.range(&page())?;
    Some((range.start(), range.end()))
}

fn drag(from: Point, to: Point) -> Option<(u32, u32)> {
    range(Selection::drag(&page(), from, to))
}

#[test]
fn a_drag_covers_the_words_between_in_reading_order() {
    let (die, grosse) = (at(0.5, 0.11), at(0.2, 0.15));
    assert_eq!(drag(die, grosse), Some((5, 14)));
    assert_eq!(drag(grosse, die), Some((5, 14)));
    assert_eq!(drag(die, die), Some((5, 8)));
    let chosen = Selection::drag(&page(), die, grosse).expect("words");
    let inside: Vec<bool> = (0..4).map(|index| chosen.contains(index)).collect();
    assert_eq!(inside, [false, true, true, false]);
}

#[test]
fn a_point_between_words_takes_the_nearest_of_its_line() {
    assert_eq!(drag(at(0.32, 0.11), at(0.95, 0.11)), Some((0, 8)));
    assert_eq!(drag(at(0.02, 0.15), at(0.99, 0.15)), Some((9, 21)));
    assert_eq!(drag(at(0.2, 0.125), at(0.5, 0.11)), Some((0, 8)));
    assert_eq!(drag(at(0.5, 0.11), at(0.5, 0.9)), Some((5, 21)));
}

/// One line set as ink boxes are: a low word, a tall one, then a second line.
fn uneven() -> PageView {
    let ink = |start, left, top, bottom| PageWord {
        range: CharRange::new(start, start + 3).expect("a range"),
        place: Rect::new(left, top, left + 0.2, bottom).expect("a place"),
    };
    PageView {
        text: "one Big two".to_owned(),
        words: vec![
            ink(0, 0.1, 0.100, 0.120),
            ink(4, 0.4, 0.095, 0.125),
            ink(8, 0.1, 0.150, 0.170),
        ],
    }
}

#[test]
fn the_line_is_chosen_before_the_word_across_it() {
    let page = uneven();
    let taken = |from, to| {
        let range = Selection::drag(&page, from, to)?.range(&page)?;
        Some((range.start(), range.end()))
    };
    for over_the_ink in [0.097, 0.124] {
        let there = at(0.2, over_the_ink);
        assert_eq!(taken(there, there), Some((0, 3)), "{over_the_ink}");
    }
    let under = at(0.2, 0.134);
    assert_eq!(taken(under, under), None);
    assert_eq!(taken(under, at(0.5, 0.11)), Some((0, 7)));
    assert_eq!(taken(at(0.5, 0.11), at(0.2, 0.142)), Some((4, 11)));
}

/// Rows set so close that the ink of one reaches into the next.
#[test]
fn rows_that_touch_stay_apart() {
    let ink = |start, left, top| PageWord {
        range: CharRange::new(start, start + 3).expect("a range"),
        place: Rect::new(left, top, left + 0.2, top + 0.025).expect("a place"),
    };
    let page = PageView {
        text: "one two six ten end".to_owned(),
        words: vec![
            ink(0, 0.1, 0.10),
            ink(4, 0.4, 0.10),
            ink(8, 0.1, 0.12),
            ink(12, 0.2, 0.14),
            ink(16, 0.5, 0.14),
        ],
    };
    let tapped = |x, y| {
        Some(
            Selection::drag(&page, at(x, y), at(x, y))?
                .range(&page)?
                .start(),
        )
    };
    assert_eq!(tapped(0.5, 0.11), Some(4));
    assert_eq!(tapped(0.15, 0.135), Some(8));
    assert_eq!(tapped(0.25, 0.155), Some(12));
}

#[test]
fn a_tap_beside_the_text_takes_nothing() {
    assert_eq!(drag(at(0.8, 0.5), at(0.8, 0.5)), None);
    assert_eq!(drag(at(0.8, 0.5), at(0.81, 0.51)), None);
}

#[test]
fn a_page_without_words_has_no_selection() {
    let empty = PageView {
        text: String::new(),
        words: Vec::new(),
    };
    assert_eq!(Selection::drag(&empty, at(0.1, 0.1), at(0.9, 0.9)), None);
    assert_eq!(Selection::word(&empty, 0), None);
}

#[test]
fn the_keyboard_moves_grows_and_shrinks_by_one_word() {
    let page = page();
    let first = Selection::word(&page, 0).expect("a word");
    let after = |steps: &[Step]| {
        let moved = steps.iter().fold(first, |now, step| now.step(&page, *step));
        range(Some(moved))
    };
    assert_eq!(after(&[Step::Next]), Some((5, 8)));
    assert_eq!(after(&[Step::Previous]), Some((0, 4)));
    assert_eq!(after(&[Step::Longer, Step::Longer]), Some((0, 14)));
    assert_eq!(after(&[Step::Longer, Step::Shorter]), Some((0, 4)));
    assert_eq!(after(&[Step::Shorter]), Some((0, 4)));
    assert_eq!(after(&[Step::Longer, Step::Next]), Some((9, 14)));
    assert_eq!(after(&[Step::Next; 9]), Some((15, 21)));
    assert_eq!(after(&[Step::Longer; 9]), Some((0, 21)));
}

#[test]
fn a_selection_of_another_page_gives_no_range() {
    let last = Selection::word(&page(), 3).expect("a word");
    let mut shorter = page();
    shorter.words.truncate(2);
    assert_eq!(last.range(&shorter), None);
}
