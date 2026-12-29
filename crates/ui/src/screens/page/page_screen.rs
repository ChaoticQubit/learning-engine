use contract::BookId;
use dioxus::prelude::*;

use crate::place::Place;
use crate::screens::heading::Heading;
use crate::screens::load::use_load;
use crate::screens::page::leaf::Leaf;
use crate::screens::page::page_turner::PageTurner;
use crate::screens::page::turning::KeyTurn;

/// A book opened at one page. The way to other pages stays while they load.
#[component]
pub(crate) fn PageScreen(book: BookId, page: u32) -> Element {
    use_context_provider(|| KeyTurn(Signal::new(false)));
    let view = use_load("the book", move |backend| async move {
        backend.book(book).await
    });
    let view = match view {
        Ok((view, _)) => view,
        Err(shown) => return shown,
    };
    rsx! {
        Heading { text: view.book.title.clone() }
        a { href: Place::Questions { book }.address(), "Questions of this book" }
        PageTurner { book, page, count: view.pages }
        for page in [page] {
            Leaf { key: "{page}", book, page, count: view.pages, title: view.book.title.clone() }
        }
    }
}
