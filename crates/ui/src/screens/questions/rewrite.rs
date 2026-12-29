use contract::{BookId, QuestionCard, QuestionId};
use dioxus::prelude::*;

use crate::questions::draft::Draft;
use crate::screens::load::use_load;
use crate::screens::questions::form::{QuestionForm, Writing};
use crate::screens::study::focus::take_focus;

/// Offers to write anew a question that keeps being forgotten. `saved` turns
/// true when a new one has taken its place.
#[component]
pub(crate) fn Rewrite(book: BookId, question: QuestionId, saved: Signal<bool>) -> Element {
    let mut open = use_signal(|| false);
    let mut saved = saved;
    rsx! {
        p { "This question keeps slipping, so it is set aside. Writing it in another way may help." }
        if open() {
            Editor {
                book,
                question,
                done: move |worked| {
                    saved.set(worked);
                    open.set(false);
                },
            }
        } else if saved() {
            p { role: "status", tabindex: "-1", onmounted: take_focus, "The new question is saved." }
        } else {
            button { r#type: "button", onclick: move |_| open.set(true), "Rewrite the question" }
        }
    }
}

/// The form for the question as the program holds it now.
#[component]
fn Editor(book: BookId, question: QuestionId, done: EventHandler<bool>) -> Element {
    let asked = use_load("the question", move |backend| async move {
        backend.questions(book).await
    });
    let cards = match asked {
        Ok((asked, _)) => asked.cards,
        Err(shown) => return shown,
    };
    let found = cards.iter().find(|card| card.id == question);
    let Some(writing) = found.and_then(writing) else {
        return rsx! {
            p { class: "failed", "This question can no longer be changed." }
        };
    };
    rsx! {
        QuestionForm {
            writing,
            done: move |_| done.call(true),
            cancel: move |()| done.call(false),
        }
    }
}

fn writing(card: &QuestionCard) -> Option<Writing> {
    Some(Writing {
        book: card.book?,
        start: Draft::from_content(&card.content),
        quotes: card.quotes.clone(),
        replaces: Some(card.id),
    })
}
