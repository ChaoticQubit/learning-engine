use std::rc::Rc;

use contract::{BookId, CharRange, PageIndex, Quote};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::error::BackendError;
use crate::screens::load::Failed;

pub(crate) type Found = Option<Result<Quote, BackendError>>;

/// Asks for the quote of `range` each time it changes.
pub(crate) fn use_quote(
    book: BookId,
    page: u32,
    range: Memo<Option<CharRange>>,
) -> Resource<Found> {
    let backend = use_context::<Rc<dyn Backend>>();
    use_resource(move || {
        let backend = Rc::clone(&backend);
        let range = range();
        async move {
            let page = PageIndex::new(page);
            match range {
                Some(range) => Some(backend.quote(book, page, range).await),
                None => None,
            }
        }
    })
}

/// The chosen words as the program reads them.
#[component]
pub(crate) fn Passage(found: Found, picked: bool, retry: EventHandler<()>) -> Element {
    rsx! {
        div { class: "passage", role: "status",
            match found {
                Some(Ok(quote)) => rsx! {
                    blockquote { "{quote.text}" }
                },
                Some(Err(why)) => rsx! { Failed { why, retry } },
                None if picked => rsx! {},
                None => rsx! {
                    p { "Drag across the words. On a touch screen, tap a word, then drag from it." }
                },
            }
        }
    }
}
