use contract::{Ask, BookId, Chosen, QuestionId, Round, RoundRequest, StudyCard, StudyScope};
use pinned::{A, B, pinned, refusal, uuid};

fn book() -> BookId {
    BookId::from_uuid(uuid(A))
}

#[test]
fn a_round_is_asked_for_with_books_and_sections_of_books() {
    let request = RoundRequest {
        scope: StudyScope(vec![
            Chosen {
                book: book(),
                section: None,
                marked: false,
            },
            Chosen {
                book: book(),
                section: Some(3),
                marked: false,
            },
        ]),
        limit: None,
    };

    let json = format!(r#"{{"scope":[{{"book":"{A}"}},{{"book":"{A}","section":3}}]}}"#);
    pinned(request, &json);
}

#[test]
fn a_book_may_be_asked_for_the_questions_of_its_marks() {
    let chosen = Chosen {
        book: book(),
        section: None,
        marked: true,
    };

    pinned(chosen, &format!(r#"{{"book":"{A}","marked":true}}"#));
}

#[test]
fn everything_due_is_an_empty_list_and_the_size_may_be_said() {
    let request = RoundRequest {
        scope: StudyScope::default(),
        limit: Some(50),
    };

    pinned(request, r#"{"scope":[],"limit":50}"#);
}

#[test]
fn a_misspelt_part_of_a_request_is_refused() {
    let json = format!(r#"{{"scope":[{{"book":"{A}","chapter":1}}]}}"#);
    assert!(refusal::<RoundRequest>(&json).contains("chapter"));
    assert!(refusal::<RoundRequest>(r#"{"scope":[],"size":1}"#).contains("size"));
    assert!(refusal::<RoundRequest>("{}").contains("scope"));
}

#[test]
fn a_round_holds_cards_and_the_counts_of_the_choice() {
    let round = Round {
        cards: vec![StudyCard {
            question: QuestionId::from_uuid(uuid(B)),
            book: Some(book()),
            ask: Ask::Typed { prompt: "p".into() },
        }],
        left_out: 1,
        total: 9,
        due: 2,
    };

    let card =
        format!(r#"{{"question":"{B}","book":"{A}","ask":{{"format":"typed","prompt":"p"}}}}"#);
    let json = format!(r#"{{"cards":[{card}],"left_out":1,"total":9,"due":2}}"#);
    pinned(round, &json);
}
