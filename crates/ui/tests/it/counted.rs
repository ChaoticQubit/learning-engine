use ui::counted;

#[test]
fn a_row_says_how_many_questions_and_how_many_are_due() {
    assert_eq!(counted(0, 0), "No questions");
    assert_eq!(counted(1, 0), "1 question");
    assert_eq!(counted(10, 2), "10 questions, 2 due");
}
