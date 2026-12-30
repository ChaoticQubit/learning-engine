use std::time::Duration;

use engine::{EngineError, Ran};
use tokio::time::sleep;

/// How long to wait when the store does not answer.
const BROKEN: Duration = Duration::from_secs(10);

/// One kind of work that is done for as long as the program runs.
pub(crate) struct Chore {
    /// How long to wait when there is nothing to do.
    pub(crate) idle: Duration,
    /// Said before why one piece of work failed.
    pub(crate) failed: &'static str,
    /// Said before why none can be done now.
    pub(crate) broken: &'static str,
}

impl Chore {
    /// Takes one piece of work after another with `next`.
    pub(crate) async fn keep_on<F>(self, mut next: impl FnMut() -> F)
    where
        F: Future<Output = Result<Ran, EngineError>>,
    {
        loop {
            match next().await {
                Ok(Ran::Done | Ran::Stopped) => {}
                Ok(Ran::Nothing | Ran::Lost) => sleep(self.idle).await,
                Ok(Ran::Failed(why)) => eprintln!("{}: {why}", self.failed),
                Err(why) => {
                    eprintln!("{}: {}", self.broken, why.message);
                    sleep(BROKEN).await;
                }
            }
        }
    }
}
