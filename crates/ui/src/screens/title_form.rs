use std::rc::Rc;

use contract::BookCard;
use dioxus::html::FileData;
use dioxus::prelude::*;

use crate::adding::{added_note, too_large};
use crate::backend::Backend;
use crate::refusal::refusal;

/// The title of the chosen file, to change before it is sent.
#[component]
pub(crate) fn TitleForm(
    title: String,
    file: FileData,
    known: Vec<BookCard>,
    busy: Signal<bool>,
    done: EventHandler<String>,
    cancel: EventHandler<()>,
) -> Element {
    let backend = use_context::<Rc<dyn Backend>>();
    let mut title = use_signal(|| title);
    let mut failed = use_signal(|| None::<String>);
    let send = move |event: FormEvent| {
        event.prevent_default();
        let name = title().trim().to_owned();
        if name.is_empty() || busy() {
            return;
        }
        busy.set(true);
        failed.set(None);
        let (backend, file, known) = (Rc::clone(&backend), file.clone(), known.clone());
        spawn(async move {
            let said = add(backend.as_ref(), &name, &file, &known).await;
            busy.set(false);
            match said {
                Ok(said) => done.call(said),
                Err(why) => failed.set(Some(why)),
            }
        });
    };
    rsx! {
        form { onsubmit: send,
            label { r#for: "title", "Title" }
            input {
                id: "title",
                required: true,
                readonly: busy(),
                value: "{title}",
                oninput: move |event| title.set(event.value()),
                onmounted: move |mounted| async move {
                    drop(mounted.set_focus(true).await);
                },
            }
            SendingNote { busy: busy(), failed: failed() }
            div { class: "actions",
                button { class: "main", r#type: "submit", disabled: busy(), "Add book" }
                button {
                    r#type: "button",
                    disabled: busy(),
                    onclick: move |_| cancel.call(()),
                    "Cancel"
                }
            }
        }
    }
}

#[component]
fn SendingNote(busy: bool, failed: Option<String>) -> Element {
    if busy {
        return rsx! {
            div { class: "waiting", role: "status",
                p { "Reading the book. A long one takes a while." }
                progress {}
            }
        };
    }
    rsx! {
        if let Some(why) = failed {
            p { class: "failed", role: "alert", {why} }
        }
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
