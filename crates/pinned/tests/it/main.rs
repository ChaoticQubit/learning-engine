use pinned::{A, B, C, D, pinned, refusal, uuid};

#[test]
fn a_value_and_its_exact_text_pass() {
    pinned(7_u32, "7");
}

#[test]
#[should_panic(expected = "left == right")]
fn other_text_for_the_value_fails() {
    pinned(7_u32, " 7");
}

#[test]
fn a_refusal_is_the_message_of_the_parser() {
    assert!(refusal::<u32>("-1").contains("-1"));
}

#[test]
#[should_panic(expected = "must be refused")]
fn accepted_text_is_no_refusal() {
    refusal::<u32>("1");
}

#[test]
fn the_fixed_ids_end_in_their_own_letter() {
    for (text, last) in [(A, 0xa), (B, 0xb), (C, 0xc), (D, 0xd)] {
        assert_eq!(uuid(text).as_u128(), last);
    }
}
