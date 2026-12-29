use axum::Json;
use axum::extract::{Extension, State};
use contract::{Judgement, Reply, Scope, StudyCards, Verdict};
use engine::Engine;
use serde::Deserialize;

use crate::error::ApiError;
use crate::input::{JsonBody, Params};

#[derive(Deserialize)]
pub(crate) struct Limit {
    limit: u32,
}

pub(crate) async fn answer(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    JsonBody(reply): JsonBody<Reply>,
) -> Result<Json<Verdict>, ApiError> {
    Ok(Json(engine.study().answer(&scope, &reply).await?))
}

pub(crate) async fn cards(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    Params(Limit { limit }): Params<Limit>,
) -> Result<Json<StudyCards>, ApiError> {
    Ok(Json(engine.study().cards(&scope, limit).await?))
}

pub(crate) async fn judge(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    JsonBody(said): JsonBody<Judgement>,
) -> Result<Json<Verdict>, ApiError> {
    Ok(Json(engine.study().judge(&scope, &said).await?))
}
