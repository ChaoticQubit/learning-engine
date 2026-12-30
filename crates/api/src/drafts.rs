use axum::Json;
use axum::extract::{Extension, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use contract::{BookId, DraftQuestions, DraftsRequest, ModelState, Scope};
use engine::Engine;

use crate::error::ApiError;
use crate::input::{Ids, JsonBody};
use crate::lines::{in_lines, wants_lines};

/// Proposes questions about a passage of the book. None of them is saved. A
/// caller who accepts lines gets each as soon as it is ready.
pub(crate) async fn propose(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    Ids(book): Ids<BookId>,
    headers: HeaderMap,
    JsonBody(request): JsonBody<DraftsRequest>,
) -> Result<Response, ApiError> {
    if wants_lines(&headers) {
        return in_lines(engine.drafts().write(&scope, book, request).await?).await;
    }
    let questions = engine.drafts().propose(&scope, book, request).await?;
    Ok(Json(DraftQuestions { questions }).into_response())
}

/// Whether a model is there to propose questions.
pub(crate) async fn model(State(engine): State<Engine>) -> Json<ModelState> {
    let ready = engine.drafts().model_is_there().await;
    Json(ModelState { ready })
}
