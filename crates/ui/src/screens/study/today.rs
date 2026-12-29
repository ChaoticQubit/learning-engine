use dioxus::prelude::*;

use crate::place::Place;
use crate::screens::load::use_load;
use crate::screens::study::today_top::TodayTop;
use crate::study::waiting::{MOST_ASKED_FOR, waiting};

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
    rsx! { Due {} }
}

#[component]
fn Due() -> Element {
    let due = use_load("what is due", |backend| async move {
        backend.cards(MOST_ASKED_FOR).await
    });
    let cards = match due {
        Ok((cards, _)) => cards,
        Err(shown) => return shown,
    };
    let (action, to) = if cards.cards.is_empty() {
        ("Go to books", Place::Books)
    } else {
        ("Study", Place::Study)
    };
    rsx! {
        TodayTop {
            title: "Today",
            line: waiting(&cards),
            action,
            href: to.address(),
        }
    }
}
