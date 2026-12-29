use contract::BookId;
use dioxus::prelude::*;

use crate::place::Place;

/// The heading of the tree and the way to read.
#[component]
pub(crate) fn Actions(book: BookId, flat: bool) -> Element {
    let heading = if flat { "Questions" } else { "Chapters" };
    rsx! {
        div { class: "book-actions",
            h2 { {heading} }
            a { class: "button", href: Place::Page { book, page: 0 }.address(), "Read" }
        }
    }
}

/// The ways to the list of questions and to making more.
#[component]
pub(crate) fn More(book: BookId) -> Element {
    rsx! {
        nav { class: "book-more", aria_label: "More for this book",
            a { class: "button", href: Place::Questions { book }.address(), "Questions" }
            a { class: "button", href: Place::Page { book, page: 0 }.address(), "Make questions with AI" }
        }
    }
}
