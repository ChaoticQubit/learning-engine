use ui::{page_number, picture_side};

/// A sheet of letter paper.
const TALL: f64 = 1.294;

#[test]
fn a_wider_page_and_a_denser_screen_ask_for_a_larger_picture() {
    assert!(picture_side(704.0, 1.0, TALL) < picture_side(704.0, 2.0, TALL));
    assert!(picture_side(300.0, 2.0, TALL) <= picture_side(358.0, 2.0, TALL));
    assert!(picture_side(704.0, 2.0, TALL) <= picture_side(1000.0, 2.0, TALL));
}

#[test]
fn a_picture_is_as_sharp_as_the_screen_and_not_much_larger() {
    let side = picture_side(704.0, 2.0, TALL);
    assert!((1822..2022).contains(&side), "{side}");
    let wide = picture_side(704.0, 2.0, 0.5);
    assert!((1408..1608).contains(&wide), "{wide}");
}

#[test]
fn a_page_as_narrow_as_a_phone_stays_sharp_at_twice_its_width() {
    let side = picture_side(358.0, 2.0, TALL);
    assert!((1853..2053).contains(&side), "{side}");
}

#[test]
fn a_picture_side_stays_in_what_the_program_serves() {
    for (width, ratio) in [(1.0, 1.0), (10_000.0, 4.0), (f64::NAN, 1.0)] {
        let side = picture_side(width, ratio, TALL);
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
