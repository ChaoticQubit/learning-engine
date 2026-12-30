use dioxus::prelude::*;

use crate::screens::scenery::land::Land;
use crate::screens::scenery::walker::Walker;

/// A low band of land with the learner on the trail, above a plain screen.
#[component]
pub(crate) fn Strip(step: &'static str) -> Element {
    let trail = vec![
        (0.0, 0.78),
        (0.3, 0.74),
        (0.5, 0.79),
        (0.7, 0.73),
        (1.0, 0.76),
    ];
    rsx! {
        div { class: "land strip",
            Land { trail, Walker { class: step } }
        }
    }
}
