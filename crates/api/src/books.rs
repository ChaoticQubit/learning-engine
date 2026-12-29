use axum::Json;
use axum::extract::{Extension, State};
use contract::{AddedBook, BookCard, BookId, BookView, PageSize, Scope, Section};
use engine::Engine;
use serde::Deserialize;

use crate::error::ApiError;
use crate::input::{Ids, OwnBook, Params, PdfBody};

#[derive(Deserialize)]
pub(crate) struct Title {
    /// A missing title is a blank one, which the library refuses.
    #[serde(default)]
    title: String,
}

pub(crate) async fn add(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    Params(Title { title }): Params<Title>,
    PdfBody(pdf): PdfBody,
) -> Result<Json<AddedBook>, ApiError> {
    Ok(Json(engine.books().add(&scope, title, pdf).await?))
}

pub(crate) async fn list(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
) -> Result<Json<Vec<BookCard>>, ApiError> {
    Ok(Json(engine.books().list(&scope).await?))
}

pub(crate) async fn sizes(
    State(engine): State<Engine>,
    OwnBook(scope, book): OwnBook,
) -> Result<Json<Vec<PageSize>>, ApiError> {
    Ok(Json(engine.books().sizes(&scope, book).await?))
}

pub(crate) async fn view(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    Ids(book): Ids<BookId>,
) -> Result<Json<BookView>, ApiError> {
    Ok(Json(engine.books().view(&scope, book).await?))
}

/// The number printed on each page, in page order.
pub(crate) async fn labels(
    State(engine): State<Engine>,
    OwnBook(scope, book): OwnBook,
) -> Result<Json<Vec<Option<String>>>, ApiError> {
    Ok(Json(engine.books().labels(&scope, book).await?))
}

pub(crate) async fn sections(
    State(engine): State<Engine>,
    OwnBook(scope, book): OwnBook,
) -> Result<Json<Vec<Section>>, ApiError> {
    Ok(Json(engine.books().sections(&scope, book).await?))
}
