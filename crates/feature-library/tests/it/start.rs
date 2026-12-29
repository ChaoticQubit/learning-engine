use contract::{CharRange, Rect};
use feature_library::character_at;
use gateway_pdf::{Spot, Word};

/// A word of characters `start` to `start + 4`, on the line `top` hundredths
/// down, `left` hundredths across.
fn word(start: u32, left: u32, top: u32) -> Word {
    let part = |hundredths: u32| f64::from(hundredths) / 100.0;
    let place = Rect::new(part(left), part(top), part(left + 8), part(top + 2));
    Word {
        range: CharRange::new(start, start + 4).expect("a range"),
        place: place.expect("a place"),
    }
}

fn spot(across: Option<f64>, down: Option<f64>) -> Option<Spot> {
    Some(Spot::new(across, down).expect("a spot"))
}

#[test]
fn a_section_starts_at_the_first_word_under_its_spot() {
    let words = [word(0, 10, 10), word(5, 10, 40), word(10, 20, 40)];

    let got = character_at(&words, spot(None, Some(0.39)));

    assert_eq!(got, 5);
}

#[test]
fn a_footer_written_first_does_not_take_the_place_of_the_heading() {
    let words = [word(0, 10, 95), word(5, 10, 10), word(10, 10, 40)];

    assert_eq!(character_at(&words, spot(None, Some(0.39))), 10);
}

#[test]
fn a_spot_in_the_right_column_passes_the_left_one() {
    let words = [word(0, 10, 30), word(5, 10, 50), word(10, 60, 50)];

    assert_eq!(character_at(&words, spot(Some(0.6), Some(0.49))), 10);
}

#[test]
fn a_spot_beside_every_word_is_read_by_its_height_alone() {
    let words = [word(0, 10, 10), word(5, 10, 50)];

    assert_eq!(character_at(&words, spot(Some(0.9), Some(0.49))), 5);
}

#[test]
fn a_spot_under_every_word_is_the_end_of_the_page() {
    let words = [word(0, 10, 10), word(5, 10, 40)];

    assert_eq!(character_at(&words, spot(None, Some(0.9))), 9);
}

#[test]
fn without_a_height_or_words_it_is_the_start_of_the_page() {
    let words = [word(3, 10, 10)];

    assert_eq!(character_at(&words, None), 0);
    assert_eq!(character_at(&words, spot(Some(0.5), None)), 0);
    assert_eq!(character_at(&[], spot(None, Some(0.5))), 0);
}
