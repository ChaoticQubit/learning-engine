use capture::{Stretch, Weakness};

use crate::draw::{NEARLY_BLANK, View};
use crate::film::{Film, spans};

fn marks(found: &[Stretch]) -> Vec<Option<Weakness>> {
    found.iter().map(|stretch| stretch.weakness).collect()
}

/// The camera jumps to and fro, a different way in each frame.
fn shaken(step: i32) -> View {
    View {
        shift: (if step % 2 == 0 { 30 } else { -30 }, 0),
        blur: 2,
        ..View::PLAIN
    }
}

/// A film of one page, a disturbance, and then a page lying where `view` says.
fn disturbed(frames: i32, view: impl Fn(i32) -> View, then: u32, after: View) -> Film {
    let mut film = Film::new();
    film.still(1, 10);
    film.shown(1, frames, view);
    film.shown(then, 10, |_| after);
    film
}

#[test]
fn a_short_shake_over_the_same_page_does_not_make_two_pages() {
    let moved = View {
        shift: (16, 10),
        ..View::PLAIN
    };

    let found = disturbed(5, shaken, 1, moved).stretches();

    assert_eq!(spans(&found), [(0, 24)]);
}

#[test]
fn a_hand_that_passes_over_the_page_does_not_make_two_pages() {
    let passing = |step| View {
        hand: Some(270 - step * 40),
        ..View::PLAIN
    };

    let found = disturbed(8, passing, 1, View::PLAIN).stretches();

    assert_eq!(found.len(), 1, "{:?}", spans(&found));
}

#[test]
fn another_page_after_a_shake_is_not_joined_to_the_one_before() {
    let found = disturbed(5, shaken, 2, View::PLAIN).stretches();

    assert_eq!(spans(&found), [(0, 9), (15, 24)]);
    assert_eq!(marks(&found), [None, None]);
}

#[test]
fn a_long_time_without_rest_is_given_as_never_still() {
    let found = disturbed(30, shaken, 2, View::PLAIN).stretches();

    let never = Some(Weakness::NeverStill);
    assert_eq!(marks(&found), [None, never, None]);
}

#[test]
fn a_page_that_lies_still_for_too_short_a_time_is_given_as_weak() {
    let mut film = Film::new();
    film.still(1, 10);
    film.turn(1, 2);
    film.still(2, 3);
    film.turn(2, 3);
    film.still(3, 10);

    let found = film.stretches();

    let short = Some(Weakness::TooShort);
    assert_eq!(marks(&found), [None, short, None]);
}

#[test]
fn a_blurred_page_is_given_as_weak() {
    let mut film = Film::new();
    film.still(1, 10);
    film.turn(1, 2);
    film.shown(2, 10, |_| View {
        blur: 3,
        ..View::PLAIN
    });
    film.turn(2, 3);
    film.still(3, 10);

    let found = film.stretches();

    let blurred = Some(Weakness::Blurred);
    assert_eq!(marks(&found), [None, blurred, None]);
}

#[test]
fn a_video_of_one_frame_gives_one_weak_stretch() {
    let mut film = Film::new();
    film.still(1, 1);

    let found = film.stretches();

    assert_eq!(marks(&found), [Some(Weakness::NeverStill)]);
    assert_eq!(found[0].moments.len(), 1);
}

#[test]
fn a_table_around_the_book_does_not_join_a_page_to_a_nearly_blank_one() {
    let on_table = View {
        table: true,
        ..View::PLAIN
    };
    let mut film = Film::new();
    film.shown(1, 10, |_| on_table);
    film.shown(NEARLY_BLANK, 10, |_| on_table);

    assert_eq!(spans(&film.stretches()), [(0, 9), (10, 19)]);
}
