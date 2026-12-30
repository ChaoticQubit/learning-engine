use std::rc::Rc;

use contract::BookId;
use dioxus::prelude::*;

use crate::book::placed::Placed;
use crate::error::BackendError;
use crate::place::Place;
use crate::questions::listing::Row;
use crate::screens::icon::{Icon, Picture};
use crate::screens::load::{Failed, Waiting};

/// The questions of one section, or with `at` of `None` of the whole book.
/// Pressing one goes to its passage.
#[component]
pub(crate) fn Questions(
    book: BookId,
    at: Option<usize>,
    loaded: Resource<Result<Option<Rc<Placed>>, BackendError>>,
    again: Callback<()>,
) -> Element {
    match &*loaded.read() {
        Some(Ok(Some(placed))) => rsx! {
            ul { class: "asked-here",
                for row in placed.under(at) {
                    Asked { key: "{row.card.id.uuid()}", book, row: row.clone() }
                }
            }
        },
        Some(Err(why)) => rsx! { Failed { why: why.clone(), retry: again } },
        _ => rsx! { Waiting { what: "the questions" } },
    }
}

#[component]
fn Asked(book: BookId, row: Row) -> Element {
    let text = row.text;
    let question = row.card.id;
    let href = row.card.quotes.first().map(|quote| {
        let page = quote.page.get();
        Place::Passage {
            book,
            page,
            question,
        }
        .address()
    });
    rsx! {
        li {
            if let Some(href) = href {
                a { class: "question-row", href, span { "{text}" } Icon { picture: Picture::On } }
            } else {
                p { class: "question-row", "{text}" }
            }
        }
    }
}
