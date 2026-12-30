use dioxus::prelude::*;

use crate::event::Given;

/// The answers to choose from, each with its key.
#[component]
pub(crate) fn Choices(options: Vec<String>, reply: Callback<Given>) -> Element {
    rsx! {
        ol { class: "options",
            for (index, option) in options.into_iter().enumerate() {
                li { key: "{index}",
                    button {
                        r#type: "button",
                        aria_keyshortcuts: "{index + 1}",
                        onclick: move |_| reply.call(Given::Option(index)),
                        kbd { aria_hidden: "true", "{index + 1}" }
                        span { {option} }
                    }
                }
            }
        }
    }
}
