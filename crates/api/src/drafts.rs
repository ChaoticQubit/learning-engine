use axum::Json;
use axum::extract::{Extension, State};
use contract::{BookId, DraftQuestions, DraftsRequest, ModelState, Scope};
use engine::Engine;

use crate::error::ApiError;
use crate::input::{Ids, JsonBody};

/// Proposes questions about a passage of the book. None of them is saved.
pub(crate) async fn propose(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    Ids(book): Ids<BookId>,
    JsonBody(request): JsonBody<DraftsRequest>,
) -> Result<Json<DraftQuestions>, ApiError> {
    let questions = engine.drafts().propose(&scope, book, request).await?;
    Ok(Json(DraftQuestions { questions }))
}

/// Whether a model is there to propose questions.
pub(crate) async fn model(State(engine): State<Engine>) -> Json<ModelState> {
    let ready = engine.drafts().model_is_there().await;
    Json(ModelState { ready })
}
