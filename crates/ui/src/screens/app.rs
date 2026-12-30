use std::rc::Rc;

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

/// Puts the screens into the page, speaking to the program that served them.
pub fn start() {
    kept_key::take();
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_context_provider(|| Rc::new(HttpBackend) as Rc<dyn Backend>);
    use_practice_provider();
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
                Place::Questions { book } => rsx! {
                    for book in [book] {
                        QuestionList { key: "{book.uuid()}", book }
                    }
                },
                Place::Page { book, page } => rsx! {
                    for book in [book] {
                        PageScreen { key: "{book.uuid()}", book, page }
                    }
                },
                Place::Passage { book, page, question } => rsx! {
                    for book in [book] {
                        PageScreen { key: "{book.uuid()}", book, page, question }
                    }
                },
            }
        }
    }
}
