use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::kept_key;
use crate::place::Place;

/// The place the screens show, for one that changes the address by itself.
#[derive(Clone, Copy)]
pub(crate) struct Shown(pub(crate) Signal<Place>);

/// The place the address names, followed as the address changes.
pub(crate) fn use_place() -> Signal<Place> {
    let mut place = use_signal(current);
    use_context_provider(|| Shown(place));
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

/// The place in the address itself, which a link changes before the screens
/// hear of it.
pub(crate) fn current() -> Place {
    let hash = web_sys::window().and_then(|window| window.location().hash().ok());
    hash.map_or_else(Place::default, |hash| Place::parse(&hash))
}

/// A new key in the address starts the screens again with it.
fn follow(changed: Callback<()>) {
    if !kept_key::take() {
        changed.call(());
    } else if let Some(window) = web_sys::window() {
        drop(window.location().reload());
    }
}

/// Listens for as long as the page lives, so the closure is never given back.
fn listen(changed: Callback<()>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let closure = Closure::<dyn FnMut()>::new(move || follow(changed));
    window.set_onhashchange(Some(closure.as_ref().unchecked_ref()));
    closure.forget();
}
