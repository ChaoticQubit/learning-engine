use contract::{CharRange, PageView, PageWord, Rect};
use ui::{Picking, Point, Step, text_scroll};

fn word(start: u32, end: u32, left: f64) -> PageWord {
    PageWord {
        range: CharRange::new(start, end).expect("a range"),
        place: Rect::new(left, 0.1, left + 0.2, 0.12).expect("a place"),
    }
}

/// One line: `one two ten`.
fn page() -> PageView {
    PageView {
        text: "one two ten".to_owned(),
        words: vec![word(0, 3, 0.1), word(4, 7, 0.4), word(8, 11, 0.7)],
    }
}

fn empty() -> PageView {
    PageView {
        text: String::new(),
        words: Vec::new(),
    }
}

fn at(x: f64) -> Point {
    Point { x, y: 0.11 }
}

fn range(picking: Picking) -> Option<(u32, u32)> {
    let range = picking.selection()?.range(&page())?;
    Some((range.start(), range.end()))
}

fn pressed(x: f64, touch: bool) -> Picking {
    Picking::default().press(&page(), at(x), touch)
}

#[test]
fn a_mouse_drag_takes_the_words_and_settles_on_release() {
    let dragging = pressed(0.2, false).over(&page(), at(0.5));
    assert_eq!(range(dragging), Some((0, 7)));
    assert_eq!(dragging.settled(), None);

    let done = dragging.release(&page(), at(0.8));
    assert_eq!(range(done), Some((0, 11)));
    assert_eq!(done.settled(), done.selection());
    assert_eq!(done.over(&page(), at(0.2)), done);
}

#[test]
fn a_tap_takes_one_word_and_a_scroll_takes_none() {
    let tapping = pressed(0.5, true);
    assert_eq!(range(tapping), None);
    assert_eq!(range(tapping.release(&page(), at(0.51))), Some((4, 7)));
    assert_eq!(range(tapping.cancel()), None);
    assert_eq!(range(tapping.release(&page(), at(0.9))), None);
}

#[test]
fn a_finger_that_drags_from_the_chosen_word_takes_more() {
    let chosen = pressed(0.2, true).release(&page(), at(0.2));
    let dragged = chosen.press(&page(), at(0.2), true).over(&page(), at(0.8));
    assert_eq!(range(dragged), Some((0, 11)));
    assert_eq!(range(dragged.release(&page(), at(0.8))), Some((0, 11)));
}

#[test]
fn the_keyboard_starts_at_the_first_word_and_steps_from_there() {
    let first = Picking::default().step(&page(), Step::Next);
    assert_eq!(range(first), Some((0, 3)));
    assert_eq!(range(first.step(&page(), Step::Longer)), Some((0, 7)));
    assert_eq!(range(first.step(&page(), Step::Next)), Some((4, 7)));
}

#[test]
fn a_page_without_words_has_nothing_to_take() {
    let picking = Picking::default().step(&empty(), Step::Next);
    assert_eq!(picking.selection(), None);
}

#[test]
fn a_wide_page_is_scrolled_to_where_its_text_starts() {
    assert!((text_scroll(&page(), 1000.0) - 92.0).abs() < 1e-9);
    assert!(text_scroll(&empty(), 1000.0).abs() < 1e-9);
    assert!(text_scroll(&page(), 50.0).abs() < 1e-9);
}

#[test]
fn a_few_words_in_the_margin_do_not_decide_where_the_text_starts() {
    let mut words = vec![word(0, 3, 0.02)];
    words.extend((0..39).map(|_| word(4, 7, 0.3)));
    let view = PageView {
        text: String::new(),
        words,
    };
    assert!((text_scroll(&view, 1000.0) - 292.0).abs() < 1e-9);
}
