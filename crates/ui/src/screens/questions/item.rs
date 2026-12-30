use contract::{QuestionCard, QuestionId};
use dioxus::prelude::*;

use crate::questions::draft::Draft;
use crate::questions::listing::Row;
use crate::screens::more::More;
use crate::screens::questions::form::{QuestionForm, Writing};
use crate::screens::questions::removal::{Next, use_removal};

/// One question: shown, being changed, or removed with a way back.
#[component]
pub(crate) fn Item(
    row: Row,
    removed: Signal<Vec<QuestionId>>,
    focus: Signal<Option<Next>>,
    changed: EventHandler<()>,
) -> Element {
    let mut editing = use_signal(|| false);
    let id = row.card.id;
    let removal = use_removal(id, removed, focus, changed);
    let mut close = move |question| {
        focus.set(Some((question, "Edit")));
        editing.set(false);
    };
    if let Some(writing) = writing(&row.card).filter(|_| editing()) {
        return rsx! {
            li { class: "question",
                QuestionForm {
                    writing,
                    done: move |saved: QuestionCard| {
                        close(saved.id);
                        changed.call(());
                    },
                    cancel: move |()| close(id),
                }
            }
        };
    }
    rsx! {
        li { class: "question",
            p { class: "question-text", "{row.text}" }
            p { class: "details", role: "status",
                if row.removed {
                    "Removed."
                } else {
                    "{row.details}"
                }
            }
            if let Some(why) = (removal.failed)() {
                p { class: "failed", role: "alert", {why} }
            }
            div { class: "actions",
                if row.removed {
                    Action { id, name: "Undo", text: row.text, busy: (removal.busy)(), focus, press: removal.flip }
                } else {
                    More { open: matches!(*focus.peek(), Some((of, "Edit" | "Remove")) if of == id),
                        if row.card.book.is_some() {
                            Action { id, name: "Edit", text: row.text.clone(), busy: (removal.busy)(), focus, press: move |()| editing.set(true) }
                        }
                        Action { id, name: "Remove", text: row.text, busy: (removal.busy)(), focus, press: removal.flip }
                    }
                }
            }
        }
    }
}

/// A button of one question. It takes the focus when it is the one to go on
/// with after the screen changed under the learner.
#[component]
pub(crate) fn Action(
    id: QuestionId,
    name: &'static str,
    text: String,
    busy: bool,
    focus: Signal<Option<Next>>,
    press: EventHandler<()>,
) -> Element {
    let mut focus = focus;
    rsx! {
        button {
            r#type: "button",
            aria_label: "{name}: {text}",
            aria_disabled: busy,
            onmounted: move |mounted| async move {
                if *focus.peek() == Some((id, name)) {
                    focus.set(None);
                    drop(mounted.set_focus(true).await);
                }
            },
            onclick: move |_| press.call(()),
            {name}
        }
    }
}

fn writing(card: &QuestionCard) -> Option<Writing> {
    Some(Writing {
        book: card.book?,
        quotes: card.quotes.clone(),
        replaces: Some(card.id),
        start: Draft::from_content(&card.content),
    })
}
