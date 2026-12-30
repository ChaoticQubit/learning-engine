use std::rc::Rc;

use dioxus::prelude::*;

use crate::page_name::place_name;
use crate::place::Place;
use crate::screens::icon::{Icon, Picture};
use crate::screens::page::go_to::GoTo;
use crate::screens::page::reader::{Asked, Reader};
use crate::screens::page::sight::BAR;

/// What stays on the screen while a book is read: the way back, the page that
/// is read and the one button that asks for questions about it.
#[component]
pub(crate) fn ReaderBar(labels: Rc<[Option<String>]>, jump: EventHandler<u32>) -> Element {
    let reader = use_context::<Reader>();
    let mut typing = use_signal(|| false);
    let at = (reader.at)();
    let loaded = reader.held.read().get(&at).cloned().and_then(Result::ok);
    let open = reader
        .asked
        .read()
        .as_ref()
        .is_some_and(|asked| asked.page == at);
    rsx! {
        div { id: BAR, class: "reader-bar",
            a { class: "button back", href: Place::Book { book: reader.book }.address(),
                Icon { picture: Picture::On }
                span { class: "back-words", "Back to the book" }
            }
            if typing() {
                GoTo {
                    labels: Rc::clone(&labels),
                    to: move |page| {
                        typing.set(false);
                        jump.call(page);
                    },
                    close: move |()| typing.set(false),
                }
            } else {
                button {
                    class: "where",
                    r#type: "button",
                    title: "Go to a page",
                    onclick: move |_| typing.set(true),
                    "{place_name(at, &labels)}"
                }
            }
            button {
                id: "ask-page",
                class: if open { "make" } else { "make main" },
                r#type: "button",
                aria_disabled: loaded.is_none(),
                onclick: move |_| {
                    if let Some(loaded) = loaded.clone() {
                        reader.ask(Asked { page: at, range: None, write: false, turn: 0, loaded });
                    }
                },
                "Make questions"
            }
        }
    }
}
