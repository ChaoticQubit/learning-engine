use dioxus::prelude::*;

use crate::scenery::mood::Mood;

/// The head of the goat, with the eyes and the mouth of its mood.
#[component]
pub(crate) fn WickHead(mood: Mood) -> Element {
    rsx! {
        g { class: "head",
            path { class: "horn o", d: "M125 38C122 22 114 10 102 2c17-1 31 11 37 28zM159 38c3-16 11-28 23-36-17-1-31 11-37 28z" }
            path { class: "ear-l wool-d o", d: "M124 46C112 36 98 38 92 48c8 10 22 12 31 8z" }
            path { class: "ear-r wool-d o", d: "M160 46c12-10 26-8 32 2-8 10-22 12-31 8z" }
            path { class: "wool-d o", d: "M131 96q1 24 12 34q9-10 10-34z" }
            path { class: "wool o", d: "M120 40Q142 24 164 40Q171 62 162 88Q142 108 122 88Q113 62 120 40z" }
            path { class: "wool o", d: "M126 38q6-9 14-4q8-7 18 4q-8 8-16 3q-9 5-16-3z" }
            Eyes { mood }
            Mouth { mood }
        }
    }
}

#[component]
fn Eyes(mood: Mood) -> Element {
    match mood {
        Mood::Glad => rsx! { path { class: "o none", d: "M124 60q6-8 12 0M148 60q6-8 12 0" } },
        Mood::Asleep => rsx! { path { class: "o none", d: "M124 60q6 6 12 0M148 60q6 6 12 0" } },
        Mood::Sad => rsx! {
            path { class: "o none", d: "M122 52l10-5M162 52l-10-5" }
            circle { class: "dot", cx: "130", cy: "62", r: "4" }
            circle { class: "dot", cx: "154", cy: "62", r: "4" }
        },
        Mood::Idle | Mood::Chewing => rsx! {
            g { class: "blink",
                circle { class: "dot", cx: "130", cy: "59", r: "4.8" }
                circle { class: "dot", cx: "154", cy: "59", r: "4.8" }
            }
        },
    }
}

#[component]
fn Mouth(mood: Mood) -> Element {
    let (kind, shape) = match mood {
        Mood::Glad => ("tongue o", "M133 87q9 13 18 0z"),
        Mood::Sad => ("o none", "M135 92q7-6 14 0"),
        Mood::Idle | Mood::Chewing | Mood::Asleep => ("o none", "M135 88q7 5 14 0"),
    };
    rsx! {
        g { class: "jaw",
            ellipse { class: "muzzle", cx: "142", cy: "82", rx: "17", ry: "12.5" }
            path { class: kind, d: shape }
        }
        path { class: "dot", d: "M135 76q3-3 5 0q-2 4-5 0zM144 76q3-3 5 0q-3 4-5 0z" }
        if mood == Mood::Chewing {
            path { class: "page o", d: "M140 90l34-6 8 32-36 6-4-9 5-5-6-6z" }
        }
    }
}
