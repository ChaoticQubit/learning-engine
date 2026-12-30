use ui::{asking_line, done_line};

#[test]
fn wick_has_a_line_of_his_own_for_the_last_question() {
    assert_eq!(asking_line(2, 3), "Last one. Then we both lie down.");
    assert_eq!(asking_line(0, 1), "Take your time. I have grass.");
}

#[test]
fn wick_does_not_say_the_same_twice_in_a_row() {
    for at in 0..18 {
        assert_ne!(asking_line(at, 20), asking_line(at + 1, 20));
    }
}

#[test]
fn wick_counts_the_lamps_at_the_end_of_a_round() {
    assert_eq!(done_line(3, 3), "All of them. I am going to lie down now.");
    assert_eq!(done_line(2, 5), "Two lit. The rest we get next time.");
    assert_eq!(done_line(1, 5), "One lit. The rest we get next time.");
    assert_eq!(
        done_line(0, 5),
        "Dark, all of it. It happens to good goats."
    );
    assert_eq!(done_line(14, 20), "14 lit. The rest we get next time.");
    assert_eq!(done_line(0, 0), "Nothing to walk just now.");
}
