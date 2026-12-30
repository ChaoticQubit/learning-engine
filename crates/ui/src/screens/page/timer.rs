use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// Runs `then` after `wait` milliseconds, and gives what stops it before that.
pub(crate) fn after(wait: i32, then: impl FnOnce() + 'static) -> Option<i32> {
    let window = web_sys::window()?;
    let then = Closure::once_into_js(then);
    let set =
        window.set_timeout_with_callback_and_timeout_and_arguments_0(then.unchecked_ref(), wait);
    set.ok()
}

fn stop(timer: Option<i32>) {
    if let (Some(window), Some(timer)) = (web_sys::window(), timer) {
        window.clear_timeout_with_handle(timer);
    }
}

/// One wait at a time of a part of the screen.
#[derive(Clone, Default)]
pub(crate) struct Timer(Rc<Cell<Option<i32>>>);

impl Timer {
    /// Waits anew, in place of what was waited for.
    pub(crate) fn set(&self, wait: i32, then: impl FnOnce() + 'static) {
        self.stop();
        self.0.set(after(wait, then));
    }

    pub(crate) fn stop(&self) {
        stop(self.0.take());
    }
}

/// A timer that is stopped when its part of the screen goes: what it would run
/// is gone by then.
pub(crate) fn use_timer() -> Timer {
    let timer = use_hook(Timer::default);
    let left = timer.clone();
    use_drop(move || left.stop());
    timer
}
