use contract::Rect;
use dioxus::prelude::*;

/// A box laid over the picture, placed in parts of the page. With `show` the
/// page is scrolled so that it is seen.
#[component]
pub(crate) fn Mark(class: &'static str, place: Rect, #[props(default)] show: bool) -> Element {
    rsx! {
        div {
            class,
            aria_hidden: "true",
            left: "{place.left() * 100.0}%",
            top: "{place.top() * 100.0}%",
            width: "{(place.right() - place.left()) * 100.0}%",
            height: "{(place.bottom() - place.top()) * 100.0}%",
            onmounted: move |mounted| async move {
                if show {
                    drop(mounted.scroll_to(ScrollBehavior::Instant).await);
                }
            },
        }
    }
}
