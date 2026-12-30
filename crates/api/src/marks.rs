use axum::Json;
use axum::extract::{Extension, State};
use axum::http::StatusCode;
use axum::routing::{MethodRouter, post};
use contract::{HighlightId, Mark, MarkState, Scope};
use engine::Engine;

use crate::error::ApiError;
use crate::input::{Ids, OwnBook, SaidJson};

pub(crate) async fn of_book(
    State(engine): State<Engine>,
    OwnBook(scope, book): OwnBook,
) -> Result<Json<Vec<Mark>>, ApiError> {
    Ok(Json(engine.videos()?.marks(&scope, book).await?))
}

/// Keeps or removes one mark.
pub(crate) fn one(state: MarkState) -> MethodRouter<Engine> {
    post(
        move |State(engine): State<Engine>,
              Extension(scope): Extension<Scope>,
              Ids(mark): Ids<HighlightId>,
              _: SaidJson| async move {
            engine.videos()?.set_mark(&scope, mark, state).await?;
            Ok::<_, ApiError>(StatusCode::NO_CONTENT)
        },
    )
}

/// Keeps or removes every mark of a book that still waits.
pub(crate) fn all(state: MarkState) -> MethodRouter<Engine> {
    post(
        move |State(engine): State<Engine>, OwnBook(scope, book): OwnBook, _: SaidJson| async move {
            let videos = engine.videos()?;
            videos.set_waiting_marks(&scope, book, state).await?;
            Ok::<_, ApiError>(StatusCode::NO_CONTENT)
        },
    )
}
