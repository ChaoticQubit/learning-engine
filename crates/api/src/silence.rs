use std::io::{Error, ErrorKind};
use std::pin::Pin;
use std::task::{Context, Poll, ready};
use std::time::Duration;

use tokio::time::{Sleep, sleep};

/// How long a caller may neither send nor take what is waited for.
const LONGEST: Duration = Duration::from_secs(30);

/// Measures how long nothing has moved.
#[derive(Default)]
pub(crate) struct Silence(Option<Pin<Box<Sleep>>>);

impl Silence {
    /// Something moved, so the time starts again with the next silence.
    pub(crate) fn broken(&mut self) {
        self.0 = None;
    }

    /// Ready with an error once nothing has moved for [`LONGEST`].
    pub(crate) fn too_long(&mut self, context: &mut Context<'_>) -> Poll<Error> {
        let since = self.0.get_or_insert_with(|| Box::pin(sleep(LONGEST)));
        ready!(since.as_mut().poll(context));
        Poll::Ready(Error::from(ErrorKind::TimedOut))
    }
}
