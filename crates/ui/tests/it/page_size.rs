use ui::{page_number, picture_side};

#[test]
fn a_wider_screen_and_a_denser_one_ask_for_a_larger_picture() {
    assert!(picture_side(1280.0, 1.0) < picture_side(1280.0, 2.0));
    assert!(picture_side(800.0, 2.0) <= picture_side(1280.0, 2.0));
}

#[test]
fn a_phone_asks_for_a_picture_twice_its_width() {
    assert!(picture_side(390.0, 3.0) >= 2400);
}

#[test]
fn a_picture_side_stays_in_what_the_program_serves() {
    for (width, ratio) in [(1.0, 1.0), (10_000.0, 4.0), (f64::NAN, 1.0)] {
        let side = picture_side(width, ratio);
        assert!((600..=3000).contains(&side), "{width} {ratio} {side}");
        assert_eq!(side % 200, 0);
    }
}

#[test]
fn a_typed_page_number_is_taken_only_when_the_book_has_it() {
    assert_eq!(page_number(" 1 ", 10), Some(0));
    assert_eq!(page_number("10", 10), Some(9));
    for wrong in ["0", "11", "-2", "two", "", "1.5"] {
        assert_eq!(page_number(wrong, 10), None, "{wrong}");
    }
}
