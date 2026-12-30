use dioxus::prelude::*;
use wasm_bindgen::JsValue;

use crate::place::Place;
use crate::reading::renamed::renamed;
use crate::screens::address::{Shown, current};
use crate::screens::page::reader::Reader;

/// Names the page that is read in the address, without a step in the history.
/// The address of a passage stays while its own page is read.
pub(crate) fn use_address(reader: Reader) {
    let mut shown = use_context::<Shown>().0;
    use_effect(move || {
        let at = (reader.at)();
        if let Some(place) = renamed(current(), reader.book, at) {
            replace(place);
            shown.set(place);
        }
    });
}

fn replace(place: Place) {
    let history = web_sys::window().and_then(|window| window.history().ok());
    if let Some(history) = history {
        let address = place.address();
        drop(history.replace_state_with_url(&JsValue::NULL, "", Some(&address)));
    }
}
