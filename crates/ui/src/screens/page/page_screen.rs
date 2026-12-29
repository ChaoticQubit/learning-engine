use contract::BookId;
use dioxus::prelude::*;

use crate::screens::heading::Heading;
use crate::screens::load::use_load;
use crate::screens::page::leaf::Leaf;

/// A book opened at one page.
#[component]
pub(crate) fn PageScreen(book: BookId, page: u32) -> Element {
    let view = use_load("the book", move |backend| async move {
        backend.book(book).await
    });
    let view = match view {
        Ok((view, _)) => view,
        Err(shown) => return shown,
    };
    rsx! {
        Heading { text: view.book.title.clone() }
        for page in [page] {
            Leaf { key: "{page}", book, page, count: view.pages, title: view.book.title.clone() }
        }
    }
}
