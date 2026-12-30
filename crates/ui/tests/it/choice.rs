use ui::{Choice, Outline, Tick};

use crate::shelf_of::section;

const BOOK: contract::BookId = contract::BookId::from_bytes([7; 16]);

/// Chapter 0 holds sections 1 and 2 and a question of its own; 3 is beside it.
fn outline() -> Outline {
    Outline::new(vec![
        section(0, 0, 6),
        section(1, 1, 3),
        section(2, 1, 2),
        section(3, 0, 4),
    ])
}

fn chosen(choice: &Choice) -> Vec<Option<u32>> {
    let scope = choice.scope();
    scope.0.iter().map(|chosen| chosen.section).collect()
}

fn ticked(sections: &[usize]) -> Choice {
    let mut choice = Choice::default();
    for &at in sections {
        choice.toggle(BOOK, &outline(), at);
    }
    choice
}

#[test]
fn ticking_a_chapter_ticks_what_is_below_and_sends_it_as_one_entry() {
    let choice = ticked(&[1, 0]);

    assert_eq!(chosen(&choice), [Some(0)]);
    for at in [0, 1, 2] {
        assert_eq!(choice.tick(BOOK, &outline(), at), Tick::On, "{at}");
    }
    assert_eq!(choice.tick(BOOK, &outline(), 3), Tick::Off);
    assert_eq!(choice.book_tick(BOOK), Tick::Partly);
}

#[test]
fn every_section_below_a_chapter_is_still_not_the_chapter() {
    let choice = ticked(&[1, 2]);

    assert_eq!(chosen(&choice), [Some(1), Some(2)]);
    assert_eq!(choice.tick(BOOK, &outline(), 0), Tick::Partly);
}

#[test]
fn unticking_a_section_of_a_ticked_chapter_keeps_the_others() {
    let choice = ticked(&[0, 1]);

    assert_eq!(chosen(&choice), [Some(2)]);
    assert_eq!(choice.tick(BOOK, &outline(), 0), Tick::Partly);
}

#[test]
fn a_book_that_lost_its_questions_can_still_be_let_go() {
    let other = contract::BookId::from_bytes([8; 16]);
    let mut choice = ticked(&[1, 3]);
    choice.toggle_book(other, "Units");

    choice.untick_book(BOOK);
    assert_eq!(choice.books(), [other]);

    choice.untick_book(BOOK);
    assert_eq!(choice.books(), [other]);
}

#[test]
fn a_section_that_lost_its_questions_can_be_let_go_but_not_ticked() {
    let empty = Outline::new(vec![section(0, 0, 6), section(1, 1, 0)]);
    let mut choice = ticked(&[1]);

    choice.toggle(BOOK, &empty, 1);
    assert!(choice.is_empty());

    choice.toggle(BOOK, &empty, 1);
    assert!(choice.is_empty());
}

#[test]
fn unticking_inside_a_ticked_book_keeps_the_other_chapters() {
    let mut choice = Choice::default();
    choice.toggle_book(BOOK, "The SI");
    assert_eq!(chosen(&choice), [None]);
    assert_eq!(choice.tick(BOOK, &outline(), 2), Tick::On);

    choice.toggle(BOOK, &outline(), 2);

    assert_eq!(chosen(&choice), [Some(1), Some(3)]);
}

#[test]
fn ticking_twice_takes_the_tick_away() {
    assert_eq!(ticked(&[3, 3]), Choice::default());
}

#[test]
fn a_section_without_questions_cannot_be_ticked() {
    let outline = Outline::new(vec![section(0, 0, 0)]);
    let mut choice = Choice::default();

    choice.toggle(BOOK, &outline, 0);

    assert!(choice.scope().0.is_empty());
}

#[test]
fn the_choice_says_what_it_holds() {
    let mut choice = Choice::default();
    assert_eq!(choice.words(), "");
    choice.toggle(BOOK, &outline(), 1);
    assert_eq!(choice.words(), "S1");
    choice.toggle(BOOK, &outline(), 2);
    assert_eq!(choice.words(), "S1 and S2");
    choice.toggle(BOOK, &outline(), 3);
    assert_eq!(choice.words(), "S1 and 2 more");
}

#[test]
fn a_whole_book_goes_by_its_title() {
    let mut choice = Choice::default();

    choice.toggle_book(BOOK, "The SI");

    assert_eq!(choice.words(), "The SI");
    assert_eq!(choice.books(), [BOOK]);
}

#[test]
fn a_choice_survives_being_kept() {
    let choice = ticked(&[1, 3]);

    let kept = choice.kept();

    assert_eq!(Choice::read(&kept), choice);
    assert_eq!(Choice::read("not a choice"), Choice::default());
}

#[test]
fn a_book_ticked_in_between_does_not_name_the_first_one_twice() {
    let other = contract::BookId::from_bytes([8; 16]);
    let mut choice = ticked(&[1]);
    choice.toggle(other, &outline(), 3);
    choice.toggle(BOOK, &outline(), 3);

    assert_eq!(choice.books(), [BOOK, other]);
}

#[test]
fn the_marks_of_a_book_are_a_choice_of_their_own() {
    let choice = Choice::of_marks(BOOK, "Habit");

    let scope = choice.scope();
    assert_eq!(scope.0.len(), 1);
    assert!(scope.0[0].marked && scope.0[0].book == BOOK);
    assert_eq!(scope.0[0].section, None);
    assert_eq!(choice.words(), "Habit");
    assert_eq!(Choice::read(&choice.kept()), choice);
}
