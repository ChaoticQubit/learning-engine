use contract::{
    BookId, BookQuestions, CharRange, Content, HighlightId, NewQuestion, Origin, PageIndex,
    QuestionCard, QuestionId, QuestionState, Quote, TypedContent,
};
use pinned::{A, B, pinned, refusal, uuid};

const CONTENT: &str = r#"{"format":"typed","prompt":"p","accepted":["c"],"wrong":[]}"#;
const QUOTE: &str = r#"{"text":"t","page":0,"range":{"start":0,"end":1},"boxes":[]}"#;

fn content() -> Content {
    Content::Typed(TypedContent {
        prompt: "p".into(),
        accepted: vec!["c".into()],
        wrong: Vec::new(),
    })
}

fn quotes() -> Vec<Quote> {
    vec![Quote {
        text: "t".into(),
        page: PageIndex::new(0),
        range: CharRange::new(0, 1).expect("one character"),
        boxes: Vec::new(),
    }]
}

fn new_json() -> String {
    format!(r#"{{"id":"{A}","book":"{B}","content":{CONTENT},"quotes":[{QUOTE}]}}"#)
}

#[test]
fn a_state_is_a_plain_word() {
    let words = [
        (QuestionState::Draft, r#""draft""#),
        (QuestionState::Active, r#""active""#),
        (QuestionState::Suspended, r#""suspended""#),
        (QuestionState::Rejected, r#""rejected""#),
    ];
    for (state, word) in words {
        pinned(state, word);
    }
}

#[test]
fn a_new_question_is_pinned() {
    let new = NewQuestion {
        id: QuestionId::from_uuid(uuid(A)),
        book: BookId::from_uuid(uuid(B)),
        content: content(),
        quotes: quotes(),
    };
    pinned(new, &new_json());
}

#[test]
fn a_new_question_refuses_a_field_it_does_not_know() {
    let beside = new_json().replacen('{', r#"{"state":"active","#, 1);
    assert!(refusal::<NewQuestion>(&beside).contains("unknown field"));
    let inside = new_json().replacen(r#""prompt""#, r#""extra":1,"prompt""#, 1);
    assert!(refusal::<NewQuestion>(&inside).contains("unknown field"));
}

#[test]
fn a_question_card_is_pinned_with_and_without_a_book() {
    let card = QuestionCard {
        id: QuestionId::from_uuid(uuid(A)),
        book: Some(BookId::from_uuid(uuid(B))),
        content: content(),
        quotes: quotes(),
        origin: Origin::UserNote,
        state: QuestionState::Draft,
        mark: None,
    };
    let json = |book: &str| {
        format!(
            r#"{{"id":"{A}","book":{book},"content":{CONTENT},"quotes":[{QUOTE}],"origin":"user-note","state":"draft"}}"#
        )
    };
    pinned(card.clone(), &json(&format!(r#""{B}""#)));
    pinned(
        QuestionCard {
            book: None,
            ..card.clone()
        },
        &json("null"),
    );
    let marked = QuestionCard {
        mark: Some(HighlightId::from_uuid(uuid(A))),
        ..card
    };
    let named =
        json(&format!(r#""{B}""#)).replace("\"draft\"}", &format!("\"draft\",\"mark\":\"{A}\"}}"));
    pinned(marked, &named);
}

#[test]
fn the_questions_of_a_book_say_how_many_cannot_be_read() {
    let listed = BookQuestions {
        cards: Vec::new(),
        unreadable: 1,
    };
    pinned(listed, r#"{"cards":[],"unreadable":1}"#);
}
