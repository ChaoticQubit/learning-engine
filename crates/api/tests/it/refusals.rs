use std::convert::Infallible;
use std::time::Duration;

use axum::body::{Body, Bytes};
use axum::http::{Request, StatusCode, header};
use futures_util::stream;

use crate::{Answer, App, app_with_book, sent};

const JSON: &str = "application/json";
const PDF: &str = "application/pdf";

fn refused(answer: &Answer, status: u16, code: &str) {
    assert_eq!(answer.status.as_u16(), status);
    assert_eq!(answer.headers[header::CONTENT_TYPE], JSON);
    let body = answer.json();
    assert_eq!(body["code"], code, "{body}");
    assert!(
        body["message"]
            .as_str()
            .is_some_and(|text| !text.is_empty())
    );
}

#[tokio::test]
async fn a_path_that_leads_nowhere_answers_in_json() {
    let (app, book) = app_with_book().await;
    let nothing = uuid_of_nothing();
    let paths = [
        "/v1/nothing".to_owned(),
        "/".to_owned(),
        "/v1/books/not-an-id".to_owned(),
        format!("/v1/books/{nothing}"),
        format!("{book}/pages/1"),
        format!("{book}/pages/-1"),
    ];
    for path in paths {
        refused(&app.get(&path).await, 404, "not-found");
    }
    let wrong = sent(Request::delete("/v1/books"), Body::empty());
    refused(&app.send(wrong).await, 405, "bad-request");
}

fn uuid_of_nothing() -> &'static str {
    "00000000-0000-0000-0000-000000000009"
}

#[tokio::test]
async fn a_side_is_100_to_3000() {
    let (app, book) = app_with_book().await;
    let picture = format!("{book}/pages/0/picture");
    for side in [0, 99, 3001] {
        let answer = app.get(&format!("{picture}?side={side}")).await;
        refused(&answer, 422, "refused");
    }
    for query in ["", "?side=big"] {
        let answer = app.get(&format!("{picture}{query}")).await;
        refused(&answer, 400, "bad-request");
    }
}

#[tokio::test]
async fn a_post_of_another_kind_is_refused() {
    let (app, book) = app_with_book().await;
    let quote = format!("{book}/pages/0/quote");
    let pdf = testkit::pdf::of_pages(&["a"]);
    for kind in [
        "text/plain",
        "multipart/form-data",
        "application/x-www-form-urlencoded",
    ] {
        let answer = app.post("/v1/books?title=t", kind, pdf.clone()).await;
        refused(&answer, 415, "wrong-content-type");
        let answer = app.post(&quote, kind, r#"{"start":0,"end":1}"#).await;
        refused(&answer, 415, "wrong-content-type");
    }
    let bare = sent(Request::post(&quote), Body::from("{}"));
    refused(&app.send(bare).await, 415, "wrong-content-type");
}

#[tokio::test]
async fn a_body_that_cannot_be_used_says_why_without_repeating_it() {
    let (app, book) = app_with_book().await;
    let quote = format!("{book}/pages/0/quote");
    for body in [
        r#"{"start":"my secret","end":1}"#,
        "{",
        r#"{"start":1,"end":1}"#,
    ] {
        let answer = app.post(&quote, JSON, body).await;
        refused(&answer, 400, "bad-request");
        assert!(!answer.json().to_string().contains("secret"));
    }
    let junk = app.post("/v1/books?title=t", PDF, "junk").await;
    refused(&junk, 400, "bad-file");
    let pdf = testkit::pdf::of_pages(&["b"]);
    let untitled = app.post("/v1/books", PDF, pdf).await;
    refused(&untitled, 422, "refused");
}

#[tokio::test]
async fn a_json_body_over_1_mb_is_refused() {
    let (app, book) = app_with_book().await;
    let quote = format!("{book}/pages/0/quote");
    let body = " ".repeat(1_000_001);
    refused(&app.post(&quote, JSON, body).await, 413, "too-large");
}

#[tokio::test]
async fn a_book_that_says_it_is_too_large_is_refused_unread() {
    let app = App::new();
    let never = stream::pending::<Result<Bytes, Infallible>>();
    let request = Request::post("/v1/books?title=t")
        .header(header::CONTENT_TYPE, PDF)
        .header(header::CONTENT_LENGTH, engine::LARGEST_BOOK + 1);
    let request = sent(request, Body::from_stream(never));
    let answer = tokio::time::timeout(Duration::from_secs(5), app.send(request)).await;
    refused(&answer.expect("answered at once"), 413, "too-large");
}

#[tokio::test]
async fn a_book_that_grows_too_large_is_refused_as_it_arrives() {
    let app = App::new();
    let part = Bytes::from(vec![0; 1_000_000]);
    let parts = engine::LARGEST_BOOK / part.len() + 1;
    let endless = stream::repeat_with(move || Ok::<_, Infallible>(part.clone()));
    let body = Body::from_stream(futures_util::StreamExt::take(endless, parts));
    let answer = app.post("/v1/books?title=t", PDF, body).await;
    assert_eq!(answer.status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn nothing_is_served_without_access() {
    let app = App::new();
    let request = Request::get("/v1/books").body(Body::empty());
    let answer = app.send(request.expect("a request")).await;
    refused(&answer, 401, "not-allowed");
}
