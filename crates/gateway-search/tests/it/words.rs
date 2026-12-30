use gateway_search::{spaced, words};

#[test]
fn words_are_cut_at_space_and_punctuation() {
    let text = "Don't stop: (NEAR*) \"cells\" [x]-y, cells। café。“ATP”\0end";
    let found = [
        "Don", "t", "stop", "NEAR", "cells", "x", "y", "café", "ATP", "end",
    ];
    assert_eq!(words(text), found);
}

#[test]
fn a_word_is_taken_once_whatever_its_capitals() {
    assert_eq!(words("Cell cell CELL"), ["Cell"]);
}

#[test]
fn marks_and_joiners_stay_inside_a_word() {
    let text = "প্রক্রিয়ায় ক্\u{200d}ষ";
    assert_eq!(words(text), ["প্রক্রিয়ায়", "ক্\u{200d}ষ"]);
}

#[test]
fn a_script_without_spaces_is_searched_in_pairs() {
    assert_eq!(
        words("光合作用 iPhone手机"),
        ["光合", "合作", "作用", "iPhone", "手机"]
    );
    assert_eq!(words("光"), ["光"]);
    assert_eq!(spaced("iPhone手机"), "iPhone 手  机 ");
}

#[test]
fn a_text_without_a_word_has_none() {
    for text in ["", "  ", "*-()\"\"", "。，"] {
        assert!(words(text).is_empty(), "{text}");
    }
}
