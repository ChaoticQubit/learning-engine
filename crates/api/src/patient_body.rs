use std::io::{Error, ErrorKind};
use std::mem;
use std::pin::Pin;
use std::task::{Context, Poll, ready};
use std::time::Duration;

use axum::body::{Body, Bytes, HttpBody, to_bytes};
use axum::extract::Request;
use http_body::{Frame, SizeHint};
use tokio::runtime::Handle;
use tokio::time::{Sleep, sleep, timeout};

/// How long a body may send nothing while it is waited for.
const SILENCE: Duration = Duration::from_secs(30);
/// What is still read of a body that nobody wants, in time and in bytes.
const REST_WAIT: Duration = Duration::from_secs(2);
const MOST_REST: u64 = 1 << 20;

/// A body that is given up when nothing of it arrives for [`SILENCE`]. One
/// that keeps coming may take as long as it takes. Dropped before its end, it
/// is read on for a moment: closing a connection on bytes that still arrive
/// would take the answer away from the caller.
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

impl Drop for PatientBody {
    fn drop(&mut self) {
        let rest = self.body.size_hint().exact();
        let short = rest.is_some_and(|rest| rest <= MOST_REST);
        if !short || self.body.is_end_stream() {
            return;
        }
        if let Ok(runtime) = Handle::try_current() {
            let rest = to_bytes(mem::take(&mut self.body), usize::MAX);
            runtime.spawn(timeout(REST_WAIT, rest));
        }
    }
}
