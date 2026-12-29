use dioxus::prelude::*;

use crate::event::Event;
use crate::new_id::new_id;

/// The buttons with which the learner says otherwise than the mark.
#[component]
pub(crate) fn LastWord(step: Callback<Event>, right: bool, wrong: bool) -> Element {
    rsx! {
        if right {
            button {
                r#type: "button",
                onclick: move |_| step.call(Event::Overrule { id: new_id(), taken_ms: 0 }),
                "I was right"
            }
        }
        if wrong {
            button {
                r#type: "button",
                onclick: move |_| step.call(Event::Concede { id: new_id(), taken_ms: 0 }),
                "I was wrong"
            }
        }
    }
}
