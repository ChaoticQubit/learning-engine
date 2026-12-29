use std::rc::Rc;

use contract::{BookId, Rect};
use dioxus::prelude::*;

use crate::picking::Picking;
use crate::screens::page::leaf::Loaded;
use crate::screens::page::mark::Mark;
use crate::screens::page::object_url::use_object_url;
use crate::screens::page::pointer::{Pointer, scroll_to_text};
use crate::screens::page::sought::SoughtMarks;
use crate::screens::page::turning::use_keys;

const HELP: &str = "Words of the page. Arrows move by a word, Shift and arrows change \
    the length, Enter makes a question, Page Up and Page Down turn the page.";

/// The picture of the page with its words laid over it.
#[component]
pub(crate) fn Words(
    loaded: Rc<Loaded>,
    book: BookId,
    page: u32,
    count: u32,
    label: String,
    picking: Signal<Picking>,
    boxes: Vec<Rect>,
    /// Where the passage of the question stands that the learner came from.
    sought: Vec<Rect>,
) -> Element {
    let mut drawn = use_signal(|| false);
    let url = use_object_url(&loaded.picture);
    let keys = use_keys(Rc::clone(&loaded), (book, page, count), picking);
    let focus = keys.clone();
    let pointer = Pointer::new(Rc::clone(&loaded), picking);
    let (over, up) = (pointer.clone(), pointer.clone());
    let shown = Rc::clone(&loaded);
    rsx! {
        div { id: "sheet-scroll", class: "sheet-scroll",
            div {
                id: "sheet",
                class: "sheet",
                tabindex: "0",
                role: "group",
                aria_label: HELP,
                onmounted: move |mounted| focus.mounted(mounted),
                onkeydown: move |event| keys.pressed(&event),
                onpointerdown: move |event| pointer.down(&event),
                onpointermove: move |event| over.moved(&event),
                onpointerup: move |event| up.up(&event),
                onpointercancel: move |_| picking.set(picking().cancel()),
                img {
                    src: url,
                    alt: label,
                    draggable: "false",
                    onload: move |_| {
                        scroll_to_text(&shown.view);
                        drawn.set(true);
                    },
                }
                Marks { loaded, picking, boxes }
                if drawn() {
                    SoughtMarks { places: sought }
                }
            }
        }
    }
}

#[component]
fn Marks(loaded: Rc<Loaded>, picking: Signal<Picking>, boxes: Vec<Rect>) -> Element {
    let chosen = picking().selection();
    let words = loaded.view.words.iter().enumerate();
    let words = words.filter(|(index, _)| chosen.is_some_and(|chosen| chosen.contains(*index)));
    rsx! {
        for (index, word) in words {
            Mark { key: "{index}", class: "chosen", place: word.place }
        }
        for place in boxes {
            Mark { class: "underline", place }
        }
    }
}
