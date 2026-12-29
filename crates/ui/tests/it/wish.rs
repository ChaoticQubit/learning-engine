use contract::QuestionKind::{Blank, Choice, Typed};
use contract::Wanted;
use ui::Wish;

#[test]
fn a_wish_starts_with_every_kind_and_three_questions() {
    let wanted = Wanted::new(vec![Typed, Blank, Choice], 3).unwrap();
    assert_eq!(Wish::default().wanted(), Ok(wanted));
}

#[test]
fn only_the_kinds_ticked_are_asked_for() {
    let wish = Wish {
        typed: false,
        blank: false,
        count: 5,
        ..Wish::default()
    };
    assert_eq!(wish.wanted(), Ok(Wanted::new(vec![Choice], 5).unwrap()));
}

#[test]
fn a_wish_without_a_kind_says_what_is_missing() {
    let wish = Wish {
        typed: false,
        blank: false,
        choice: false,
        count: 1,
    };
    assert_eq!(wish.wanted(), Err("Choose at least one kind."));
}
