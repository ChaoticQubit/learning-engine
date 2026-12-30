use dioxus::prelude::*;

use crate::screens::study::answered::Answered;
use crate::session::Session;

/// The reply is saved and the AI has it.
#[component]
pub(crate) fn AiReading(session: Signal<Session>) -> Element {
    rsx! {
        Answered { session }
        div {
            p { class: "waiting", "The AI reads your answer..." }
            progress { aria_hidden: "true" }
        }
    }
}
