use contract::BookId;
use dioxus::prelude::*;

use crate::place::Place;
use crate::questions::listing::rows;
use crate::screens::heading::Heading;
use crate::screens::load::use_load;
use crate::screens::questions::item::Item;

/// The questions of one book.
#[component]
pub(crate) fn QuestionList(book: BookId) -> Element {
    let removed = use_signal(Vec::new);
    let focus = use_signal(|| None);
    let asked = use_load("the questions", move |backend| async move {
        let asked = backend.questions(book).await?;
        Ok((asked, backend.labels(book).await?))
    });
    let shown = match asked {
        Ok(((asked, labels), again)) => rsx! {
            if rows(&asked.cards, &removed(), &labels).is_empty() {
                p { class: "empty", "No questions yet. The AI can make them from any page of the book, or you can write your own." }
                a { class: "button main", href: Place::Page { book, page: 0 }.address(), "Make questions with AI" }
            }
            ul { class: "questions",
                for row in rows(&asked.cards, &removed(), &labels) {
                    Item { key: "{row.card.id.uuid()}", row, removed, focus, changed: again }
                }
            }
            if asked.unreadable > 0 {
                p { class: "failed", "Questions that cannot be read: {asked.unreadable}." }
            }
        },
        Err(shown) => shown,
    };
    rsx! {
        section { class: "listing",
            Heading { text: "Questions" }
            a { class: "button", href: Place::Page { book, page: 0 }.address(), "Open the book" }
            {shown}
        }
    }
}
