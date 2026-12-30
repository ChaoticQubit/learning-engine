use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{MethodRouter, post};
use contract::MarkQuestions;
use engine::Engine;

use crate::error::ApiError;
use crate::input::{OwnBook, SaidJson};

/// What a learner asks about the questions of the kept marks of a book: to
/// write them for every mark that has none, or to stop.
#[derive(Clone, Copy)]
pub(crate) enum Wish {
    Start,
    Stop,
}

pub(crate) fn asks(wish: Wish) -> MethodRouter<Engine> {
    post(
        move |State(engine): State<Engine>, OwnBook(scope, book): OwnBook, _: SaidJson| async move {
            let writer = engine.mark_writer()?;
            match wish {
                Wish::Start => writer.start(&scope, book).await?,
                Wish::Stop => writer.stop(&scope, book).await?,
            }
            Ok::<_, ApiError>(StatusCode::NO_CONTENT)
        },
    )
}

pub(crate) async fn progress(
    State(engine): State<Engine>,
    OwnBook(scope, book): OwnBook,
) -> Result<Json<MarkQuestions>, ApiError> {
    Ok(Json(engine.mark_writer()?.progress(&scope, book).await?))
}
