use contract::BookId;
use dioxus::prelude::*;

use crate::screens::videos::pressed::{Press, Why, use_pressed};
use crate::screens::videos::watched::Watched;
use crate::videos::told::counted;

/// Asks once more for the kept marks that have no question.
#[component]
pub(crate) fn TryAgain(book: BookId, left: u32, watched: Watched) -> Element {
    let (press, failed, busy) = use_pressed(watched);
    rsx! {
        button {
            r#type: "button",
            disabled: busy(),
            onclick: move |_| press.call(Press::Write(book)),
            "Try {counted(left, \"mark\")} again"
        }
        Why { failed }
    }
}
