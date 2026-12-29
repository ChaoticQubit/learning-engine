use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::request::Parts;
use axum::middleware::Next;
use axum::response::Response;
use contract::Scope;

use crate::error::ApiError;

/// Says whose data a request is for. Every route asks, and there is no default.
pub trait Access: Send + Sync + 'static {
    fn scope(&self, request: &Parts) -> Result<Scope, Refused>;
}

/// The request is from nobody who may use the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

/// Gives the route the [`Scope`] of the request, or answers for it.
pub(crate) async fn require(
    State(access): State<Arc<dyn Access>>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let (mut parts, body) = request.into_parts();
    let scope = access
        .scope(&parts)
        .map_err(|Refused| ApiError::not_allowed())?;
    parts.extensions.insert(scope);
    Ok(next.run(Request::from_parts(parts, body)).await)
}
