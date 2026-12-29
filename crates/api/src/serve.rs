use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::middleware::map_request;
use engine::Engine;
use hyper::server::conn::http1;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::server::graceful::GracefulShutdown;
use hyper_util::service::TowerToHyperService;
use tokio::net::TcpListener;
use tokio::sync::Semaphore;
use tokio::time::{sleep, timeout};

use crate::access::Access;
use crate::patient_body::patient;
use crate::patient_stream::PatientStream;
use crate::router::site;

/// How long requests that are running get once the app is told to stop.
const PATIENCE: Duration = Duration::from_secs(10);
/// How long the head of a request may take, also the next one on a connection.
const HEAD_WAIT: Duration = Duration::from_secs(10);
/// Connections held at once, far below the files a program may have open.
const MOST_CONNECTIONS: usize = 64;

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
    let app = site(engine, access, port, screens).layer(map_request(patient));
    let open = GracefulShutdown::new();
    tokio::select! {
        () = stop => (),
        () = take(&listener, app, &open) => (),
    }
    drop(listener);
    _ = timeout(PATIENCE, open.shutdown()).await;
    Ok(())
}

/// Takes connections as long as it is waited for. Those over the most wait
/// with the system until a place is free.
async fn take(listener: &TcpListener, app: Router, open: &GracefulShutdown) {
    let places = Arc::new(Semaphore::new(MOST_CONNECTIONS));
    let mut http = http1::Builder::new();
    http.timer(TokioTimer::new()).header_read_timeout(HEAD_WAIT);
    loop {
        let place = Arc::clone(&places).acquire_owned().await;
        let place = place.expect("the places are never closed");
        let Ok((stream, _)) = listener.accept().await else {
            sleep(Duration::from_millis(100)).await;
            continue;
        };
        let service = TowerToHyperService::new(app.clone());
        let connection = http.serve_connection(TokioIo::new(PatientStream::new(stream)), service);
        let connection = open.watch(connection);
        tokio::spawn(async move {
            _ = connection.await;
            drop(place);
        });
    }
}
