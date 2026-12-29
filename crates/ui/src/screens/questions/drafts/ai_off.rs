use dioxus::prelude::*;

/// What a learner reads without a model, and the way to look for it again.
#[component]
pub(crate) fn AiOff(looking: bool, again: EventHandler<()>) -> Element {
    let mut looked = use_signal(|| false);
    let said = match (looking, looked()) {
        (true, _) => "Looking for the AI…",
        (false, true) => "Looked again. The AI is still off.",
        (false, false) => "",
    };
    rsx! {
        div { class: "ask",
            p { "The AI is off, so it cannot make questions now." }
            p { "Open Ollama on this computer, with a model in it. Then press Look again." }
            button {
                class: "main",
                r#type: "button",
                onclick: move |_| {
                    looked.set(true);
                    again.call(());
                },
                "Look again"
            }
            p { role: "status", {said} }
            details {
                summary { "Still off?" }
                p { "Close this program and start it again with the model named: add --ollama and the name of the model." }
            }
        }
    }
}
