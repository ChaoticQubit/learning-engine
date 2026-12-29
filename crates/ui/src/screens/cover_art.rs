use dioxus::prelude::*;

use crate::scenery::cover::Cover;

/// The front of a book, for the eye only.
#[component]
pub(crate) fn CoverArt(cover: Cover) -> Element {
    rsx! {
        span { class: "cover", aria_hidden: "true",
            svg { view_box: "0 30 120 110", preserve_aspect_ratio: "xMidYMid slice",
                match cover {
                    Cover::Waves => rsx! { Waves {} },
                    Cover::Lake => rsx! { Lake {} },
                    Cover::Sun => rsx! { Sun {} },
                }
            }
        }
    }
}

#[component]
fn Waves() -> Element {
    rsx! {
        rect { class: "plum", width: "120", height: "180" }
        path { class: "peach w7", d: "M-6 66c24-16 40 14 64 2s36-20 68-6" }
        path { class: "night w6", d: "M-6 82c24-16 42 16 66 3s34-18 66-4" }
        path { class: "cream w5", d: "M-6 97c22-15 44 15 66 3s36-16 66-3" }
        path { class: "night w8", d: "M-6 111c24-14 42 14 66 2s34-14 66-2" }
        path { class: "peach w4", d: "M-6 128c24-13 42 13 66 2s34-13 66-1" }
    }
}

#[component]
fn Lake() -> Element {
    rsx! {
        rect { class: "pine", width: "120", height: "180" }
        circle { class: "sunlight", cx: "84", cy: "68", r: "13" }
        path { class: "deep", d: "M0 104l14-34 9 19 12-39 14 41 9-22 13 35z" }
        rect { class: "water", y: "102", width: "120", height: "78" }
        path { class: "reeds", d: "M12 114h34M60 122h42M20 134h56M74 108h30" }
    }
}

#[component]
fn Sun() -> Element {
    rsx! {
        rect { class: "navy", width: "120", height: "180" }
        path { class: "sand", d: "M18 132a42 42 0 0 1 84 0M34 132a26 26 0 0 1 52 0M60 46v28M22 58l16 26M98 58l-16 26M4 90l20 14M116 90l-20 14M0 134h120" }
    }
}
