use ui::{PageKey, Step, page_key};

#[test]
fn arrows_move_by_a_word_and_with_shift_change_the_length() {
    for (key, shift, step) in [
        ("ArrowRight", false, Step::Next),
        ("ArrowLeft", false, Step::Previous),
        ("ArrowRight", true, Step::Longer),
        ("ArrowLeft", true, Step::Shorter),
    ] {
        assert_eq!(page_key(key, shift), Some(PageKey::Word(step)), "{key}");
    }
}

#[test]
fn escape_lets_go_and_the_keys_that_scroll_are_left_to_the_browser() {
    for key in [
        "PageDown",
        "PageUp",
        "Home",
        "End",
        " ",
        "ArrowUp",
        "ArrowDown",
    ] {
        assert_eq!(page_key(key, false), None, "{key}");
    }
    assert_eq!(page_key("Escape", false), Some(PageKey::Clear));
    assert_eq!(page_key("Enter", false), Some(PageKey::Take));
    assert_eq!(page_key("Tab", false), None);
    assert_eq!(page_key("a", false), None);
}
