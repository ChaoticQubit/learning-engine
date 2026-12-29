use std::rc::Rc;

use contract::BookCard;
use dioxus::html::FileData;
use dioxus::prelude::*;

use crate::adding::{added_note, too_large};
use crate::backend::Backend;
use crate::refusal::refusal;

/// How far the sending of one file is.
#[derive(Clone, PartialEq)]
enum Sending {
    Not,
    Reading,
    Failed(String),
}

/// The title of the chosen file, to change before it is sent.
#[component]
pub(crate) fn TitleForm(
    title: String,
    file: FileData,
    known: Vec<BookCard>,
    done: EventHandler<String>,
    cancel: EventHandler<()>,
) -> Element {
    let backend = use_context::<Rc<dyn Backend>>();
    let mut title = use_signal(|| title);
    let mut sending = use_signal(|| Sending::Not);
    let send = move |event: FormEvent| {
        event.prevent_default();
        let name = title().trim().to_owned();
        if name.is_empty() || sending() == Sending::Reading {
            return;
        }
        sending.set(Sending::Reading);
        let (backend, file, known) = (Rc::clone(&backend), file.clone(), known.clone());
        spawn(async move {
            match add(backend.as_ref(), &name, &file, &known).await {
                Ok(said) => done.call(said),
                Err(why) => sending.set(Sending::Failed(why)),
            }
        });
    };
    let busy = sending() == Sending::Reading;
    rsx! {
        form { onsubmit: send,
            label { r#for: "title", "Title" }
            input {
                id: "title",
                required: true,
                readonly: busy,
                value: "{title}",
                oninput: move |event| title.set(event.value()),
                onmounted: move |mounted| async move {
                    drop(mounted.set_focus(true).await);
                },
            }
            SendingNote { sending: sending() }
            div { class: "actions",
                button { class: "main", r#type: "submit", disabled: busy, "Add book" }
                button {
                    r#type: "button",
                    disabled: busy,
                    onclick: move |_| cancel.call(()),
                    "Cancel"
                }
            }
        }
    }
}

#[component]
fn SendingNote(sending: Sending) -> Element {
    match sending {
        Sending::Not => rsx! {},
        Sending::Reading => rsx! {
            div { class: "waiting", role: "status",
                p { "Reading the book. A long one takes a while." }
                progress {}
            }
        },
        Sending::Failed(why) => rsx! { p { class: "failed", role: "alert", {why} } },
    }
}

/// Sends the file and gives what to say about it.
async fn add(
    backend: &dyn Backend,
    title: &str,
    file: &FileData,
    known: &[BookCard],
) -> Result<String, String> {
    if let Some(why) = too_large(file.size()) {
        return Err(why);
    }
    let bytes = file.read_bytes().await;
    let bytes = bytes.map_err(|_| "This file could not be read.".to_owned())?;
    let added = backend.add_book(title, bytes.to_vec()).await;
    let added = added.map_err(|why| refusal(&why))?;
    Ok(added_note(&added, known))
}
