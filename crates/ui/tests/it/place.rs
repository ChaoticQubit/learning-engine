use contract::{BookId, QuestionId};
use ui::Place;

#[test]
fn a_place_survives_its_address() {
    let book = BookId::from_bytes([7; 16]);
    let page = Place::Page { book, page: 41 };
    assert!(page.address().ends_with("/page/42"), "{}", page.address());
    for place in [
        Place::Today,
        Place::Books,
        Place::Study,
        page,
        Place::Questions { book },
        Place::Book { book },
        Place::Read { book },
        Place::Pick,
        Place::Chosen,
        Place::Marks { book },
    ] {
        assert_eq!(Place::parse(&place.address()), place);
    }
}

#[test]
fn an_address_that_names_no_place_is_today() {
    for address in ["", "#", "#/", "#/nowhere", "books"] {
        assert_eq!(Place::parse(address), Place::Today, "{address}");
    }
    assert_eq!(Place::parse("#/books"), Place::Books);
}

#[test]
fn an_address_with_a_broken_book_or_page_is_today() {
    let book = BookId::from_bytes([7; 16]).uuid();
    for rest in ["x/page/1", "page/1"] {
        assert_eq!(
            Place::parse(&format!("#/book/{rest}")),
            Place::Today,
            "{rest}"
        );
    }
    for page in ["0", "-1", "x", "1/2"] {
        let address = format!("#/book/{book}/page/{page}");
        assert_eq!(Place::parse(&address), Place::Today, "{page}");
    }
}

#[test]
fn a_passage_is_named_by_its_question_and_never_by_its_words() {
    let book = BookId::from_bytes([7; 16]);
    let question = QuestionId::from_uuid(book.uuid());
    let passage = Place::Passage {
        book,
        page: 41,
        question,
    };

    let address = passage.address();

    let id = book.uuid();
    assert_eq!(address, format!("#/book/{id}/page/42/question/{id}"));
    assert_eq!(Place::parse(&address), passage);
    let broken = format!("#/book/{id}/page/42/question/x");
    assert_eq!(Place::parse(&broken), Place::Today);
}
