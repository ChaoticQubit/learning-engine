use std::collections::BTreeMap;

use contract::{Label, LabelError};
use pinned::{pinned, read, refusal};

#[test]
fn a_label_is_a_plain_string() {
    let label = Label::new("time-spent-2").expect("a fair label");
    assert_eq!(label.as_str(), "time-spent-2");
    pinned(label, r#""time-spent-2""#);
}

#[test]
fn a_label_is_one_to_forty_long() {
    for fair in ["a".to_owned(), "a".repeat(40)] {
        assert_eq!(Label::new(&*fair).expect("fair").as_str(), fair);
    }
    for wrong in [String::new(), "a".repeat(41)] {
        assert_eq!(Label::new(&*wrong), Err(LabelError::Length));
        assert!(refusal::<Label>(&format!("\"{wrong}\"")).contains("1 to 40"));
    }
}

#[test]
fn a_label_holds_small_ascii_letters_digits_and_dashes_after_a_letter() {
    for wrong in [
        "1a",
        "-a",
        "Book",
        "a_b",
        "a b",
        "caf\u{e9}",
        "\u{e9}t\u{e9}",
    ] {
        assert_eq!(Label::new(wrong), Err(LabelError::Character), "{wrong}");
        assert!(refusal::<Label>(&format!("\"{wrong}\"")).contains("small letter"));
    }
}

#[test]
fn a_label_can_be_the_key_of_a_map() {
    let map: BTreeMap<Label, u8> = read(r#"{"b":2,"a":1}"#);
    let names: Vec<_> = map.keys().map(Label::as_str).collect();
    assert_eq!(names, ["a", "b"]);
    refusal::<BTreeMap<Label, u8>>(r#"{"A":1}"#);
}
