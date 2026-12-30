use std::rc::Rc;

use contract::BookId;
use dioxus::prelude::*;

use crate::screens::videos::look_over::Found;
use crate::screens::videos::pressed::{Press, Why, use_pressed};
use crate::screens::videos::watched::Watched;
use crate::videos::look::{Said, going, not_sure_left};

/// The one button at the end, gone when there is nothing to ask about.
#[component]
pub(crate) fn MakeButton(
    book: BookId,
    found: Rc<Found>,
    said: Signal<Said>,
    watched: Watched,
) -> Element {
    let (press, failed, busy) = use_pressed(watched);
    let none = going(&found.marks, &said.read()).is_empty();
    let undecided = not_sure_left(&found.marks, &said.read());
    if none {
        return rsx! {};
    }
    rsx! {
        div { class: "make",
            button {
                class: "main",
                r#type: "button",
                disabled: busy(),
                onclick: move |_| {
                    let said = said.peek().clone();
                    press.call(Press::Make(book, Rc::clone(&found), said));
                },
                "Make the questions"
            }
            if undecided > 0 {
                p { class: "quiet", "{undecided} not decided. It stays for later." }
            }
            Why { failed }
        }
    }
}
