use capture::Stretch;

use crate::draw::View;
use crate::film::{Film, STEP, spans};

#[test]
fn a_page_of_text_that_lies_still_is_one_stretch() {
    let mut film = Film::new();
    film.still(1, 12);

    let found = film.stretches();

    assert_eq!(spans(&found), [(0, 11)]);
}

#[test]
fn a_turn_between_two_pages_that_look_alike_makes_two_stretches() {
    let mut film = Film::new();
    film.still(1, 10);
    film.turn(1, 2);
    film.still(2, 10);

    let found = film.stretches();

    assert_eq!(found.len(), 2, "{:?}", spans(&found));
}

#[test]
fn pages_that_look_alike_are_told_apart_without_any_movement() {
    let mut film = Film::new();
    film.still(3, 10);
    film.still(4, 10);

    assert_eq!(spans(&film.stretches()), [(0, 9), (10, 19)]);
}

#[test]
fn a_next_page_that_is_uncovered_slowly_is_not_taken_for_the_first() {
    let mut film = Film::new();
    film.still(1, 10);
    film.shown(1, 12, |step| View {
        turned: Some((2, 270 - (step + 1) * 25)),
        ..View::PLAIN
    });
    film.still(2, 10);

    let found = film.stretches();

    assert!(found.len() >= 2, "{:?}", spans(&found));
    assert!(found.last().unwrap().from >= STEP * 12);
}

#[test]
fn a_slow_drift_of_the_hand_is_no_turn() {
    let mut film = Film::new();
    film.shown(1, 40, |step| View {
        shift: (step / 2 - 10, step / 4 - 5),
        ..View::PLAIN
    });

    assert_eq!(spans(&film.stretches()), [(0, 39)]);
}

#[test]
fn noise_and_a_slow_change_of_light_are_no_turn() {
    let mut film = Film::new();
    film.shown(1, 30, |step| View {
        noise: 12,
        light: step * 2 - 30,
        ..View::PLAIN
    });

    assert_eq!(spans(&film.stretches()), [(0, 29)]);
}

#[test]
fn a_page_uncovered_in_small_steps_is_not_joined_back_to_the_first() {
    let mut film = Film::new();
    film.still(1, 10);
    film.shown(1, 45, |step| View {
        turned: Some((2, 270 - (step + 1) * 6)),
        bare: true,
        ..View::PLAIN
    });
    film.still(2, 10);

    let found = film.stretches();

    let both = |stretch: &Stretch| stretch.from < STEP * 10 && stretch.to >= STEP * 55;
    assert!(!found.iter().any(both), "{:?}", spans(&found));
}

#[test]
fn a_page_that_drifts_far_in_one_direction_loses_no_time() {
    let mut film = Film::new();
    film.shown(1, 120, |step| View {
        shift: (step / 2, 0),
        ..View::PLAIN
    });

    let found = spans(&film.stretches());

    assert_eq!(found.first().map(|span| span.0), Some(0));
    assert_eq!(found.last().map(|span| span.1), Some(119));
    assert!(
        found.windows(2).all(|two| two[1].0 == two[0].1 + 1),
        "{found:?}"
    );
}
