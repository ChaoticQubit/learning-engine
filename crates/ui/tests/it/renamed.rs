use contract::{BookId, QuestionId};
use ui::{Place, renamed};
use uuid::Uuid;

fn book(n: u128) -> BookId {
    BookId::from_uuid(Uuid::from_u128(n))
}

fn page(n: u128, page: u32) -> Place {
    Place::Page {
        book: book(n),
        page,
    }
}

#[test]
fn the_address_follows_the_page_read_in_its_book() {
    assert_eq!(renamed(page(1, 0), book(1), 4), Some(page(1, 4)));
    assert_eq!(renamed(page(1, 4), book(1), 4), None);
}

#[test]
fn a_book_read_on_is_named_by_its_page_after_the_first() {
    let read = Place::Read { book: book(1) };
    assert_eq!(renamed(read, book(1), 0), None);
    assert_eq!(renamed(read, book(1), 4), Some(page(1, 4)));
    assert_eq!(renamed(read, book(2), 4), None);
}

#[test]
fn a_passage_is_named_until_another_page_is_read() {
    let passage = Place::Passage {
        book: book(1),
        page: 2,
        question: QuestionId::from_uuid(Uuid::from_u128(9)),
    };
    assert_eq!(renamed(passage, book(1), 2), None);
    assert_eq!(renamed(passage, book(1), 3), Some(page(1, 3)));
}

#[test]
fn an_address_that_has_left_the_book_is_not_taken_back() {
    let left = [
        Place::Books,
        Place::Today,
        Place::Book { book: book(1) },
        page(2, 0),
    ];
    for place in left {
        assert_eq!(renamed(place, book(1), 4), None);
    }
}
