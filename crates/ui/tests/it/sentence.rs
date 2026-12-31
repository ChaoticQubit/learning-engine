use contract::CharRange;
use ui::{Piece, in_its_sentence};

fn range(start: u32, end: u32) -> CharRange {
    CharRange::new(start, end).expect("a range")
}

fn said(pieces: &[Piece]) -> Vec<(&str, bool)> {
    let pieces = pieces.iter();
    pieces.map(|one| (one.text.as_str(), one.marked)).collect()
}

#[test]
fn marked_words_stand_in_their_sentence() {
    let text = "One. The cat sat\ndown here. Two.";
    let found = in_its_sentence(text, &[range(9, 16)]);
    let wanted = [("The ", false), ("cat sat", true), (" down here.", false)];
    assert_eq!(said(&found), wanted);
}

#[test]
fn places_count_characters_and_not_bytes() {
    let text = "Été. Là où naît déjà l'été.";
    let found = in_its_sentence(text, &[range(8, 10)]);
    let wanted = [("Là ", false), ("où", true), (" naît déjà l'été.", false)];
    assert_eq!(said(&found), wanted);
}

#[test]
fn a_mark_over_two_sentences_keeps_both_and_each_part_apart() {
    let text = "Ab cd. Ef gh! Ij.";
    let found = in_its_sentence(text, &[range(3, 6), range(7, 9)]);
    let wanted = [
        ("Ab ", false),
        ("cd.", true),
        (" ", false),
        ("Ef", true),
        (" gh!", false),
    ];
    assert_eq!(said(&found), wanted);
}

#[test]
fn a_very_long_sentence_is_cut_at_a_word_on_both_sides() {
    let text = format!("{}mark{}", "aaaa ".repeat(60), " bbbb".repeat(60));
    let found = in_its_sentence(&text, &[range(300, 304)]);
    assert!(found[0].text.starts_with("… aaaa"), "{:?}", found[0].text);
    assert_eq!(found[1].text, "mark");
    assert!(found[2].text.ends_with("bbbb …"), "{:?}", found[2].text);
    assert!(found[0].text.chars().count() < 150);
}

#[test]
fn a_range_past_the_text_of_the_page_is_cut_to_it() {
    let found = in_its_sentence("Ab cd", &[range(3, 40)]);
    assert_eq!(said(&found), [("Ab ", false), ("cd", true)]);
}
