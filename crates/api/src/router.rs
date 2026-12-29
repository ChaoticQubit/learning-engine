use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::handler::Handler;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use engine::{Engine, LARGEST_BOOK};

use crate::access::{Access, require};
use crate::{books, error, pages};

const LARGEST_JSON: usize = 1_000_000;

/// The routes of the app. `access` says whose data each request is for.
pub fn router(engine: Engine, access: impl Access) -> Router {
    let access: Arc<dyn Access> = Arc::new(access);
    let add = books::add.layer(DefaultBodyLimit::max(LARGEST_BOOK));
    Router::new()
        .route("/v1/books", get(books::list).post(add))
        .route("/v1/books/{id}", get(books::view))
        .route("/v1/books/{id}/pages/{page}", get(pages::view))
        .route("/v1/books/{id}/pages/{page}/picture", get(pages::picture))
        .route("/v1/books/{id}/pages/{page}/quote", post(pages::quote))
        .route_layer(from_fn_with_state(access, require))
        .layer(DefaultBodyLimit::max(LARGEST_JSON))
        .fallback(error::no_route)
        .method_not_allowed_fallback(error::no_method)
        .with_state(engine)
}
