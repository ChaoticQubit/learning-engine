use dioxus::prelude::*;

use crate::place::Place;
use crate::screens::load::use_load;
use crate::screens::study::today_top::TodayTop;

/// The first screen.
#[component]
pub(crate) fn Today() -> Element {
    let books = use_load("today", |backend| async move { backend.books().await });
    let cards = match books {
        Ok((cards, _)) => cards,
        Err(shown) => return shown,
    };
    if cards.is_empty() {
        return rsx! {
            TodayTop {
                title: "Start with a book",
                line: "Add a PDF, pick a passage and make your first question.",
                action: "Add a book",
                href: Place::Books.address(),
            }
        };
    }
    rsx! {
        TodayTop {
            title: "Today",
            line: "Your books are ready.",
            action: "Go to books",
            href: Place::Books.address(),
        }
    }
}
