use dioxus::prelude::*;

use crate::scenery::trail::Spot;

/// The learner on the trail, at `spot` or where the class puts them.
#[component]
pub(crate) fn Walker(class: &'static str, spot: Option<Spot>) -> Element {
    let (left, top) = spot.map(Spot::shares).unzip();
    rsx! {
        div { class: "walker {class}", left, top, aria_hidden: "true",
            svg { class: "bob", view_box: "-14 -44 32 46",
                path { class: "cane", d: "M12 -17L15 1" }
                path { class: "leg", d: "M0 -12L-4 0M1 -12L6 0" }
                rect { class: "pack", x: "-10", y: "-27", width: "8", height: "13", rx: "3" }
                path { class: "coat", d: "M-4 -28h7a3 3 0 0 1 3 3l1 13H-4z" }
                path { class: "arm", d: "M2 -23l9 5" }
                circle { class: "skin", cx: "2", cy: "-33", r: "5" }
                path { class: "hat", d: "M-6 -35h16M-2 -35c0-6 8-6 8 0z" }
            }
        }
    }
}
