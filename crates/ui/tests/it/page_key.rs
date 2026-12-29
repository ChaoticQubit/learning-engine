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
fn the_page_keys_turn_and_escape_lets_go() {
    assert_eq!(page_key("PageDown", false), Some(PageKey::Forward));
    assert_eq!(page_key("PageUp", false), Some(PageKey::Back));
    assert_eq!(page_key("Escape", false), Some(PageKey::Clear));
    assert_eq!(page_key("Enter", false), Some(PageKey::Take));
    assert_eq!(page_key("Tab", false), None);
    assert_eq!(page_key("a", false), None);
}
