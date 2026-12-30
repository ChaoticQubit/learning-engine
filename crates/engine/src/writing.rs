use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::task::{Context, Poll};

use contract::NewQuestion;
use tokio::sync::mpsc::Receiver;

use crate::EngineError;

pub(crate) type Work = Pin<Box<dyn Future<Output = Result<(), EngineError>> + Send>>;

/// The questions of one request, each as soon as it is ready. They are written
/// only while the next one is waited for. Dropped, it stops the model and
/// gives back the turn of the learner.
pub struct Writing {
    work: Option<Work>,
    ready: Receiver<NewQuestion>,
    failed: Option<EngineError>,
}

impl Writing {
    pub(crate) fn new(ready: Receiver<NewQuestion>, work: Work) -> Self {
        Self {
            work: Some(work),
            ready,
            failed: None,
        }
    }

    /// The next question. An error says why no more will come, and `None` that
    /// all are there.
    pub async fn next(&mut self) -> Option<Result<NewQuestion, EngineError>> {
        poll_fn(|context| self.poll_next(context)).await
    }

    /// [`Self::next`] for a caller that is polled itself.
    pub fn poll_next(
        &mut self,
        context: &mut Context<'_>,
    ) -> Poll<Option<Result<NewQuestion, EngineError>>> {
        if let Some(work) = &mut self.work
            && let Poll::Ready(done) = work.as_mut().poll(context)
        {
            self.work = None;
            self.failed = done.err();
        }
        if let Ok(question) = self.ready.try_recv() {
            return Poll::Ready(Some(Ok(question)));
        }
        if self.work.is_some() {
            return Poll::Pending;
        }
        Poll::Ready(self.failed.take().map(Err))
    }
}
