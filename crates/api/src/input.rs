use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::{Extension, FromRequest, FromRequestParts, Path, Query, Request};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode, header};
use contract::{BookId, Code, Scope};
use engine::{LARGEST_BOOK, LARGEST_VIDEO};
use serde::de::DeserializeOwned;

use crate::error::ApiError;

/// The ids in the path. One that does not parse names nothing.
pub(crate) struct Ids<T>(pub(crate) T);

impl<T: DeserializeOwned + Send, S: Send + Sync> FromRequestParts<S> for Ids<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let path = Path::<T>::from_request_parts(parts, state).await;
        path.map(|Path(ids)| Self(ids))
            .map_err(|_| ApiError::not_found())
    }
}

/// Whose request it is and the book its path names.
pub(crate) struct OwnBook(pub(crate) Scope, pub(crate) BookId);

impl<S: Send + Sync> FromRequestParts<S> for OwnBook {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let scope = Extension::<Scope>::from_request_parts(parts, state).await;
        let Extension(scope) = scope.map_err(|_| ApiError::not_found())?;
        let Ids(book) = Ids::from_request_parts(parts, state).await?;
        Ok(Self(scope, book))
    }
}

/// The values after the `?`.
pub(crate) struct Params<T>(pub(crate) T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequestParts<S> for Params<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let query = Query::<T>::from_request_parts(parts, state).await;
        let why = "the values after the ? are not what this route takes";
        query
            .map(|Query(values)| Self(values))
            .map_err(|_| ApiError::bad_request(why))
    }
}

/// A JSON body. A page of another website cannot send one without asking.
pub(crate) struct JsonBody<T>(pub(crate) T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for JsonBody<T> {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, ApiError> {
        expect_kind(request.headers(), "application/json")?;
        let bytes = whole(request, state).await?;
        let why = "the body is not what this route takes";
        let value = serde_json::from_slice(&bytes);
        value.map(Self).map_err(|_| ApiError::bad_request(why))
    }
}

/// For a POST that has no body and still has to say it is JSON.
pub(crate) struct SaidJson;

impl<S: Send + Sync> FromRequestParts<S> for SaidJson {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, ApiError> {
        expect_kind(&parts.headers, "application/json").map(|()| Self)
    }
}

/// The file of a book, refused before it is read when it says it is too large.
pub(crate) struct PdfBody(pub(crate) Arc<[u8]>);

impl<S: Send + Sync> FromRequest<S> for PdfBody {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, ApiError> {
        expect_kind(request.headers(), "application/pdf")?;
        refuse_said_over(request.headers(), LARGEST_BOOK as u64)?;
        let bytes = whole(request, state).await?;
        Ok(Self(Arc::from(&bytes[..])))
    }
}

/// The file of a video as it arrives, none of it read yet. Refused when it
/// says it is too large.
pub(crate) struct VideoBody(pub(crate) Body);

impl<S: Send + Sync> FromRequest<S> for VideoBody {
    type Rejection = ApiError;

    async fn from_request(request: Request, _: &S) -> Result<Self, ApiError> {
        let headers = request.headers();
        expect_kind(headers, "video/mp4").or_else(|_| expect_kind(headers, "video/quicktime"))?;
        refuse_said_over(headers, LARGEST_VIDEO)?;
        Ok(Self(request.into_body()))
    }
}

fn refuse_said_over(headers: &HeaderMap, most: u64) -> Result<(), ApiError> {
    let said = headers.get(header::CONTENT_LENGTH);
    let said = said.and_then(|length| length.to_str().ok()?.parse::<u64>().ok());
    match said.is_some_and(|length| length > most) {
        true => Err(too_large()),
        false => Ok(()),
    }
}

/// Refuses any other `content-type` than `kind`, whatever follows the `;`.
fn expect_kind(headers: &HeaderMap, kind: &str) -> Result<(), ApiError> {
    let given = headers.get(header::CONTENT_TYPE);
    let given = given.and_then(|value| value.to_str().ok()?.split(';').next());
    if given.is_some_and(|given| given.trim().eq_ignore_ascii_case(kind)) {
        return Ok(());
    }
    let status = StatusCode::UNSUPPORTED_MEDIA_TYPE;
    let why = format!("the content type must be {kind}");
    Err(ApiError::new(status, Code::WrongContentType, &why))
}

/// The body up to the limit of its route.
async fn whole<S: Send + Sync>(request: Request, state: &S) -> Result<Bytes, ApiError> {
    let bytes = Bytes::from_request(request, state).await;
    bytes.map_err(|why| match why.status() {
        StatusCode::PAYLOAD_TOO_LARGE => too_large(),
        _ => ApiError::bad_request("the body did not arrive"),
    })
}

fn too_large() -> ApiError {
    let status = StatusCode::PAYLOAD_TOO_LARGE;
    ApiError::new(status, Code::TooLarge, "the body is too large")
}
