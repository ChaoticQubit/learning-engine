use ui::promised;

#[test]
fn a_button_promises_no_more_than_one_round_gives() {
    assert_eq!(promised(0), 0);
    assert_eq!(promised(9), 9);
    assert_eq!(promised(500), 200);
}
