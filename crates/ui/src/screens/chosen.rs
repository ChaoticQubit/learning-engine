use dioxus::prelude::*;

use crate::place::Place;

/// What stands at the end of a round.
#[component]
pub(crate) fn AfterRound() -> Element {
    rsx! {
        a { class: "button main", href: Place::Today.address(), "Back to Today" }
    }
}
