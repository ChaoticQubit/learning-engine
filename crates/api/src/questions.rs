use axum::Json;
use axum::extract::{Extension, State};
use axum::http::StatusCode;
use axum::routing::{MethodRouter, post};
use contract::{BookId, BookQuestions, NewQuestion, QuestionCard, QuestionId, Scope};
use engine::Engine;

use crate::error::ApiError;
use crate::input::{Ids, JsonBody, SaidJson};

pub(crate) async fn of_book(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    Ids(book): Ids<BookId>,
) -> Result<Json<BookQuestions>, ApiError> {
    Ok(Json(engine.questions().of_book(&scope, book).await?))
}

pub(crate) async fn add(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    JsonBody(new): JsonBody<NewQuestion>,
) -> Result<Json<QuestionCard>, ApiError> {
    Ok(Json(engine.questions().add(&scope, new).await?))
}

/// What a learner says about a question, with no body to say it in.
#[derive(Clone, Copy)]
pub(crate) enum Decision {
    Accept,
    Reject,
    Restore,
}

pub(crate) fn decides(decision: Decision) -> MethodRouter<Engine> {
    post(
        move |State(engine): State<Engine>,
              Extension(scope): Extension<Scope>,
              Ids(id): Ids<QuestionId>,
              _: SaidJson| async move { decide(engine, scope, id, decision).await },
    )
}

async fn decide(
    engine: Engine,
    scope: Scope,
    id: QuestionId,
    decision: Decision,
) -> Result<StatusCode, ApiError> {
    let questions = engine.questions();
    match decision {
        Decision::Accept => questions.accept(&scope, id).await?,
        Decision::Reject => questions.reject(&scope, id).await?,
        Decision::Restore => questions.restore(&scope, id).await?,
    }
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn replace(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    Ids(old): Ids<QuestionId>,
    JsonBody(new): JsonBody<NewQuestion>,
) -> Result<Json<QuestionCard>, ApiError> {
    Ok(Json(engine.questions().replace(&scope, old, new).await?))
}
