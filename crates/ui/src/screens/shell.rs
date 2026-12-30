use dioxus::prelude::*;

use crate::place::Place;

const APP_NAME: &str = "Study app";

/// The name, the way to each part of the app, and the screen under them.
#[component]
pub(crate) fn Shell(place: Place, children: Element) -> Element {
    use_hook(|| {
        if let Some(document) = web_sys::window().and_then(|window| window.document()) {
            document.set_title(APP_NAME);
        }
    });
    rsx! {
        header { class: "bar",
            span { class: "brand", {APP_NAME} }
            nav { aria_label: "Main",
                Tab { to: Place::Today, label: "Today", here: matches!(place, Place::Today | Place::Study) }
                Tab { to: Place::Books, label: "Books", here: matches!(place, Place::Books | Place::Book { .. } | Place::Pick | Place::Chosen | Place::Read { .. } | Place::Page { .. } | Place::Passage { .. } | Place::Questions { .. } | Place::Marks { .. }) }
            }
        }
        main { {children} }
    }
}

#[component]
fn Tab(to: Place, label: &'static str, here: bool) -> Element {
    rsx! {
        a {
            class: "tab",
            href: to.address(),
            aria_current: if here { "page" },
            {label}
        }
    }
}
