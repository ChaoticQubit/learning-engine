use contract::{Code, ErrorBody};
use ui::{BackendError, key_in, refusal};

#[test]
fn the_key_is_taken_from_the_address_that_opens_the_screens() {
    assert_eq!(key_in("#key=09afAF"), Some("09afAF"));
}

#[test]
fn an_address_of_a_screen_holds_no_key() {
    let none = [
        "", "#", "#/", "#/books", "#key=", "#key=a b", "#/key=ab", "key=ab",
    ];
    for hash in none {
        assert_eq!(key_in(hash), None, "{hash:?}");
    }
}

#[test]
fn a_window_without_the_right_key_is_told_what_to_do() {
    let said = refusal(&BackendError::Answered(ErrorBody {
        code: Code::NotAllowed,
        message: "you may not use this app".to_owned(),
    }));
    assert!(said.contains("Start the app again"), "{said}");
    assert!(said.contains("the window it opened"), "{said}");
}
