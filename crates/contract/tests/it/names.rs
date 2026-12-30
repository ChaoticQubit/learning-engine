use contract::names::{detail, section_topic};
use contract::{AnswerId, BookId, Detail, Details, Label};
use uuid::Uuid;

fn book(number: u128) -> BookId {
    BookId::from_uuid(Uuid::from_u128(number))
}

#[test]
fn a_section_has_one_topic_which_is_not_that_of_its_book_or_of_another() {
    let topic = section_topic(book(700), 0);
    assert_eq!(topic, section_topic(book(700), 0));
    assert_ne!(topic, book(700).uuid());
    assert_ne!(topic, section_topic(book(700), 1));
    assert_ne!(topic, section_topic(book(900), 0));
}

#[test]
fn details_name_their_answer_only_with_a_whole_id() {
    let named = |value| {
        let name = Label::new(detail::ANSWER).expect("a label");
        let details = Details::new([(name, value)].into()).expect("small");
        detail::answer(&details)
    };
    let id = Uuid::from_u128(5);

    let text = Detail::Text(id.to_string());
    assert_eq!(named(text), Some(AnswerId::from_uuid(id)));
    assert_eq!(named(Detail::Text("five".to_owned())), None);
    assert_eq!(named(Detail::Number(5)), None);
    assert_eq!(detail::answer(&Details::default()), None);
}
