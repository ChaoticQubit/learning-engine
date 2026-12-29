use std::rc::Rc;

use contract::{BookId, QuestionId};
use dioxus::prelude::*;

use crate::page_name::page_name;
use crate::place::Place;
use crate::screens::heading::Heading;
use crate::screens::load::use_load;
use crate::screens::page::leaf::Leaf;
use crate::screens::page::page_turner::PageTurner;
use crate::screens::page::sought::Sought;
use crate::screens::page::turning::KeyTurn;

/// A book opened at one page. The way to other pages stays while they load.
#[component]
pub(crate) fn PageScreen(book: BookId, page: u32, question: Option<QuestionId>) -> Element {
    use_context_provider(|| KeyTurn(Signal::new(false)));
    let mut sought = use_context_provider(|| Sought(Signal::new(question)));
    if *sought.0.peek() != question {
        sought.0.set(question);
    }
    let view = use_load("the book", move |backend| async move {
        let view = backend.book(book).await?;
        let labels: Rc<[Option<String>]> = backend.labels(book).await?.into();
        Ok((view, labels))
    });
    let (view, labels) = match view {
        Ok((found, _)) => found,
        Err(shown) => return shown,
    };
    rsx! {
        Heading { text: view.book.title.clone() }
        a { href: Place::Questions { book }.address(), "Questions of this book" }
        PageTurner { book, page, labels: Rc::clone(&labels) }
        for page in [page] {
            Leaf {
                key: "{page}",
                book,
                page,
                count: view.pages,
                label: "{page_name(page, &labels)}, {view.book.title}",
            }
        }
    }
}
