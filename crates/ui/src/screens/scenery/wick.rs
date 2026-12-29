use dioxus::prelude::*;

use crate::scenery::mood::Mood;
use crate::screens::scenery::wick_body::WickBody;
use crate::screens::scenery::wick_head::WickHead;

/// Wick the goat. Petting it cheers it up for a moment.
#[component]
pub(crate) fn Wick(mood: Mood, plate: &'static str, class: &'static str) -> Element {
    let mut petted = use_signal(|| false);
    let shown = if petted() { Mood::Glad } else { mood };
    let act = if petted() { "react" } else { "" };
    rsx! {
        button {
            r#type: "button",
            class: "wick {class}",
            aria_label: "Pet Wick, the goat: {shown.words()}",
            onclick: move |_| petted.set(true),
            svg {
                class: "goat {shown.class()} {act}",
                view_box: "0 0 200 190",
                "aria-hidden": "true",
                onanimationend: move |event| {
                    if event.animation_name() == "cheer" {
                        petted.set(false);
                    }
                },
                ellipse { class: "shade", cx: "96", cy: "179", rx: "66", ry: "6" }
                g { class: "all",
                    WickBody { mood: shown }
                    WickHead { mood: shown }
                }
            }
            span { class: "plate", {plate} }
        }
    }
}
