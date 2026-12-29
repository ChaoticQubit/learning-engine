use axum::http::StatusCode;
use contract::{AddedBook, QuestionId, Quote, Section, SectionRole};
use serde_json::{Value, json};
use testkit::samples::id;

use crate::App;

const JSON: &str = "application/json";

pub(crate) async fn outlined_book(app: &App) -> String {
    let lines = ["Cover", "Water boils", "Ice melts"];
    let titles = [("Cover", 0), ("Chapter 1 Water", 1), ("Index", 2)];
    let pdf = testkit::pdf::outlined(&lines, &titles);
    let added = app.post("/v1/books?title=t", "application/pdf", pdf).await;
    let added: AddedBook = serde_json::from_value(added.json()).expect("an added book");
    format!("/v1/books/{}", added.book.id.uuid())
}

/// A question on the first word of `page`.
pub(crate) async fn ask(app: &App, book: &str, page: u32) {
    let range = json!({"start": 0, "end": 1}).to_string();
    let path = format!("{book}/pages/{page}/quote");
    let quote = app.post(&path, JSON, range).await.json();
    let quote: Quote = serde_json::from_value(quote).expect("a quote");
    let question: QuestionId = id(u128::from(page) + 1);
    let content = json!({"format": "typed", "prompt": "p", "accepted": ["a"], "wrong": []});
    let book = book.trim_start_matches("/v1/books/");
    let new = json!({"id": question, "book": book, "content": content, "quotes": [quote]});
    let added = app.post("/v1/questions", JSON, new.to_string()).await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.json());
}

pub(crate) async fn sections(app: &App, book: &str) -> Vec<Section> {
    let answer = app.get(&format!("{book}/sections")).await;
    assert_eq!(answer.status, StatusCode::OK);
    serde_json::from_value(answer.json()).expect("the sections")
}

#[tokio::test(flavor = "multi_thread")]
async fn the_sections_of_a_book_are_given_with_their_questions() {
    let app = App::new();
    let book = outlined_book(&app).await;
    ask(&app, &book, 1).await;

    let got = sections(&app, &book).await;

    let got: Vec<(String, SectionRole, u32, Option<u32>, u32, u32)> = got
        .into_iter()
        .map(|made| {
            let end = made.end.map(|end| end.page.get());
            let start = made.start.page.get();
            (made.title, made.role, start, end, made.questions, made.due)
        })
        .collect();
    let want = [
        ("Cover", SectionRole::FrontMatter, 0, Some(1), 0, 0),
        ("Chapter 1 Water", SectionRole::Chapter, 1, Some(2), 1, 1),
        ("Index", SectionRole::BackMatter, 2, None, 0, 0),
    ]
    .map(|(title, role, start, end, questions, due)| {
        (title.to_owned(), role, start, end, questions, due)
    });
    assert_eq!(got, want);
}

#[tokio::test]
async fn a_book_without_a_table_of_contents_has_an_empty_list() {
    let app = App::new();
    let added = app.add_book("t", "Water boils").await;
    let book = format!("/v1/books/{}", added.book.id.uuid());

    let answer = app.get(&format!("{book}/sections")).await;

    assert_eq!(answer.json(), Value::Array(Vec::new()));
}

#[tokio::test]
async fn the_sections_of_an_unknown_book_are_not_found() {
    let path = "/v1/books/00000000-0000-0000-0000-000000000009/sections";

    let answer = App::new().get(path).await;

    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}
