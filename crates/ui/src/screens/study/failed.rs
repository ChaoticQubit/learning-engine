use dioxus::prelude::*;

use crate::error::BackendError;
use crate::event::Event;
use crate::outgoing::Outgoing;
use crate::pending::{Back, Pending};
use crate::refusal::refusal;
use crate::screens::study::focus::take_focus;
use crate::session::Session;
use crate::study::result::Tone;

/// What was sent got no verdict.
#[component]
pub(crate) fn SendFailed(
    session: Signal<Session>,
    step: Callback<Event>,
    pending: Pending,
    why: BackendError,
) -> Element {
    let overrule = matches!(pending.back, Some(Back::Shown(_)));
    let ruling = matches!(pending.outgoing, Outgoing::Ruling { .. });
    let amend = match &pending.back {
        Some(Back::Shown(shown)) => Tone::of(shown).kept(),
        _ if ruling => "Compare it yourself",
        _ => "Change my answer",
    };
    rsx! {
        div { class: "failed", role: "alert",
            p { {refusal(&why)} }
            div { class: "actions",
                button {
                    class: "main",
                    r#type: "button",
                    onmounted: take_focus,
                    onclick: move |_| step.call(Event::Retry),
                    "Try again"
                }
                if session.read().can_amend() {
                    button { r#type: "button", onclick: move |_| step.call(Event::Amend), {amend} }
                }
                if !overrule && !ruling {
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
