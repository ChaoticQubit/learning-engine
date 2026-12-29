use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::handler::Handler;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use engine::{Engine, LARGEST_BOOK};

use crate::access::{Access, require};
use crate::questions::{Decision, decides};
use crate::{books, error, pages, questions, study};

const LARGEST_JSON: usize = 1_000_000;

/// The routes of the app. `access` says whose data each request is for.
pub fn router(engine: Engine, access: impl Access) -> Router {
    let access: Arc<dyn Access> = Arc::new(access);
    book_routes()
        .merge(question_routes())
        .merge(study_routes())
        .route_layer(from_fn_with_state(access, require))
        .layer(DefaultBodyLimit::max(LARGEST_JSON))
        .fallback(error::no_route)
        .method_not_allowed_fallback(error::no_method)
        .with_state(engine)
}

fn book_routes() -> Router<Engine> {
    let add = books::add.layer(DefaultBodyLimit::max(LARGEST_BOOK));
    Router::new()
        .route("/v1/books", get(books::list).post(add))
        .route("/v1/books/{id}", get(books::view))
        .route("/v1/books/{id}/pages/{page}", get(pages::view))
        .route("/v1/books/{id}/pages/{page}/picture", get(pages::picture))
        .route("/v1/books/{id}/pages/{page}/quote", post(pages::quote))
}

fn question_routes() -> Router<Engine> {
    Router::new()
        .route("/v1/books/{id}/questions", get(questions::of_book))
        .route("/v1/questions", post(questions::add))
        .route("/v1/questions/{id}/accept", decides(Decision::Accept))
        .route("/v1/questions/{id}/reject", decides(Decision::Reject))
        .route("/v1/questions/{id}/replace", post(questions::replace))
}

fn study_routes() -> Router<Engine> {
    Router::new()
        .route("/v1/study/cards", get(study::cards))
        .route("/v1/study/answers", post(study::answer))
        .route("/v1/study/judgements", post(study::judge))
}
