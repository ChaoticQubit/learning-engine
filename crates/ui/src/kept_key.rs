use wasm_bindgen::JsValue;
use web_sys::{Storage, Window};

use crate::key::key_in;

const NAME: &str = "key";

/// Moves a key from the address into what the tab keeps, so that a reload has
/// it and the address does not. Says whether there was one.
pub(crate) fn take() -> bool {
    web_sys::window()
        .and_then(|window| moved(&window))
        .is_some()
}

/// The key this tab holds.
pub(crate) fn kept() -> Option<String> {
    storage(&web_sys::window()?)?.get_item(NAME).ok()?
}

fn moved(window: &Window) -> Option<()> {
    let location = window.location();
    let hash = location.hash().ok()?;
    storage(window)?.set_item(NAME, key_in(&hash)?).ok()?;
    let plain = location.pathname().ok()?;
    let history = window.history().ok()?;
    let replaced = history.replace_state_with_url(&JsValue::NULL, "", Some(&plain));
    replaced.ok()
}

fn storage(window: &Window) -> Option<Storage> {
    window.session_storage().ok()?
}
