use std::collections::VecDeque;
use std::sync::Arc;

use tokio::task::{JoinHandle, spawn_blocking};

use crate::halt::Halt;

/// Workers of a job: the learner's own requests go first.
const WORKERS: usize = 2;

/// Work on items in their order, at most two at once, on blocking threads. The
/// results come in the order of the items.
pub(crate) struct Two<I, T> {
    rest: std::vec::IntoIter<I>,
    running: VecDeque<JoinHandle<T>>,
    work: Arc<dyn Fn(I) -> T + Send + Sync>,
}

impl<I: Send + 'static, T: Send + 'static> Two<I, T> {
    pub(crate) fn new(items: Vec<I>, work: impl Fn(I) -> T + Send + Sync + 'static) -> Self {
        Self {
            rest: items.into_iter(),
            running: VecDeque::new(),
            work: Arc::new(work),
        }
    }

    pub(crate) async fn next(&mut self) -> Result<Option<T>, Halt> {
        while self.running.len() < WORKERS {
            let Some(item) = self.rest.next() else { break };
            let work = self.work.clone();
            self.running.push_back(spawn_blocking(move || work(item)));
        }
        match self.running.pop_front() {
            Some(running) => running.await.map(Some).map_err(Halt::crashed),
            None => Ok(None),
        }
    }
}
