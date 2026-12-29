use ui::asking_line;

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
