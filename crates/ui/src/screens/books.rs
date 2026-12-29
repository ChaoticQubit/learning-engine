use contract::BookCard;
use dioxus::prelude::*;

use crate::place::Place;
use crate::scenery::cover::Cover;
use crate::screens::add_book::AddBook;
use crate::screens::book_row::BookRow;
use crate::screens::heading::Heading;
use crate::screens::load::use_load;
use crate::screens::scenery::land::Land;
use crate::screens::scenery::walker::Walker;
use crate::screens::score_of::use_score;

/// The books of the learner, and the way to add one.
#[component]
pub(crate) fn Books() -> Element {
    let books = use_load("your books", |backend| async move { backend.books().await });
    let step = use_signal(|| "start");
    let shown = match books {
        Ok((cards, added)) => rsx! {
            BookList { cards: cards.clone() }
            AddBook { known: cards, added, step }
        },
        Err(shown) => shown,
    };
    let trail = vec![
        (0.0, 0.78),
        (0.3, 0.74),
        (0.5, 0.79),
        (0.7, 0.73),
        (1.0, 0.76),
    ];
    rsx! {
        div { class: "land strip",
            Land { trail,
                Walker { class: step() }
            }
        }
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
        p { "The AI can make questions from any page of a book." }
        p { "Points out of 100 show how much of a book you will still know in a month." }
        ul { class: "books",
            for card in cards {
                ScoredBook { key: "{card.id.uuid()}", card }
            }
        }
    }
}

#[component]
fn ScoredBook(card: BookCard) -> Element {
    let id = card.id;
    let (score, retry) = use_score(id);
    rsx! {
        BookRow {
            title: card.title,
            cover: Cover::of(id.uuid()),
            href: Place::Page { book: id, page: 0 }.address(),
            questions: Place::Questions { book: id }.address(),
            score,
            retry,
        }
    }
}
