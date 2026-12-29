use dioxus::prelude::*;

/// The heading of a screen. It takes the focus when the screen appears, so
/// that the keyboard and a screen reader start there.
#[component]
pub(crate) fn Heading(text: String) -> Element {
    rsx! {
        h1 {
            tabindex: "-1",
            onmounted: move |mounted| async move {
                drop(mounted.set_focus(true).await);
            },
            "{text}"
        }
    }
}
