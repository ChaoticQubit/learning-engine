use dioxus::prelude::*;

use crate::scenery::trail::Spot;

/// A fir, its foot at the shares `x` and `y` of the land.
#[component]
pub(crate) fn Tree(x: f64, y: f64, size: f64) -> Element {
    let (left, top) = Spot { x, y }.shares();
    let width = format!("{}rem", size * 1.375);
    rsx! {
        span { class: "tree", left, top, width,
            svg { view_box: "-11 -33 22 33",
                path { class: "trunk", d: "M0 0v-10" }
                path { d: "M-11 -7L0 -24l11 17z" }
                path { d: "M-9 -17L0 -33l9 16z" }
            }
        }
    }
}
