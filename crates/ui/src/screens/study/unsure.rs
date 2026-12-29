use contract::Verdict;
use dioxus::prelude::*;

use crate::event::Event;
use crate::new_id::new_id;
use crate::screens::study::compare::Compare;
use crate::screens::study::focus::take_focus;
use crate::session::Session;

/// The program cannot tell, so the learner says.
#[component]
pub(crate) fn Unsure(session: Signal<Session>, step: Callback<Event>, verdict: Verdict) -> Element {
    let said = session.read().said().map(str::to_owned);
    let question = session.read().card().map(|card| card.question);
    let judge = move |knew| {
        step.call(Event::Judge {
            id: new_id(),
            knew,
            taken_ms: 0,
        });
    };
    rsx! {
        h1 { tabindex: "-1", aria_describedby: "question", onmounted: take_focus, "Were you right?" }
        Compare { said, verdict, question }
        div { class: "actions",
            button {
                r#type: "button",
                aria_keyshortcuts: "1",
                onclick: move |_| judge(true),
                "I knew it (1)"
            }
            button {
                r#type: "button",
                aria_keyshortcuts: "2",
                onclick: move |_| judge(false),
                "I did not (2)"
            }
            button {
                r#type: "button",
                aria_keyshortcuts: "3",
                onclick: move |_| step.call(Event::Skip),
                "Skip (3)"
            }
        }
    }
}
