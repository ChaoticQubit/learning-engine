use axum::http::StatusCode;
use contract::{Code, ErrorBody, Round, Section};
use serde_json::{Value, json};

use crate::sections::{ask, outlined_book, sections};
use crate::{Answer, App};

const JSON: &str = "application/json";
const ROUNDS: &str = "/v1/study/rounds";

/// A book with a question in its cover, its chapter and its index.
async fn three_questions() -> (App, String) {
    let app = App::new();
    let book = outlined_book(&app).await;
    for page in 0..3 {
        ask(&app, &book, page).await;
    }
    let book = book.trim_start_matches("/v1/books/").to_owned();
    (app, book)
}

async fn asked(app: &App, scope: Value) -> Answer {
    app.post(ROUNDS, JSON, json!({ "scope": scope }).to_string())
        .await
}

async fn round(app: &App, scope: Value) -> Round {
    let answer = asked(app, scope).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json());
    serde_json::from_value(answer.json()).expect("a round")
}

async fn refused(app: &App, scope: Value) -> (StatusCode, Code) {
    let answer = asked(app, scope).await;
    let body: ErrorBody = serde_json::from_value(answer.json()).expect("an error");
    (answer.status, body.code)
}

/// The numbers of the pages whose questions came, and the two counts.
fn drawn(round: &Round) -> (Vec<u128>, u32, u32) {
    let pages = round.cards.iter();
    let pages = pages.map(|card| card.question.uuid().as_u128() - 1);
    (pages.collect(), round.total, round.due)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_chosen_section_gives_the_questions_it_counts() {
    let (app, book) = three_questions().await;
    let listed: Vec<Section> = sections(&app, &format!("/v1/books/{book}")).await;

    for section in listed {
        let chosen = json!([{"book": book, "section": section.number}]);
        let got = round(&app, chosen).await;

        assert_eq!((got.total, got.due), (section.questions, section.due));
        let page = u128::from(section.start.page.get());
        assert_eq!(drawn(&got).0, [page], "{}", section.title);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn sections_and_books_may_be_mixed_and_nothing_counts_twice() {
    let (app, book) = three_questions().await;
    let two = json!([
        {"book": book, "section": 2},
        {"book": book, "section": 0},
        {"book": book, "section": 2},
    ]);
    let all = json!([{"book": book, "section": 1}, {"book": book}]);

    assert_eq!(drawn(&round(&app, two).await), (vec![0, 2], 2, 2));
    assert_eq!(drawn(&round(&app, all).await), (vec![0, 1, 2], 3, 3));
    assert_eq!(drawn(&round(&app, json!([])).await), (vec![0, 1, 2], 3, 3));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_choice_that_is_not_there_says_why() {
    let (app, book) = three_questions().await;
    let gone = json!([{"book": book, "section": 3}]);
    let unknown = json!([{"book": "00000000-0000-0000-0000-000000000009"}]);
    let many = Value::Array(vec![json!({ "book": book }); 1001]);

    let conflict = (StatusCode::CONFLICT, Code::OutOfDate);
    assert_eq!(refused(&app, gone).await, conflict);
    let missing = (StatusCode::NOT_FOUND, Code::NotFound);
    assert_eq!(refused(&app, unknown).await, missing);
    let too_many = (StatusCode::UNPROCESSABLE_ENTITY, Code::Refused);
    assert_eq!(refused(&app, many).await, too_many);
    let shape = (StatusCode::BAD_REQUEST, Code::BadRequest);
    assert_eq!(refused(&app, json!("all")).await, shape);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_round_holds_as_many_cards_as_asked_for() {
    let (app, _book) = three_questions().await;
    let body = json!({"scope": [], "limit": 2}).to_string();

    let answer = app.post(ROUNDS, JSON, body).await;

    let got: Round = serde_json::from_value(answer.json()).expect("a round");
    assert_eq!(drawn(&got), (vec![0, 1], 3, 3));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_round_of_the_marks_of_a_book_leaves_out_what_names_no_mark() {
    let (app, book) = three_questions().await;
    let whole = json!([{ "book": book }]);
    let marks = json!([{"book": book, "marked": true}]);

    assert_eq!(round(&app, whole).await.total, 3);
    assert_eq!(drawn(&round(&app, marks).await), (vec![], 0, 0));
}
