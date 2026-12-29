use axum::Json;
use axum::extract::{Extension, State};
use axum::http::header;
use axum::response::IntoResponse;
use contract::{BookId, CharRange, PageIndex, PageView, Quote, Scope};
use engine::Engine;
use serde::Deserialize;

use crate::error::ApiError;
use crate::input::{Ids, JsonBody, Params};

const SIDES: std::ops::RangeInclusive<u32> = 100..=3000;
/// A book never changes, so its pictures may be kept for a year.
const KEPT: &str = "private, max-age=31536000, immutable";

#[derive(Deserialize)]
pub(crate) struct Side {
    side: u32,
}

pub(crate) async fn view(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    Ids((book, page)): Ids<(BookId, PageIndex)>,
) -> Result<Json<PageView>, ApiError> {
    Ok(Json(engine.books().page(&scope, book, page).await?))
}

pub(crate) async fn picture(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    Ids((book, page)): Ids<(BookId, PageIndex)>,
    Params(Side { side }): Params<Side>,
) -> Result<impl IntoResponse, ApiError> {
    if !SIDES.contains(&side) {
        let why = "the side is not 100 to 3000";
        return Err(ApiError::refused(why));
    }
    let png = engine.books().picture(&scope, book, page, side).await?;
    let headers = [
        (header::CONTENT_TYPE, "image/png"),
        (header::CACHE_CONTROL, KEPT),
    ];
    Ok((headers, png))
}

pub(crate) async fn quote(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    Ids((book, page)): Ids<(BookId, PageIndex)>,
    JsonBody(range): JsonBody<CharRange>,
) -> Result<Json<Quote>, ApiError> {
    Ok(Json(engine.books().quote(&scope, book, page, range).await?))
}
