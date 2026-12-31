use dioxus::prelude::*;

use crate::book::choice::Choice;
use crate::book::promised::promised;
use crate::place::Place;
use crate::screens::address::go;
use crate::screens::icon::{Icon, Picture};
use crate::screens::practice::Practice;

/// Starts a round on `choice`. `total` is what the program counted for it.
#[component]
pub(crate) fn PractiseButton(choice: Choice, words: String, total: Option<u32>) -> Element {
    let practice = use_context::<Practice>();
    rsx! {
        button {
            class: "main",
            r#type: "button",
            onclick: move |_| {
                practice.choose(choice.clone());
                go(Place::Chosen);
            },
            "{words} "
            if let Some(total) = total {
                span { class: "number", "{promised(total)}" }
            }
            Icon { picture: Picture::Go }
        }
    }
}
