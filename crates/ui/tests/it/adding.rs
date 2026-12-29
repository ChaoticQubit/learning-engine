use contract::{AddedBook, BookCard, BookId, Timestamp};
use ui::{added_note, title_from_file, too_large};

fn card(number: u8, title: &str) -> BookCard {
    BookCard {
        id: BookId::from_bytes([number; 16]),
        title: title.to_owned(),
        added: Timestamp::from_millis(0),
    }
}

fn added(book: BookCard, has_text: bool) -> AddedBook {
    AddedBook {
        book,
        pages: 3,
        has_text,
        pages_unread: 0,
    }
}

#[test]
fn a_title_is_the_file_name_without_its_ending() {
    assert_eq!(title_from_file("Walden.pdf"), "Walden");
    assert_eq!(title_from_file("Walden.PDF"), "Walden");
    assert_eq!(
        title_from_file("  origin_of__species.pdf "),
        "origin of species"
    );
    assert_eq!(
        title_from_file("On Liberty - Mill.pdf"),
        "On Liberty - Mill"
    );
    assert_eq!(title_from_file("notes"), "notes");
    assert_eq!(title_from_file("naïve é.pdf"), "naïve é");
}

#[test]
fn a_new_book_is_said_to_be_added() {
    let note = added_note(&added(card(1, "Walden"), true), &[card(2, "Other")]);

    assert_eq!(note, "“Walden” was added.");
}

#[test]
fn a_file_the_app_had_is_said_to_have_been_there() {
    let note = added_note(&added(card(1, "Walden"), true), &[card(1, "Walden")]);

    assert_eq!(note, "“Walden” was already in your books.");
}

#[test]
fn a_book_without_text_is_said_to_have_none() {
    let note = added_note(&added(card(1, "Scan"), false), &[]);

    assert_eq!(
        note,
        "“Scan” was added, but this book has no text, so there are no words to pick from."
    );
}

#[test]
fn a_file_over_500_mb_is_refused_before_it_is_read() {
    assert_eq!(too_large(500_000_000), None);
    let said = too_large(500_000_000 + 1).expect("refused");

    assert!(said.contains("too large"), "{said}");
}

#[test]
fn the_pages_that_could_not_be_read_are_counted() {
    let one = AddedBook {
        pages_unread: 1,
        ..added(card(1, "Walden"), true)
    };
    let two = AddedBook {
        pages_unread: 2,
        ..added(card(1, "Scan"), false)
    };

    assert_eq!(
        added_note(&one, &[]),
        "“Walden” was added. 1 page could not be read."
    );
    assert_eq!(
        added_note(&two, &[]),
        "“Scan” was added, but this book has no text, so there are no words to pick from. 2 pages could not be read."
    );
}
