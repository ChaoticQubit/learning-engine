use contract::Verdict;
use dioxus::prelude::*;

use crate::event::Event;
use crate::new_id::new_id;
use crate::screens::study::answered::Answered;
use crate::screens::study::focus::take_focus;
use crate::screens::study::more::More;
use crate::screens::study::passage::Passage;
use crate::session::Session;

/// The program cannot tell, so the learner says.
#[component]
pub(crate) fn Unsure(session: Signal<Session>, step: Callback<Event>, verdict: Verdict) -> Element {
    let question = session.read().card().map(|card| card.question);
    let judge = move |knew| {
        step.call(Event::Judge {
            id: new_id(),
            knew,
            taken_ms: 0,
        });
    };
    rsx! {
        Answered { session, solution: verdict.solution.clone() }
        h2 { tabindex: "-1", aria_describedby: "question", onmounted: take_focus, "Were you right?" }
        div { class: "actions",
            button {
                r#type: "button",
                aria_keyshortcuts: "1",
                onclick: move |_| judge(true),
                "I knew it"
                kbd { aria_hidden: "true", "1" }
            }
            button {
                r#type: "button",
                aria_keyshortcuts: "2",
                onclick: move |_| judge(false),
                "I did not"
                kbd { aria_hidden: "true", "2" }
            }
            More {
                button {
                    r#type: "button",
                    aria_keyshortcuts: "3",
                    onclick: move |_| step.call(Event::Skip),
                    "Skip"
                    kbd { aria_hidden: "true", "3" }
                }
            }
        }
        Passage { verdict, question }
    }
}
