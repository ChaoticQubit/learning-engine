use std::rc::Rc;

use contract::{CharRange, PageIndex};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::screens::load::{Failed, Waiting};
use crate::screens::page::press::press_when_there;
use crate::screens::page::reader::{Asked, Reader};
use crate::screens::questions::drafts::propose::ProposeQuestions;
use crate::screens::questions::make::MakeQuestion;

/// Beside the pages, only what was asked for.
#[component]
pub(crate) fn Panel() -> Element {
    let reader = use_context::<Reader>();
    let mut shown = reader.asked;
    let asked = (reader.asked)();
    rsx! {
        aside { class: "choice",
            for asked in asked {
                div { key: "{name(&asked)}",
                    button {
                        class: "close",
                        r#type: "button",
                        onclick: move |_| shown.set(None),
                        "Close"
                    }
                    Answer { asked }
                }
            }
        }
    }
}

#[component]
fn Answer(asked: Asked) -> Element {
    let reader = use_context::<Reader>();
    if asked.write {
        return match asked.range {
            Some(range) => rsx! { Writer { page: asked.page, range } },
            None => rsx! {},
        };
    }
    rsx! {
        ProposeQuestions {
            book: reader.book,
            page: asked.page,
            loaded: Rc::clone(&asked.loaded),
            picked: asked.range,
        }
    }
}

/// What keeps a part of the panel. Proposals stay while other words of their
/// page are asked about; each request to write one starts a new form.
fn name(asked: &Asked) -> String {
    match asked.write {
        true => format!("write {}", asked.turn),
        false => format!("ask {}", asked.page),
    }
}

/// The form for a question about the words of `range`, written by hand.
#[component]
fn Writer(page: u32, range: CharRange) -> Element {
    let reader = use_context::<Reader>();
    let backend = use_context::<Rc<dyn Backend>>();
    let mut quote = use_resource(move || {
        let backend = Rc::clone(&backend);
        async move {
            backend
                .quote(reader.book, PageIndex::new(page), range)
                .await
        }
    });
    match &*quote.read() {
        None => rsx! { Waiting { what: "the words" } },
        Some(Err(why)) => rsx! { Failed { why: why.clone(), retry: move |()| quote.restart() } },
        Some(Ok(found)) => rsx! {
            div { onmounted: move |_| press_when_there("make-question", 20),
                MakeQuestion { book: reader.book, quote: found.clone() }
            }
        },
    }
}
