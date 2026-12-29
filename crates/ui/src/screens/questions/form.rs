use std::rc::Rc;

use contract::{BookId, NewQuestion, QuestionCard, QuestionId, Quote};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::new_id::new_id;
use crate::questions::draft::Draft;
use crate::questions::intent::Intent;
use crate::refusal::refusal;
use crate::screens::questions::fields::Fields;

/// What the form is for: its book, the passage and the question it replaces.
#[derive(Clone, PartialEq)]
pub(crate) struct Writing {
    pub(crate) book: BookId,
    pub(crate) quotes: Vec<Quote>,
    pub(crate) replaces: Option<QuestionId>,
    pub(crate) start: Draft,
}

/// Writes one question beside its passage and sends it.
#[component]
pub(crate) fn QuestionForm(
    writing: Writing,
    /// The proposal that is changed before it is kept.
    #[props(default)]
    proposal: Option<NewQuestion>,
    done: EventHandler<QuestionCard>,
    cancel: EventHandler<()>,
) -> Element {
    let draft = use_signal(|| writing.start.clone());
    let passage = writing.quotes.clone();
    let editing = writing.replaces.is_some();
    let (heading, submit) = match (editing, proposal.is_some()) {
        (true, _) => ("Change the question", "Save"),
        (false, true) => ("Change the proposal", "Keep"),
        (false, false) => ("New question", "Save"),
    };
    let sending = use_sending(writing, proposal, draft, done);
    rsx! {
        form {
            class: "question-form",
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                sending.send.call(());
            },
            h2 {
                tabindex: "-1",
                onmounted: move |mounted| async move {
                    drop(mounted.set_focus(true).await);
                },
                {heading}
            }
            for quote in passage {
                blockquote { "{quote.text}" }
            }
            fieldset { class: "writing", disabled: (sending.busy)(), Fields { draft } }
            if editing {
                p { "Saving starts the progress of this question again." }
            }
            if let Some(failed) = (sending.failed)() {
                Said { failed }
            }
            div { class: "actions",
                button { class: "main", r#type: "submit", disabled: (sending.busy)(), {submit} }
                button { r#type: "button", onclick: move |_| cancel.call(()), "Cancel" }
            }
        }
    }
}

/// Why a draft was not saved.
#[derive(Clone, PartialEq)]
enum Failed {
    Missing(&'static str),
    Refused(String),
}

/// A refusal takes the focus, because the field that had it was closed while
/// the draft was on its way.
#[component]
fn Said(failed: Failed) -> Element {
    let refused = matches!(failed, Failed::Refused(_));
    let why = match failed {
        Failed::Missing(why) => why.to_owned(),
        Failed::Refused(why) => why,
    };
    rsx! {
        p {
            class: "failed",
            role: "alert",
            tabindex: "-1",
            onmounted: move |mounted| async move {
                if refused {
                    drop(mounted.set_focus(true).await);
                }
            },
            {why}
        }
    }
}

#[derive(Clone, Copy)]
struct Sending {
    send: Callback<()>,
    busy: Signal<bool>,
    failed: Signal<Option<Failed>>,
}

/// Sends the draft, under the same id for as long as it does not change.
fn use_sending(
    writing: Writing,
    proposal: Option<NewQuestion>,
    draft: Signal<Draft>,
    done: EventHandler<QuestionCard>,
) -> Sending {
    let backend = use_context::<Rc<dyn Backend>>();
    let mut intent = use_signal(move || {
        let sent = proposal.map(|sent| Intent::sent(sent.id, sent.content));
        sent.unwrap_or_default()
    });
    let seed = use_hook(|| new_id::<()>().uuid().as_u128() as usize);
    let mut busy = use_signal(|| false);
    let mut failed = use_signal(|| None);
    let send = use_callback(move |()| {
        if busy() {
            return;
        }
        let content = match draft().content(seed) {
            Ok(content) => content,
            Err(missing) => return failed.set(Some(Failed::Missing(missing))),
        };
        let question = NewQuestion {
            id: intent.write().id_for(&content),
            book: writing.book,
            content,
            quotes: writing.quotes.clone(),
        };
        busy.set(true);
        failed.set(None);
        let (backend, old) = (Rc::clone(&backend), writing.replaces);
        spawn(async move {
            let saved = match old {
                Some(old) => backend.replace(old, &question).await,
                None => backend.save(&question).await,
            };
            busy.set(false);
            match saved {
                Ok(card) => done.call(card),
                Err(why) => failed.set(Some(Failed::Refused(refusal(&why)))),
            }
        });
    });
    Sending { send, busy, failed }
}
