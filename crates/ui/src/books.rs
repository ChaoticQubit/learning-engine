use contract::BookCard;
use dioxus::prelude::*;

use crate::book_row::BookRow;
use crate::heading::Heading;
use crate::load::use_load;

/// The books of the learner.
#[component]
pub(crate) fn Books() -> Element {
    let books = use_load("your books", |backend| async move { backend.books().await });
    let shown = match books {
        Ok((cards, _)) => rsx! { BookList { cards } },
        Err(shown) => shown,
    };
    rsx! {
        Heading { text: "Books" }
        {shown}
    }
}

#[component]
fn BookList(cards: Vec<BookCard>) -> Element {
    if cards.is_empty() {
        return rsx! { p { class: "empty", "No books yet." } };
    }
    rsx! {
        ul { class: "books",
            for card in cards {
                BookRow { key: "{card.id.uuid()}", title: card.title }
            }
        }
    }
}
