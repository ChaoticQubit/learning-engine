use dioxus::prelude::*;

use crate::questions::draft::Draft;
use crate::questions::gap::words_of;

/// The words of the passage, to pick the one that becomes the gap.
#[component]
pub(crate) fn GapField(draft: Signal<Draft>) -> Element {
    let text = draft().text;
    rsx! {
        fieldset { class: "gap-words",
            legend { "Pick the word to blank" }
            for (index, word) in words_of(&text).into_iter().enumerate() {
                button {
                    key: "{index}",
                    r#type: "button",
                    aria_pressed: draft().blank == Some(index),
                    onclick: move |_| draft.write().blank = Some(index),
                    "{word}"
                }
            }
        }
    }
}
