use dioxus::prelude::*;

/// What is rarely wanted, behind one control that the keyboard opens too. It
/// starts `open` when the focus is to go to something inside.
#[component]
pub(crate) fn More(#[props(default)] open: bool, children: Element) -> Element {
    let open = use_hook(|| open);
    rsx! {
        details { class: "more", open,
            summary { "More" }
            div { class: "actions", {children} }
        }
    }
}
