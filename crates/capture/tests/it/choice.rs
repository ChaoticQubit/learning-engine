use std::time::Duration;

use capture::{Sighting, choose_frames};

fn seen(second: u64, matched: u32, sharpness: f64) -> Sighting {
    Sighting {
        at: Duration::from_secs(second),
        matched,
        sharpness,
    }
}

#[test]
fn of_those_with_nearly_the_most_words_the_sharpest_come_first() {
    let all = [
        seen(1, 100, 10.0),
        seen(2, 96, 30.0),
        seen(3, 98, 20.0),
        seen(4, 95, 90.0),
    ];

    let choice = choose_frames(&all);

    assert_eq!(choice.frames, [1, 2, 0]);
    assert_eq!(choice.good, 3);
}

#[test]
fn the_others_follow_by_matched_words_and_then_sharpness() {
    let all = [
        seen(1, 50, 90.0),
        seen(2, 100, 10.0),
        seen(3, 80, 20.0),
        seen(4, 80, 30.0),
    ];

    let choice = choose_frames(&all);

    assert_eq!(choice.frames, [1, 3, 2]);
    assert_eq!(choice.good, 1);
}

#[test]
fn of_two_alike_the_earlier_one_comes_first_however_they_were_listed() {
    let all = [seen(9, 100, 5.0), seen(2, 100, 5.0)];

    assert_eq!(choose_frames(&all).frames, [1, 0]);
}

#[test]
fn a_moment_with_no_word_of_the_page_is_never_chosen() {
    let all = [seen(1, 0, 50.0), seen(2, 3, 5.0)];

    let choice = choose_frames(&all);

    assert_eq!(choice.frames, [1]);
    assert_eq!(choice.good, 1);
    assert_eq!(choose_frames(&all[..1]).frames, Vec::<usize>::new());
    assert_eq!(choose_frames(&[]).good, 0);
}

#[test]
fn more_matched_words_than_a_page_can_hold_do_not_overflow() {
    let all = [seen(1, u32::MAX, 1.0), seen(2, u32::MAX - 1, 2.0)];

    assert_eq!(choose_frames(&all).frames, [1, 0]);
}
