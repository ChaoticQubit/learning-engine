use contract::{BookId, Quote};
use dioxus::prelude::*;

use crate::place::Place;
use crate::questions::draft::Draft;
use crate::screens::questions::form::{QuestionForm, Writing};

/// From the chosen passage to a saved question. The passage is kept from the
/// moment the form opens, also if other words are chosen meanwhile.
#[component]
pub(crate) fn MakeQuestion(book: BookId, quote: Option<Quote>) -> Element {
    let mut writing = use_signal(|| None::<Writing>);
    let mut saved = use_signal(|| false);
    let mut back = use_signal(|| false);
    let mut close = move |done: bool| {
        writing.set(None);
        saved.set(done);
        back.set(true);
    };
    if let Some(writing) = writing() {
        return rsx! {
            QuestionForm {
                writing,
                done: move |_| close(true),
                cancel: move |()| close(false),
            }
        };
    }
    rsx! {
        if let Some(quote) = quote {
            button {
                id: "make-question",
                class: "main",
                r#type: "button",
                onmounted: move |mounted| async move {
                    if back() {
                        back.set(false);
                        drop(mounted.set_focus(true).await);
                    }
                },
                onclick: move |_| {
                    saved.set(false);
                    writing.set(Some(start(book, quote.clone())));
                },
                "Make a question"
            }
        }
        p { role: "status",
            if saved() {
                "Question saved. "
                a { href: Place::Questions { book }.address(), "See the questions of this book" }
            }
        }
    }
}

fn start(book: BookId, quote: Quote) -> Writing {
    Writing {
        book,
        start: Draft::new(&quote.text),
        quotes: vec![quote],
        replaces: None,
        proposal: None,
    }
}
