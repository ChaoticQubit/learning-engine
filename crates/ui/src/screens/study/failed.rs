use dioxus::prelude::*;

use crate::error::BackendError;
use crate::event::Event;
use crate::pending::{Back, Pending};
use crate::refusal::refusal;
use crate::screens::study::focus::take_focus;
use crate::session::Session;

/// What was sent got no verdict.
#[component]
pub(crate) fn SendFailed(
    session: Signal<Session>,
    step: Callback<Event>,
    pending: Pending,
    why: BackendError,
) -> Element {
    let overrule = matches!(pending.back, Some(Back::Shown(_)));
    let amend = if overrule {
        "Keep it as wrong"
    } else {
        "Change my answer"
    };
    rsx! {
        div { class: "failed", role: "alert",
            p { {refusal(&why)} }
            div { class: "actions",
                button {
                    r#type: "button",
                    onmounted: take_focus,
                    onclick: move |_| step.call(Event::Retry),
                    "Try again"
                }
                if session.read().can_amend() {
                    button { r#type: "button", onclick: move |_| step.call(Event::Amend), {amend} }
                }
                if !overrule {
                    button {
                        r#type: "button",
                        onclick: move |_| step.call(Event::Skip),
                        "Leave this question"
                    }
                }
            }
        }
    }
}
