use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use contract::{Code, ErrorBody};
use engine::EngineError;

/// Every failure leaves as a status and an [`ErrorBody`].
pub(crate) struct ApiError {
    status: StatusCode,
    body: ErrorBody,
}

impl ApiError {
    pub(crate) fn new(status: StatusCode, code: Code, message: &str) -> Self {
        let message = message.to_owned();
        Self {
            status,
            body: ErrorBody { code, message },
        }
    }

    pub(crate) fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, Code::NotFound, "not found")
    }

    pub(crate) fn not_allowed() -> Self {
        let why = "you may not use this app";
        Self::new(StatusCode::UNAUTHORIZED, Code::NotAllowed, why)
    }

    /// The request was read, and the app will not do it.
    pub(crate) fn refused(message: &str) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, Code::Refused, message)
    }

    pub(crate) fn bad_request(message: &str) -> Self {
        Self::new(StatusCode::BAD_REQUEST, Code::BadRequest, message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(self.body)).into_response()
    }
}

impl From<EngineError> for ApiError {
    fn from(why: EngineError) -> Self {
        Self {
            status: status(why.code),
            body: ErrorBody {
                code: why.code,
                message: why.message,
            },
        }
    }
}

fn status(code: Code) -> StatusCode {
    match code {
        Code::NotFound => StatusCode::NOT_FOUND,
        Code::Refused | Code::Locked | Code::NotReadable => StatusCode::UNPROCESSABLE_ENTITY,
        Code::OutOfDate => StatusCode::CONFLICT,
        Code::TooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        Code::BadFile | Code::BadRequest => StatusCode::BAD_REQUEST,
        Code::WrongContentType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
        Code::NotAllowed => StatusCode::UNAUTHORIZED,
        Code::Unavailable | Code::NoModel => StatusCode::SERVICE_UNAVAILABLE,
        Code::Internal | Code::Unknown => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub(crate) async fn no_route() -> ApiError {
    ApiError::not_found()
}

pub(crate) async fn no_method() -> ApiError {
    let why = "this path does not take that method";
    ApiError::new(StatusCode::METHOD_NOT_ALLOWED, Code::BadRequest, why)
}
