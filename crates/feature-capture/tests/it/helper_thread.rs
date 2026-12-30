use std::future::{Future, poll_fn};
use std::pin::pin;
use std::sync::mpsc;
use std::task::Poll;

use feature_capture::{Capture, Ran};
use tokio::runtime::Builder;
use tokio::task::spawn_blocking;

use crate::world::World;

/// The only helper thread is busy, so a run that makes the book ready there
/// gets no further, and one that does it on the thread that answers does.
#[test]
fn a_book_is_made_ready_beside_the_thread_that_answers() {
    let mut threads = Builder::new_current_thread();
    let runtime = threads.max_blocking_threads(1).build().expect("a runtime");
    runtime.block_on(async {
        let world = World::new().await;
        let (free, until_free) = mpsc::channel::<()>();
        let busy = spawn_blocking(move || until_free.recv());
        let capture = Capture::new(world.parts(world.store.clone(), world.store.clone()));
        let mut run = pin!(capture.run_next());

        let first = poll_fn(|context| Poll::Ready(run.as_mut().poll(context))).await;

        assert!(first.is_pending());
        assert_eq!(world.job().await.progress, None, "the book was made ready");
        free.send(()).expect("the helper thread waits");
        busy.await.expect("it ends").expect("it was freed");
        assert_eq!(run.await.expect("the store answers"), Ran::Done);
    });
}
