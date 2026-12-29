use text::spelled;

fn read(text: &str) -> Vec<(String, u32, u32)> {
    let words = spelled(text).into_iter();
    words
        .map(|word| (word.letters, word.start, word.end))
        .collect()
}

fn words(expected: &[(&str, u32, u32)]) -> Vec<(String, u32, u32)> {
    let words = expected.iter();
    words
        .map(|&(letters, start, end)| (letters.to_owned(), start, end))
        .collect()
}

#[test]
fn each_word_has_its_letters_and_the_characters_it_stands_at() {
    assert_eq!(
        read("The mind, (1890)."),
        words(&[("the", 0, 3), ("mind", 4, 8), ("1890", 11, 15)])
    );
}

#[test]
fn a_ligature_and_an_accent_in_two_parts_do_not_move_the_places() {
    assert_eq!(
        read("\u{fb01}ne cafe\u{301} now"),
        words(&[("fine", 0, 3), ("cafe", 4, 9), ("now", 10, 13)])
    );
    assert_eq!(
        read("Stra\u{df}e \u{b4} e"),
        words(&[("strasse", 0, 6), ("e", 9, 10)])
    );
}

#[test]
fn a_greek_word_reads_the_same_in_capitals() {
    let small = read("\u{3bb}\u{3cc}\u{3b3}\u{3bf}\u{3c2}");
    let capitals = read("\u{39b}\u{39f}\u{393}\u{39f}\u{3a3}");
    assert_eq!(small, capitals);
}

#[test]
fn a_hyphen_at_the_end_of_a_line_joins_the_two_parts() {
    assert_eq!(
        read("an exam-\nple of it"),
        words(&[
            ("an", 0, 2),
            ("example", 3, 12),
            ("of", 13, 15),
            ("it", 16, 18)
        ])
    );
    assert_eq!(read("exam\u{ad}\r\nple"), words(&[("example", 0, 10)]));
}

#[test]
fn a_dash_that_does_not_end_a_line_stays_one_word() {
    assert_eq!(
        read("well-known -\nso"),
        words(&[("wellknown", 0, 10), ("so", 13, 15)])
    );
}

#[test]
fn marks_alone_are_no_word() {
    assert_eq!(read(" \u{2022} -- \u{ad} "), words(&[]));
}

#[test]
fn a_long_dash_or_a_slash_parts_two_words() {
    assert_eq!(
        read("habit\u{2014}the and/or 1890\u{2013}1900"),
        words(&[
            ("habit", 0, 5),
            ("the", 6, 9),
            ("and", 10, 13),
            ("or", 14, 16),
            ("1890", 17, 21),
            ("1900", 22, 26),
        ])
    );
}
