use contract::Rect;
use dioxus::prelude::*;

/// A box laid over the picture, placed in parts of the page.
#[component]
pub(crate) fn Mark(class: &'static str, place: Rect) -> Element {
    rsx! {
        div {
            class,
            aria_hidden: "true",
            left: "{place.left() * 100.0}%",
            top: "{place.top() * 100.0}%",
            width: "{(place.right() - place.left()) * 100.0}%",
            height: "{(place.bottom() - place.top()) * 100.0}%",
        }
    }
}
