use dioxus::prelude::*;

use crate::scenery::trail::Spot;

/// The house at the end of the trail.
#[component]
pub(crate) fn Hut(spot: Spot) -> Element {
    let (left, top) = (
        format!("{}%", spot.x * 100.0),
        format!("{}%", spot.y * 100.0),
    );
    rsx! {
        span { class: "hut", left, top,
            svg { view_box: "-28 -58 56 58",
            path { class: "wall", d: "M-20 0v-22h40V0z" }
            path { class: "roof", d: "M-27 -20L0 -42l27 22z" }
            path { class: "door", d: "M-5 0v-14H5V0z" }
            rect { class: "window", x: "9", y: "-16", width: "7", height: "7" }
            path { class: "smoke", d: "M14 -40c-4-6 5-8 1-15" }
            }
        }
    }
}
