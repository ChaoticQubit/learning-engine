use dioxus::prelude::*;

use crate::scenery::light::Light;
use crate::scenery::trail::Spot;

/// The lamp of one stop, with its number, and `here` where the walker is.
#[component]
pub(crate) fn Lamp(spot: Spot, plate: String, light: Light, here: bool) -> Element {
    let (left, top) = spot.shares();
    let here = if here { "here" } else { "" };
    rsx! {
        div { class: "stop {here}", left, top, aria_hidden: "true",
            svg { class: "lamp {light.class()}", view_box: "-14 -41 28 43",
                circle { class: "halo", cy: "-25", r: "26" }
                circle { class: "halo inner", cy: "-25", r: "16" }
                path { class: "post", d: "M0 1v-17M-4 1h8" }
                path { class: "cap", d: "M-6.5 -32L0 -38l6.5 6z" }
                rect { class: "glass", x: "-5.5", y: "-32", width: "11", height: "15", rx: "2" }
                rect { class: "flame", x: "-5.5", y: "-32", width: "11", height: "15", rx: "2" }
                path { class: "post", d: "M-6.5 -17h13" }
            }
            span { class: "plate", "{plate}" }
        }
    }
}
