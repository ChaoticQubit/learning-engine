use contract::{Grade, Ruling, Verdict};
use dioxus::prelude::*;

use crate::error::BackendError;
use crate::event::Event;
use crate::outgoing::Outgoing;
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
    let ruling = matches!(pending.outgoing, Outgoing::Ruling { .. });
    let amend = match &pending.back {
        Some(Back::Shown(shown)) => keeping(shown),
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

/// The button that gives up saying otherwise than the mark shown.
fn keeping(shown: &Verdict) -> &'static str {
    let ruling = shown.reading.as_ref().map(|reading| reading.ruling);
    match (ruling, shown.grade) {
        (Some(Ruling::Partly), _) => "Keep it as partly right",
        (_, Grade::Good) => "Keep it as right",
        _ => "Keep it as wrong",
    }
}
