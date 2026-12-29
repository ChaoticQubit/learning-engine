use dioxus::prelude::*;

use crate::scenery::mood::Mood;

const SPARKS: [(&str, &str); 4] = [("a", "3.5"), ("b", "5"), ("c", "3.5"), ("d", "5")];

/// The body of the goat and the lantern it carries.
#[component]
pub(crate) fn WickBody(mood: Mood) -> Element {
    rsx! {
        path { class: "tail wool o", d: "M46 98C34 96 26 86 28 76c8 0 18 6 24 14z" }
        path { class: "wool-d o", d: "M70 134h15v42H70zM112 134h15v42h-15z" }
        path { class: "wool o", d: "M50 130h16v46H50zM96 134h16v42H96z" }
        path { class: "hoof", d: "M50 166h16v11H50zM70 167h15v10H70zM96 167h16v10H96zM112 167h15v10h-15z" }
        path { class: "wool o", d: "M42 104C36 88 52 76 66 80C76 68 98 68 106 78C124 72 142 86 138 104C146 118 136 138 120 138C110 148 90 148 82 142C68 150 48 144 46 130C36 126 36 112 42 104z" }
        path { class: "rug o", d: "M64 76q18-9 36 0l3 34q-21 9-42 0z" }
        path { class: "o none pole", d: "M80 74C82 48 74 24 46 26" }
        Lantern {}
        if mood == Mood::Glad {
            for (name, size) in SPARKS {
                circle { key: "{name}", class: "spark {name}", cx: "40", cy: "48", r: size }
            }
        }
    }
}

#[component]
fn Lantern() -> Element {
    rsx! {
        g { class: "lantern",
            circle { class: "gh", cx: "42", cy: "52", r: "34" }
            path { class: "o none pole", d: "M46 26l-2 8" }
            path { class: "hoof", d: "M32 42l11-9 11 9z" }
            rect { class: "gl o", x: "33", y: "42", width: "20", height: "24", rx: "3" }
            rect { class: "gf", x: "35", y: "44", width: "16", height: "20", rx: "2" }
        }
    }
}
