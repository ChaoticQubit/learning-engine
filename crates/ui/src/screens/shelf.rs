use contract::BookCard;
use dioxus::prelude::*;

use crate::place::Place;
use crate::scenery::cover::Cover;
use crate::screens::book_row::Score;
use crate::screens::cover_art::CoverArt;
use crate::screens::icon::{Icon, Picture};
use crate::screens::score_of::use_score;

/// The books below Today, and the way to add one.
#[component]
pub(crate) fn Shelf(cards: Vec<BookCard>) -> Element {
    rsx! {
        section { class: "shelf", aria_label: "Your books",
            h2 { "Your books" }
            ul { class: "tiles",
                for card in cards {
                    Tile { key: "{card.id.uuid()}", card }
                }
                AddTile {}
            }
        }
    }
}

#[component]
fn Tile(card: BookCard) -> Element {
    let (score, retry) = use_score(card.id);
    let title = card.title;
    let href = Place::Page {
        book: card.id,
        page: 0,
    }
    .address();
    rsx! {
        li { class: "tile",
            CoverArt { cover: Cover::of(card.id.uuid()) }
            a { class: "tile-title", href, aria_label: "Open {title}", {title.clone()} }
            Score { title: title.clone(), shown: score, retry, brief: true }
            Icon { picture: Picture::On }
        }
    }
}

#[component]
fn AddTile() -> Element {
    rsx! {
        li { class: "tile add-tile",
            span { class: "cover", aria_hidden: "true", Icon { picture: Picture::Plus } }
            a { class: "tile-title", href: Place::Books.address(), "Add a book" }
            span { class: "score", "From a PDF" }
            Icon { picture: Picture::On }
        }
    }
}
