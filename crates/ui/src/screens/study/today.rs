use dioxus::prelude::*;

use crate::place::Place;
use crate::screens::first_start::FirstStart;
use crate::screens::load::use_load;
use crate::screens::shelf::Shelf;
use crate::screens::study::today_top::TodayTop;
use crate::study::walk::{MOST_ASKED_FOR, walk};

/// The first screen.
#[component]
pub(crate) fn Today() -> Element {
    let books = use_load("today", |backend| async move { backend.books().await });
    let cards = match books {
        Ok((cards, _)) => cards,
        Err(shown) => return shown,
    };
    if cards.is_empty() {
        return rsx! { FirstStart {} };
    }
    rsx! {
        Due {}
        Shelf { cards }
    }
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
        ("Set off", Place::Study)
    };
    rsx! {
        TodayTop { walk: walk(&cards), action, href: to.address() }
    }
}
