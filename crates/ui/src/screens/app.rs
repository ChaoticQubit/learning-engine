use std::rc::Rc;

use contract::{BookId, QuestionId};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::http::HttpBackend;
use crate::kept_key;
use crate::place::Place;
use crate::screens::address::use_place;
use crate::screens::book::book_screen::BookScreen;
use crate::screens::books::Books;
use crate::screens::chosen::ChosenStudy;
use crate::screens::page::page_screen::PageScreen;
use crate::screens::pick::pick_screen::PickScreen;
use crate::screens::practice::use_practice_provider;
use crate::screens::questions::list::QuestionList;
use crate::screens::shell::Shell;
use crate::screens::study::studying::Study;
use crate::screens::study::today::Today;
use crate::screens::videos::marks_screen::MarksScreen;
use crate::screens::videos::uploads::use_uploads_provider;

/// Puts the screens into the page, speaking to the program that served them.
pub fn start() {
    kept_key::take();
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_context_provider(|| Rc::new(HttpBackend) as Rc<dyn Backend>);
    use_practice_provider();
    use_uploads_provider();
    let place = use_place();
    rsx! {
        Shell { place: place(),
            match place() {
                Place::Today => rsx! { Today {} },
                Place::Books => rsx! { Books {} },
                Place::Study => rsx! { Study {} },
                Place::Book { book } => rsx! {
                    for book in [book] {
                        BookScreen { key: "{book.uuid()}", book }
                    }
                },
                Place::Pick => rsx! { PickScreen {} },
                Place::Chosen => rsx! { ChosenStudy {} },
                Place::Marks { book } => rsx! {
                    for book in [book] {
                        MarksScreen { key: "{book.uuid()}", book }
                    }
                },
                Place::Questions { book } => rsx! {
                    for book in [book] {
                        QuestionList { key: "{book.uuid()}", book }
                    }
                },
                Place::Read { book } => pages(book, None, None),
                Place::Page { book, page } => pages(book, Some(page), None),
                Place::Passage { book, page, question } => pages(book, Some(page), Some(question)),
            }
        }
    }
}

/// One screen for every address of a book's pages, so that it stays when the
/// address follows the page that is read.
fn pages(book: BookId, page: Option<u32>, question: Option<QuestionId>) -> Element {
    rsx! {
        for book in [book] {
            PageScreen { key: "{book.uuid()}", book, page, question }
        }
    }
}
