use dioxus::prelude::*;

/// What is rarely wanted, behind one control that the keyboard opens too.
#[component]
pub(crate) fn More(children: Element) -> Element {
    rsx! {
        details { class: "more",
            summary { "More" }
            div { class: "actions", {children} }
        }
    }
}
