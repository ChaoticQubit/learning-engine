use std::rc::Rc;

use contract::{BookId, PageIndex, Rect};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlDialogElement, HtmlElement};

use crate::screens::load::use_load;
use crate::screens::page::mark::Mark;
use crate::screens::page::object_url::use_object_url;
use crate::screens::videos::look_over::Found;

const DIALOG: &str = "page-dialog";
/// The longer side of the picture, in pixels.
const SIDE: u32 = 1400;

/// The page to look at, and the button that asked for it.
#[derive(Clone, PartialEq)]
pub(crate) struct PageName {
    pub(crate) page: PageIndex,
    pub(crate) name: String,
    pub(crate) opener: String,
}

/// A page with its marks on it, over the list.
#[component]
pub(crate) fn PageDialog(
    book: BookId,
    found: Rc<Found>,
    shown: Signal<Option<PageName>>,
) -> Element {
    let Some(open) = shown() else {
        return rsx! {};
    };
    let opener = open.opener.clone();
    let mut close = move || {
        if let Some(dialog) = by_id::<HtmlDialogElement>(DIALOG) {
            dialog.close();
        }
        shown.set(None);
        if let Some(button) = by_id::<HtmlElement>(&opener) {
            drop(button.focus());
        }
    };
    let mut escape = close.clone();
    let places = places_of(&found, open.page);
    rsx! {
        dialog {
            id: DIALOG,
            class: "page-dialog",
            aria_labelledby: "page-dialog-name",
            onmounted: move |_| {
                if let Some(dialog) = by_id::<HtmlDialogElement>(DIALOG) {
                    drop(dialog.show_modal());
                }
            },
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    event.prevent_default();
                    escape();
                }
            },
            div { class: "top",
                h2 { id: "page-dialog-name", "{open.name}" }
                button { r#type: "button", autofocus: true, onclick: move |_| close(), "Close" }
            }
            Picture { key: "{open.page.get()}", book, page: open.page, name: open.name, places }
        }
    }
}

#[component]
fn Picture(book: BookId, page: PageIndex, name: String, places: Vec<Rect>) -> Element {
    let loaded = use_load("the page", move |backend| async move {
        backend.picture(book, page, SIDE).await
    });
    match loaded {
        Ok((png, _)) => rsx! { Drawn { png, name, places } },
        Err(shown) => shown,
    }
}

#[component]
fn Drawn(png: Vec<u8>, name: String, places: Vec<Rect>) -> Element {
    let url = use_object_url(&png);
    rsx! {
        div { class: "drawn",
            img { src: url, alt: "{name}" }
            for (at, place) in places.into_iter().enumerate() {
                Mark { key: "{at}", class: "sought", place }
            }
        }
    }
}

/// Where the words of the marks of a page are.
fn places_of(found: &Found, page: PageIndex) -> Vec<Rect> {
    let Some(view) = found.views.get(&page.get()) else {
        return Vec::new();
    };
    let marks = found.marks.iter().filter(|mark| mark.page == page);
    let ranges: Vec<_> = marks
        .flat_map(|mark| mark.found.ranges.as_slice())
        .collect();
    let marked = view.words.iter().filter(|word| {
        let over = |range: &&&contract::CharRange| {
            word.range.start() < range.end() && range.start() < word.range.end()
        };
        ranges.iter().any(|range| over(&range))
    });
    marked.map(|word| word.place).collect()
}

fn by_id<T: JsCast>(id: &str) -> Option<T> {
    let document = web_sys::window()?.document()?;
    document.get_element_by_id(id)?.dyn_into().ok()
}
