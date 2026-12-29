use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::place::Place;

/// The place the address names, followed as the address changes.
pub(crate) fn use_place() -> Signal<Place> {
    let mut place = use_signal(current);
    let changed = use_callback(move |()| place.set(current()));
    use_hook(move || listen(changed));
    place
}

/// Goes to `place`, which the back button can undo.
pub(crate) fn go(place: Place) {
    if let Some(window) = web_sys::window() {
        drop(window.location().set_hash(&place.address()));
    }
}

fn current() -> Place {
    let hash = web_sys::window().and_then(|window| window.location().hash().ok());
    hash.map_or_else(Place::default, |hash| Place::parse(&hash))
}

/// Listens for as long as the page lives, so the closure is never given back.
fn listen(changed: Callback<()>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let closure = Closure::<dyn FnMut()>::new(move || changed.call(()));
    window.set_onhashchange(Some(closure.as_ref().unchecked_ref()));
    closure.forget();
}
