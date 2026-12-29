use dioxus::prelude::*;

/// One book in the list. It only shows, so that a look can replace it.
#[component]
pub(crate) fn BookRow(title: String, href: String, questions: String) -> Element {
    rsx! {
        li { class: "book",
            span { class: "book-title", {title.clone()} }
            div { class: "book-links",
                a { class: "button", href, aria_label: "Open {title}", "Open" }
                a { class: "button", href: questions, aria_label: "Questions of {title}", "Questions" }
            }
        }
    }
}
