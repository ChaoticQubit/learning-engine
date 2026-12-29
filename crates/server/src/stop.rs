use std::io;

/// A wait that ends at Ctrl+C. It listens from the call on, so a signal that
/// comes before the wait starts is not lost.
#[cfg(unix)]
pub(crate) fn on_ctrl_c() -> io::Result<impl Future<Output = ()> + Send + 'static> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut signals = signal(SignalKind::interrupt())?;
    Ok(async move {
        signals.recv().await;
    })
}

#[cfg(windows)]
pub(crate) fn on_ctrl_c() -> io::Result<impl Future<Output = ()> + Send + 'static> {
    let mut signals = tokio::signal::windows::ctrl_c()?;
    Ok(async move {
        signals.recv().await;
    })
}
