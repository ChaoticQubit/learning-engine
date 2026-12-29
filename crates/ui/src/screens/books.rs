use contract::BookCard;
use dioxus::prelude::*;

use crate::place::Place;
use crate::screens::add_book::AddBook;
use crate::screens::book_row::BookRow;
use crate::screens::heading::Heading;
use crate::screens::load::use_load;

/// The books of the learner, and the way to add one.
#[component]
pub(crate) fn Books() -> Element {
    let books = use_load("your books", |backend| async move { backend.books().await });
    let shown = match books {
        Ok((cards, added)) => rsx! {
            BookList { cards: cards.clone() }
            AddBook { known: cards, added }
        },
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
        return rsx! { p { class: "empty", "No books yet. Add a PDF to begin." } };
    }
    rsx! {
        ul { class: "books",
            for card in cards {
                BookRow {
                    key: "{card.id.uuid()}",
                    title: card.title,
                    href: Place::Page { book: card.id, page: 0 }.address(),
                    questions: Place::Questions { book: card.id }.address(),
                }
            }
        }
    }
}
