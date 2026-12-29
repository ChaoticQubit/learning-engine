use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use gateway_ocr::OcrError;

/// Lets one call of Vision run at a time. A call that runs too long cannot be
/// stopped, so it keeps the turn until it ends and none piles up behind it.
#[derive(Debug, Default)]
pub(super) struct Turn {
    busy: Mutex<bool>,
    freed: Condvar,
}

struct Held(Arc<Turn>);

impl Drop for Held {
    fn drop(&mut self) {
        *self.0.busy.lock().unwrap_or_else(PoisonError::into_inner) = false;
        self.0.freed.notify_one();
    }
}

impl Turn {
    /// Runs `job` on a thread of its own, and waits no longer than `limit` for
    /// the turn and the job together.
    pub(super) fn run<T: Send + 'static>(
        self: &Arc<Self>,
        limit: Duration,
        job: impl FnOnce() -> Result<T, OcrError> + Send + 'static,
    ) -> Result<T, OcrError> {
        let started = Instant::now();
        let held = self.take(limit)?;
        let (sender, receiver) = mpsc::sync_channel(1);
        let work = move || {
            let result = job();
            drop(held);
            // Nobody listens any more when the caller has given up.
            sender.send(result).ok();
        };
        let spawned = thread::Builder::new().name("vision".to_owned()).spawn(work);
        spawned.map_err(|_| OcrError::Failed)?;
        let answer = receiver.recv_timeout(limit.saturating_sub(started.elapsed()));
        answer.map_err(|error| match error {
            RecvTimeoutError::Timeout => OcrError::TooSlow,
            RecvTimeoutError::Disconnected => OcrError::Failed,
        })?
    }

    fn take(self: &Arc<Self>, limit: Duration) -> Result<Held, OcrError> {
        let busy = self.busy.lock().unwrap_or_else(PoisonError::into_inner);
        let waited = self.freed.wait_timeout_while(busy, limit, |busy| *busy);
        let (mut busy, _) = waited.unwrap_or_else(PoisonError::into_inner);
        if *busy {
            return Err(OcrError::TooSlow);
        }
        *busy = true;
        Ok(Held(Arc::clone(self)))
    }
}
