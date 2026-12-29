use dioxus::prelude::*;

/// One book in the list. It only shows, so that a look can replace it.
#[component]
pub(crate) fn BookRow(title: String, href: String) -> Element {
    rsx! {
        li { class: "book",
            span { class: "book-title", {title.clone()} }
            a { class: "button", href, aria_label: "Open {title}", "Open" }
        }
    }
}
