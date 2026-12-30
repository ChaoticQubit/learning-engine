use js_sys::Promise;
use js_sys::futures::JsFuture;

/// Waits `ms` milliseconds.
pub(crate) async fn pause(ms: i32) {
    let waited = Promise::new(&mut |done, _| {
        if let Some(window) = web_sys::window() {
            let set = window.set_timeout_with_callback_and_timeout_and_arguments_0(&done, ms);
            debug_assert!(set.is_ok(), "a window sets timers");
        }
    });
    drop(JsFuture::from(waited).await);
}
