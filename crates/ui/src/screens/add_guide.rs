use dioxus::prelude::*;

use crate::scenery::mood::Mood;
use crate::screens::scenery::wick::Wick;

/// Wick beside the adding of a book, with what it thinks of it.
#[component]
pub(crate) fn AddGuide(busy: bool, done: bool) -> Element {
    let (mood, said) = match (busy, done) {
        (true, _) => (Mood::Chewing, "Chewing through it."),
        (false, true) => (Mood::Glad, "All on the trail."),
        (false, false) => (Mood::Idle, "More to carry? Fine."),
    };
    rsx! {
        div { class: "by",
            Wick { mood, plate: "Pet Wick", class: "small" }
            p { class: "bubble side", {said} }
        }
    }
}
