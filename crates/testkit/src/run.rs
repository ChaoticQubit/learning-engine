use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// Runs a future that never waits for anything, as those of a store in memory
/// or on this machine. Panics when it does wait, so it is for tests.
pub fn run<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future waits for something"),
    }
}
