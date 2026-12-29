use dioxus::prelude::*;

/// One book in the list. It only shows, so that a look can replace it.
#[component]
pub(crate) fn BookRow(title: String) -> Element {
    rsx! {
        li { class: "book",
            span { class: "book-title", {title} }
        }
    }
}
