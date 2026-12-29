use std::rc::Rc;

use contract::BookId;
use dioxus::prelude::*;

use crate::picking::Picking;
use crate::screens::page::leaf::Loaded;
use crate::screens::page::passage::{Passage, use_quote};
use crate::screens::page::word_buttons::WordButtons;
use crate::screens::page::words::Words;
use crate::screens::questions::drafts::propose::ProposeQuestions;
use crate::screens::questions::make::MakeQuestion;

/// A loaded page, the words chosen on it and the passage they make.
#[component]
pub(crate) fn Sheet(
    loaded: Rc<Loaded>,
    book: BookId,
    page: u32,
    count: u32,
    label: String,
) -> Element {
    let picking = use_signal(Picking::default);
    let chosen = Rc::clone(&loaded);
    let range = use_memo(move || picking().settled()?.range(&chosen.view));
    let quote = use_quote(book, page, range);
    if loaded.view.words.is_empty() {
        return rsx! {
            Words { loaded, book, page, count, label, picking, boxes: Vec::new() }
            p { class: "empty", "This page has no text, so there are no words to pick." }
        };
    }
    let found = quote.read().clone().flatten();
    let found = found.filter(|found| match found {
        Ok(found) => Some(found.range) == range(),
        Err(_) => true,
    });
    let boxes = match &found {
        Some(Ok(quote)) => quote.boxes.clone(),
        _ => Vec::new(),
    };
    rsx! {
        div { class: "reading",
            Words { loaded: Rc::clone(&loaded), book, page, count, label, picking, boxes }
            aside { class: "choice",
                WordButtons { loaded, picking }
                Passage { found: found.clone(), picked: range().is_some(), retry: move |()| quote.clone().restart() }
                MakeQuestion { book, quote: found.clone().and_then(Result::ok) }
                ProposeQuestions { book, quote: found.and_then(Result::ok) }
            }
        }
    }
}
