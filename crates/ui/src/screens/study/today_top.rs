use dioxus::prelude::*;

use crate::screens::heading::Heading;

/// The top of Today. It only shows, so that a look can replace it.
#[component]
pub(crate) fn TodayTop(title: String, line: String, action: String, href: String) -> Element {
    rsx! {
        section { class: "top",
            Heading { text: title }
            p { {line} }
            a { class: "button main", href, {action} }
        }
    }
}
