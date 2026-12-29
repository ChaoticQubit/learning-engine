use dioxus::prelude::*;

/// The reply is saved and the AI has it.
#[component]
pub(crate) fn AiReading(said: Option<String>) -> Element {
    rsx! {
        if let Some(said) = said {
            dl { class: "compare",
                dt { "You said" }
                dd { {said} }
            }
        }
        p { class: "waiting", "The AI reads your answer..." }
    }
}
