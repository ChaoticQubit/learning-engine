use std::pin::Pin;
use std::task::{Context, Poll, ready};

use axum::body::{Body, Bytes, HttpBody};
use axum::http::{HeaderMap, header};
use axum::response::{IntoResponse, Response};
use contract::{DraftLine, ErrorBody, NewQuestion};
use engine::{EngineError, Writing};
use http_body::Frame;

use crate::error::ApiError;

const LINES: &str = "application/x-ndjson";

/// Whether the caller names lines among what it accepts, and not to refuse them.
pub(crate) fn wants_lines(headers: &HeaderMap) -> bool {
    let accepted = headers.get_all(header::ACCEPT).iter();
    let mut kinds = accepted
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','));
    kinds.any(|kind| {
        let mut parts = kind.split(';').map(str::trim);
        let lines = parts
            .next()
            .is_some_and(|name| name.eq_ignore_ascii_case(LINES));
        lines && !parts.any(refuses)
    })
}

/// Whether a parameter of a kind is the weight zero.
fn refuses(parameter: &str) -> bool {
    let weight = parameter.split_once('=');
    let weight = weight.filter(|(name, _)| name.eq_ignore_ascii_case("q"));
    weight.is_some_and(|(_, weight)| weight.parse().is_ok_and(|weight: f32| weight <= 0.0))
}

type Next = Option<Result<NewQuestion, EngineError>>;

/// The questions as one [`DraftLine`] a line, then the line that ends them.
struct Lines {
    first: Next,
    writing: Writing,
    made: u8,
    ended: bool,
}

impl Lines {
    fn line(&mut self, next: Next) -> DraftLine {
        match next {
            Some(Ok(question)) => {
                self.made = self.made.saturating_add(1);
                DraftLine::Question(question)
            }
            Some(Err(why)) => {
                self.ended = true;
                DraftLine::Error(ErrorBody {
                    code: why.code,
                    message: why.message,
                })
            }
            None => {
                self.ended = true;
                DraftLine::End { made: self.made }
            }
        }
    }
}

impl HttpBody for Lines {
    type Data = Bytes;
    type Error = serde_json::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, serde_json::Error>>> {
        if self.ended {
            return Poll::Ready(None);
        }
        let next = match self.first.take() {
            Some(first) => Some(first),
            None => ready!(self.writing.poll_next(context)),
        };
        let line = serde_json::to_vec(&self.line(next)).map(|mut line| {
            line.push(b'\n');
            Frame::data(Bytes::from(line))
        });
        Poll::Ready(Some(line))
    }

    fn is_end_stream(&self) -> bool {
        self.ended
    }
}

/// Answers once the first question is there, so that a failure before it
/// keeps its status.
pub(crate) async fn in_lines(mut writing: Writing) -> Result<Response, ApiError> {
    let first = match writing.next().await {
        Some(Err(why)) => return Err(why.into()),
        first => first,
    };
    let body = Body::new(Lines {
        first,
        writing,
        made: 0,
        ended: false,
    });
    Ok(([(header::CONTENT_TYPE, LINES)], body).into_response())
}
