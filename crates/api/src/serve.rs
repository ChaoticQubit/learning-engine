use std::future::{Future, IntoFuture, pending};
use std::io;
use std::path::PathBuf;
use std::time::Duration;

use engine::Engine;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::time::sleep;

use crate::access::Access;
use crate::router::site;

/// How long requests that are running get once the app is told to stop.
const PATIENCE: Duration = Duration::from_secs(10);

/// Serves [`site`] on `listener` until `stop` ends. A request that is still
/// running after [`PATIENCE`] goes on until the runtime of the caller ends.
pub async fn serve(
    listener: TcpListener,
    engine: Engine,
    access: impl Access,
    screens: Option<PathBuf>,
    stop: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    let port = listener.local_addr()?.port();
    let app = site(engine, access, port, screens);
    let (tell, told) = oneshot::channel();
    let stop = async move {
        stop.await;
        _ = tell.send(());
    };
    let serving = axum::serve(listener, app).with_graceful_shutdown(stop);
    tokio::select! {
        ended = serving.into_future() => ended,
        () = out_of_patience(told) => Ok(()),
    }
}

async fn out_of_patience(told: oneshot::Receiver<()>) {
    match told.await {
        Ok(()) => sleep(PATIENCE).await,
        Err(_) => pending().await,
    }
}
