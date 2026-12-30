use std::future::{Future, poll_fn};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::Pin;
use std::task::Poll;

use crate::report::{FailedCase, FailedCases, Why};

/// A case at work.
pub type Running<E = Why> = Pin<Box<dyn Future<Output = Result<(), E>> + Send>>;

/// One behaviour that must hold, under its name, run on what it is given.
pub type Case<Given, E = Why> = (&'static str, fn(Given) -> Running<E>);

/// A [`Case`], for the [`cases`](crate::cases) macro.
pub fn case<Given, E>(name: &'static str, run: fn(Given) -> Running<E>) -> Case<Given, E> {
    (name, run)
}

/// Makes a list of the [`Case`] of each function, under the name of the
/// function.
#[macro_export]
macro_rules! cases {
    ($($case:ident),+ $(,)?) => {
        vec![$($crate::case(
            stringify!($case),
            |given| Box::pin($case(given)),
        )),+]
    };
}

/// Runs one case and says why it failed, if it did. A panic fails this case
/// alone.
async fn tried<E: Into<String>>(
    name: &'static str,
    mut run: Pin<Box<impl Future<Output = Result<(), E>> + ?Sized>>,
) -> Option<FailedCase> {
    let outcome = poll_fn(|context| {
        catch_unwind(AssertUnwindSafe(|| run.as_mut().poll(context)))
            .map(|polled| polled.map(|outcome| outcome.map_err(Into::into)))
            .unwrap_or_else(|_| Poll::Ready(Err("the case panicked".to_owned())))
    })
    .await;
    outcome.err().map(|why| FailedCase { name, why })
}

/// Runs every case on something fresh from `open`, and says which failed and
/// why, all of them.
pub async fn check_each<C, G, F, E>(
    cases: impl IntoIterator<Item = (&'static str, C)>,
    mut open: impl AsyncFnMut() -> G,
    mut start: impl FnMut(C, G) -> Pin<Box<F>>,
) -> Result<(), FailedCases>
where
    F: Future<Output = Result<(), E>> + ?Sized,
    E: Into<String>,
{
    let mut failed = Vec::new();
    for (name, case) in cases {
        let run = start(case, open().await);
        failed.extend(tried(name, run).await);
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(FailedCases(failed))
    }
}
