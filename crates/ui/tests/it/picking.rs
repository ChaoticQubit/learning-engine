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
fn a_finger_picks_only_after_it_has_rested() {
    let down = pressed(0.5, true);
    assert_eq!(range(down), None);
    let rested = down.held(&page());
    assert_eq!(range(rested), Some((4, 7)));
    assert!(rested.dragging());
    assert_eq!(range(rested.release(&page(), at(0.5))), Some((4, 7)));
}

#[test]
fn a_finger_that_moves_scrolls_and_picks_nothing() {
    let moved = pressed(0.2, true).over(&page(), at(0.5));
    assert!(!moved.dragging());
    assert_eq!(range(moved.held(&page())), None);
    assert_eq!(range(pressed(0.2, true).cancel().held(&page())), None);
    assert_eq!(
        range(pressed(0.2, true).over(&page(), at(0.21)).held(&page())),
        Some((0, 3))
    );
}

#[test]
fn a_tap_lets_the_words_go() {
    let chosen = pressed(0.2, true).held(&page()).release(&page(), at(0.2));
    let tapped = chosen
        .press(&page(), at(0.8), true)
        .release(&page(), at(0.81));
    assert_eq!(range(tapped), None);
    let scrolled = chosen.press(&page(), at(0.8), true).over(&page(), at(0.3));
    assert_eq!(range(scrolled.cancel()), Some((0, 3)));
}

#[test]
fn a_finger_drags_on_from_where_it_rested() {
    let chosen = pressed(0.2, true).held(&page());
    let dragged = chosen.over(&page(), at(0.8));
    assert_eq!(range(dragged), Some((0, 11)));
}

#[test]
fn a_finger_on_chosen_words_scrolls_as_anywhere_else() {
    let chosen = pressed(0.2, true).held(&page()).release(&page(), at(0.2));
    let down = chosen.press(&page(), at(0.2), true);
    assert!(!down.dragging());
    assert_eq!(range(down.over(&page(), at(0.8)).cancel()), Some((0, 3)));
    assert_eq!(range(down.release(&page(), at(0.2))), None);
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

#[test]
fn the_keyboard_can_start_at_any_word_of_the_page() {
    assert_eq!(range(Picking::at(&page(), 1)), Some((4, 7)));
    assert_eq!(Picking::at(&page(), 9).selection(), None);
}
