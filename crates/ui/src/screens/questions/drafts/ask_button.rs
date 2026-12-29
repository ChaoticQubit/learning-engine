use dioxus::prelude::*;

use crate::questions::offer::Target;
use crate::questions::proposing::Round;
use crate::screens::questions::drafts::asking::{ASK, Asking};
use crate::screens::questions::drafts::wish_fields::WishFields;

/// The one button that asks, with what it asks about said before it and the
/// choices behind it.
#[component]
pub(crate) fn AskButton(asking: Asking, target: Target) -> Element {
    let failed = match &asking.proposing.read().round {
        Round::Failed(why) => Some(why.clone()),
        _ => None,
    };
    rsx! {
        div { class: "ask",
            p { class: "details", {target.about.line()} }
            button {
                id: ASK,
                class: "main",
                r#type: "button",
                onmounted: move |mounted| async move {
                    if asking.proposing.peek().proposals().is_empty() {
                        asking.take_focus(mounted).await;
                    }
                },
                onclick: move |_| asking.propose.call(target),
                {asking.proposing.read().button(target.about)}
            }
            if let Some(why) = (asking.missing)() {
                p { class: "failed", role: "alert", {why} }
            }
            if let Some(why) = failed {
                p { class: "failed", role: "alert", {why} }
            }
            details {
                summary { "Change kinds and number" }
                WishFields { asking }
            }
        }
    }
}
