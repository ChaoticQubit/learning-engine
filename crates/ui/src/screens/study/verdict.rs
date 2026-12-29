use contract::{Grade, Verdict};
use dioxus::prelude::*;

use crate::event::Event;
use crate::screens::study::compare::Compare;
use crate::screens::study::focus::take_focus;
use crate::session::Session;

/// How the reply went.
#[component]
pub(crate) fn Shown(session: Signal<Session>, step: Callback<Event>, verdict: Verdict) -> Element {
    let said = session.read().said().map(str::to_owned);
    let is_last = session.read().outcomes().len() + 1 == session.read().total();
    let (class, title) = match verdict.grade {
        Grade::Good => ("good", "Right"),
        Grade::Again | Grade::Unsure => ("bad", "Not right"),
    };
    let next = if is_last { "Finish" } else { "Next question" };
    rsx! {
        h1 { class, {title} }
        Compare { said, verdict }
        div { class: "actions",
            button {
                class: "main",
                r#type: "button",
                onmounted: take_focus,
                onclick: move |_| step.call(Event::Next),
                {next}
            }
        }
    }
}
