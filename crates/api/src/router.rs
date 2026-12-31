use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::handler::Handler;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use contract::MarkState;
use engine::{Engine, LARGEST_BOOK};

use crate::access::{Access, require};
use crate::guard::guard;
use crate::questions::{Decision, decides};
use crate::screens::screen;
use crate::{books, drafts, error, mark_questions, marks, pages, questions, study, videos};

const LARGEST_JSON: usize = 1_000_000;

/// The routes of the app. `access` says whose data each request is for.
pub fn router(engine: Engine, access: impl Access) -> Router {
    routes(engine, access).fallback(error::no_route)
}

/// [`router`] as a browser on this machine sees it on `port`: with the files of
/// `screens`, and closed to other websites.
pub fn site(engine: Engine, access: impl Access, port: u16, screens: Option<PathBuf>) -> Router {
    let screen = move |method, uri| screen(screens.clone(), method, uri);
    routes(engine, access)
        .fallback(screen)
        .layer(from_fn_with_state(port, guard))
}

fn routes(engine: Engine, access: impl Access) -> Router {
    let access: Arc<dyn Access> = Arc::new(access);
    book_routes()
        .merge(question_routes())
        .merge(study_routes())
        .merge(draft_routes())
        .merge(video_routes())
        .route_layer(from_fn_with_state(access, require))
        .layer(DefaultBodyLimit::max(LARGEST_JSON))
        .method_not_allowed_fallback(error::no_method)
        .with_state(engine)
}

fn book_routes() -> Router<Engine> {
    let add = books::add.layer(DefaultBodyLimit::max(LARGEST_BOOK));
    Router::new()
        .route("/v1/books", get(books::list).post(add))
        .route("/v1/books/{id}", get(books::view))
        .route("/v1/books/{id}/labels", get(books::labels))
        .route("/v1/books/{id}/sizes", get(books::sizes))
        .route("/v1/books/{id}/sections", get(books::sections))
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
        .route("/v1/questions/{id}/restore", decides(Decision::Restore))
        .route("/v1/questions/{id}/replace", post(questions::replace))
}

fn draft_routes() -> Router<Engine> {
    Router::new()
        .route("/v1/model", get(drafts::model))
        .route("/v1/books/{id}/drafts", post(drafts::propose))
}

fn video_routes() -> Router<Engine> {
    Router::new()
        .route("/v1/books/{id}/videos", get(videos::list).post(videos::add))
        .route("/v1/videos/state", get(videos::state))
        .route("/v1/videos/{id}", get(videos::progress))
        .route("/v1/videos/{id}/pages", get(videos::pages))
        .route("/v1/videos/{id}/stop", videos::asks(videos::Wish::Stop))
        .route("/v1/videos/{id}/resume", videos::asks(videos::Wish::TakeUp))
        .route("/v1/books/{id}/marks", get(marks::of_book))
        .route("/v1/books/{id}/marks/keep", marks::all(MarkState::Kept))
        .route(
            "/v1/books/{id}/marks/remove",
            marks::all(MarkState::Removed),
        )
        .route("/v1/marks/{id}/keep", marks::one(MarkState::Kept))
        .route("/v1/marks/{id}/remove", marks::one(MarkState::Removed))
        .route(
            "/v1/books/{id}/marks/questions",
            mark_questions::asks(mark_questions::Wish::Start).get(mark_questions::progress),
        )
        .route(
            "/v1/books/{id}/marks/questions/stop",
            mark_questions::asks(mark_questions::Wish::Stop),
        )
}

fn study_routes() -> Router<Engine> {
    Router::new()
        .route("/v1/books/{id}/score", study::scores())
        .route("/v1/study/cards", get(study::cards))
        .route("/v1/study/rounds", study::rounds())
        .route("/v1/study/answers", post(study::answer))
        .route("/v1/study/answers/{id}/judge", post(study::ask_judge))
        .route("/v1/study/judgements", post(study::judge))
}
