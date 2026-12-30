use figure_labels::{Refusal, agreed};

use crate::made::frame;

#[test]
fn a_place_that_two_readings_give_covers_what_either_covers() {
    let one = [Ok(frame([10.0, 10.0, 50.0, 20.0]))];
    let other = [Ok(frame([12.0, 9.0, 52.0, 19.0]))];
    let both = [Ok(frame([10.0, 9.0, 52.0, 20.0]))];
    assert_eq!(agreed(&one, &other), both);
}

#[test]
fn a_label_that_one_reading_refuses_is_refused() {
    let placed = Ok(frame([10.0, 10.0, 50.0, 20.0]));
    let refused = Err(Refusal::MoreThanOnce);
    let one = [placed, refused];
    let other = [refused, placed];
    assert_eq!(agreed(&one, &other), [refused; 2]);
}

#[test]
fn two_places_apart_are_two_copies() {
    let one = [Ok(frame([10.0, 10.0, 50.0, 20.0]))];
    let other = [Ok(frame([10.0, 40.0, 50.0, 50.0]))];
    assert_eq!(agreed(&one, &other), [Err(Refusal::MoreThanOnce)]);
}
