use std::rc::Rc;

use contract::{BookId, PageIndex, PageView};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::page_size::picture_side;
use crate::screens::load::use_load;
use crate::screens::page::object_url::use_object_url;

/// One page as loaded.
#[derive(PartialEq)]
struct Loaded {
    view: PageView,
    picture: Vec<u8>,
}

/// The picture of one page. The next one is asked for ahead, and the browser
/// keeps it until it is shown.
#[component]
pub(crate) fn Leaf(book: BookId, page: u32, count: u32, title: String) -> Element {
    let side = use_hook(window_side);
    let loaded = use_load("the page", move |backend| async move {
        let index = PageIndex::new(page);
        let view = backend.page(book, index).await?;
        let picture = backend.picture(book, index, side).await?;
        Ok(Rc::new(Loaded { view, picture }))
    });
    use_ahead(book, page.saturating_add(1), count, side);
    match loaded {
        Ok((loaded, _)) => rsx! {
            Sheet { loaded, label: "Page {page + 1} of {title}" }
        },
        Err(shown) => shown,
    }
}

#[component]
fn Sheet(loaded: Rc<Loaded>, label: String) -> Element {
    let url = use_object_url(&loaded.picture);
    rsx! {
        div { class: "sheet-scroll",
            div { class: "sheet",
                img { src: url, alt: label, draggable: "false" }
            }
        }
        if loaded.view.words.is_empty() {
            p { class: "empty", "This page has no text, so there are no words to pick." }
        }
    }
}

/// Asks for the next page. A failure shows when the learner gets there.
fn use_ahead(book: BookId, page: u32, count: u32, side: u32) {
    let backend = use_context::<Rc<dyn Backend>>();
    use_future(move || {
        let backend = Rc::clone(&backend);
        async move {
            if page < count {
                drop(backend.picture(book, PageIndex::new(page), side).await);
            }
        }
    });
}

fn window_side() -> u32 {
    let window = web_sys::window();
    let width = window.as_ref().and_then(|window| window.inner_width().ok());
    let width = width.and_then(|width| width.as_f64()).unwrap_or(1280.0);
    let ratio = window.map_or(1.0, |window| window.device_pixel_ratio());
    picture_side(width, ratio)
}
