use contract::{AddedBook, BookCard, BookId, BookView, Timestamp};
use pinned::{A, pinned, read, uuid};

#[test]
fn a_book_view_holds_the_card_and_the_number_of_pages() {
    let view = BookView {
        book: BookCard {
            id: BookId::from_uuid(uuid(A)),
            title: "t".into(),
            added: Timestamp::from_millis(5),
        },
        pages: 3,
    };
    let json = format!(r#"{{"book":{{"id":"{A}","title":"t","added":5}},"pages":3}}"#);
    pinned(view, &json);
}

#[test]
fn an_added_book_without_a_count_of_unread_pages_has_none() {
    let json =
        format!(r#"{{"book":{{"id":"{A}","title":"t","added":5}},"pages":3,"has_text":true}}"#);

    let added: AddedBook = read(&json);

    assert_eq!(added.pages_unread, 0);
}
