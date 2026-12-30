use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use contract::{AddedBook, BookCard, BookView, PageSize, PageView, Quote};
use serde_json::json;

use crate::App;

#[tokio::test]
async fn a_book_goes_in_and_is_listed_and_read() {
    let app = App::new();
    let added = app.add_book("On%20water", "Water boils").await;
    assert_eq!((added.book.title.as_str(), added.pages), ("On water", 1));
    let listed: Vec<BookCard> =
        serde_json::from_value(app.get("/v1/books").await.json()).expect("a list");
    assert_eq!(listed, std::slice::from_ref(&added.book));
    let book = format!("/v1/books/{}", added.book.id.uuid());
    let view: BookView = serde_json::from_value(app.get(&book).await.json()).expect("a view");
    assert_eq!((view.book, view.pages), (added.book, 1));
    let page = app.get(&format!("{book}/pages/0")).await.json();
    let page: PageView = serde_json::from_value(page).expect("a page");
    assert_eq!(page.text, "Water boils");
    let path = format!("{book}/pages/0/quote");
    let range = json!({"start": 6, "end": 7}).to_string();
    let quote = app
        .post(&path, "application/json; charset=utf-8", range)
        .await;
    let quote: Quote = serde_json::from_value(quote.json()).expect("a quote");
    assert_eq!(quote.text, "boils");
}

/// The JSON limit of 1 MB must not reach the file of a book.
#[tokio::test]
async fn a_book_over_1_mb_goes_in() {
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] >>".to_owned(),
        format!(
            "<< /Length 2000000 >>\nstream\n{}\nendstream",
            " ".repeat(2_000_000)
        ),
    ];
    let pdf = testkit::pdf::file(&objects, "");
    let app = App::new();
    let added = app
        .post("/v1/books?title=big", "application/pdf", pdf)
        .await;
    assert_eq!(added.status, StatusCode::OK);
}

#[tokio::test]
async fn a_picture_is_a_png_that_a_browser_may_keep() {
    let app = App::new();
    let added = app.add_book("t", "a").await;
    let id = added.book.id.uuid();
    for side in [100, 3000] {
        let path = format!("/v1/books/{id}/pages/0/picture?side={side}");
        let picture = app.get(&path).await;
        assert_eq!(picture.status, StatusCode::OK);
        assert_eq!(picture.headers[header::CONTENT_TYPE], "image/png");
        assert_eq!(
            picture.headers[header::CACHE_CONTROL],
            "private, max-age=31536000, immutable"
        );
        assert_eq!(picture.body[..4], *b"\x89PNG");
    }
}

#[tokio::test]
async fn the_sizes_of_all_pages_come_at_once() {
    let app = App::new();
    let added = app.add_book("t", "a").await;
    let path = format!("/v1/books/{}/sizes", added.book.id.uuid());
    let sizes = app.get(&path).await;
    assert_eq!(sizes.status, StatusCode::OK);
    let sizes: Vec<PageSize> = serde_json::from_value(sizes.json()).expect("sizes");
    assert_eq!(sizes.len(), 1);
    assert!(sizes[0].width > 0.0 && sizes[0].height > 0.0);
}

#[tokio::test]
async fn a_learner_sees_only_their_own_books() {
    let app = App::new();
    let added = app.add_book("t", "mine").await;
    let other = |path: String| {
        let request = Request::get(path).header("x-learner", "2");
        app.send(request.body(Body::empty()).expect("a request"))
    };
    assert_eq!(other("/v1/books".into()).await.json(), json!([]));
    let book = format!("/v1/books/{}", added.book.id.uuid());
    assert_eq!(
        app.get(&format!("{book}/pages/0")).await.status,
        StatusCode::OK
    );
    for path in [format!("{book}/pages/0"), book] {
        assert_eq!(other(path).await.status, StatusCode::NOT_FOUND);
    }
}

#[tokio::test]
async fn the_printed_number_of_every_page_stands_next_to_its_index() {
    let app = App::new();
    let pdf = testkit::pdf::numbered(&["Cover", "Water boils"], "1 << /S /D >>");
    let added = app
        .post("/v1/books?title=water", "application/pdf", pdf)
        .await;
    let added: AddedBook = serde_json::from_value(added.json()).expect("a book");

    let path = format!("/v1/books/{}/labels", added.book.id.uuid());
    assert_eq!(app.get(&path).await.json(), json!([null, "1"]));
    let unknown = "/v1/books/00000000-0000-0000-0000-000000000009/labels";
    assert_eq!(app.get(unknown).await.status, StatusCode::NOT_FOUND);
}
