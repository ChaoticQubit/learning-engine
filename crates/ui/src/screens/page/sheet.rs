use std::rc::Rc;

use dioxus::prelude::*;

use crate::screens::page::leaf::Loaded;
use crate::screens::page::mark::Mark;
use crate::screens::page::object_url::use_object_url;
use crate::screens::page::pointer::{scroll_to_text, use_pointer};
use crate::screens::page::reader::Reader;
use crate::screens::page::word_bar::WordBar;

/// The picture of a page with its words laid over it, and its text for those
/// who hear the book.
#[component]
pub(crate) fn Sheet(page: u32, loaded: Rc<Loaded>, label: String) -> Element {
    let reader = use_context::<Reader>();
    let url = use_object_url(&loaded.picture);
    let pointer = use_pointer(reader, page, Rc::clone(&loaded));
    let (over, up) = (pointer.clone(), pointer.clone());
    let (cancel, swiped) = (pointer.clone(), pointer.clone());
    let shown = Rc::clone(&loaded);
    rsx! {
        div {
            id: "sheet-{page}",
            class: "sheet",
            onpointerdown: move |event| pointer.down(&event),
            onpointermove: move |event| over.moved(&event),
            onpointerup: move |event| up.up(&event),
            onpointercancel: move |_| cancel.cancel(),
            ontouchmove: move |event| swiped.swiped(&event),
            oncontextmenu: move |event| event.prevent_default(),
            img {
                src: url,
                alt: label,
                draggable: "false",
                onload: move |_| scroll_to_text(page, &shown),
            }
            Marks { page, loaded: Rc::clone(&loaded) }
            p { class: "unseen", "{loaded.view.text}" }
            WordBar { page, loaded }
        }
    }
}

#[component]
fn Marks(page: u32, loaded: Rc<Loaded>) -> Element {
    let reader = use_context::<Reader>();
    let picked = (reader.picked)().filter(|(on, _)| *on == page);
    let chosen = picked.and_then(|(_, picking)| picking.selection());
    let words = loaded.view.words.iter().enumerate();
    let words = words.filter(|(index, _)| chosen.is_some_and(|chosen| chosen.contains(*index)));
    let sought = (reader.sought)().into_iter().filter(|(on, _)| *on == page);
    rsx! {
        for (index, word) in words {
            Mark { key: "{index}", class: "chosen", place: word.place }
        }
        for (_, place) in sought {
            Mark { class: "sought", place }
        }
    }
}
