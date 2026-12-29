use std::io::{Error, ErrorKind};
use std::pin::Pin;
use std::task::{Context, Poll, ready};
use std::time::Duration;

use axum::body::{Body, Bytes, HttpBody};
use axum::extract::Request;
use http_body::{Frame, SizeHint};
use tokio::time::{Sleep, sleep};

/// How long a body may send nothing while it is waited for.
const SILENCE: Duration = Duration::from_secs(30);

/// A body that is given up when nothing of it arrives for [`SILENCE`]. One
/// that keeps coming may take as long as it takes.
struct PatientBody {
    body: Body,
    silence: Option<Pin<Box<Sleep>>>,
}

pub(crate) async fn patient(request: Request) -> Request {
    let silence = None;
    request.map(|body| Body::new(PatientBody { body, silence }))
}

impl HttpBody for PatientBody {
    type Data = Bytes;
    type Error = axum::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, axum::Error>>> {
        if let Poll::Ready(frame) = Pin::new(&mut self.body).poll_frame(context) {
            self.silence = None;
            return Poll::Ready(frame);
        }
        let silence = self.silence.get_or_insert_with(|| Box::pin(sleep(SILENCE)));
        ready!(silence.as_mut().poll(context));
        let why = Error::from(ErrorKind::TimedOut);
        Poll::Ready(Some(Err(axum::Error::new(why))))
    }

    fn is_end_stream(&self) -> bool {
        self.body.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.body.size_hint()
    }
}
