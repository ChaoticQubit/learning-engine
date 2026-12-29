use contract::BookCard;
use dioxus::html::{FileData, HasFileData};
use dioxus::prelude::*;

use crate::adding::title_from_file;
use crate::screens::title_form::TitleForm;

/// Choose or drop a PDF, check its title, send it. The input is new for each
/// round, so that the same file can be chosen again. No other file is taken
/// while one is being sent.
#[component]
pub(crate) fn AddBook(known: Vec<BookCard>, added: EventHandler<()>) -> Element {
    let mut chosen = use_signal(|| None::<FileData>);
    let mut note = use_signal(String::new);
    let mut round = use_signal(|| 0_u32);
    let busy = use_signal(|| false);
    let mut choose = move |files: Vec<FileData>| {
        if let Some(file) = files.into_iter().next().filter(|_| !busy()) {
            note.set(String::new());
            chosen.set(Some(file));
        }
    };
    let done = move |said: String| {
        note.set(said);
        chosen.set(None);
        round += 1;
        added.call(());
    };
    let cancel = move |()| {
        chosen.set(None);
        round += 1;
    };
    rsx! {
        section { class: "add", aria_label: "Add a book",
            label {
                class: "drop",
                ondragover: move |event| event.prevent_default(),
                ondrop: move |event| {
                    event.prevent_default();
                    choose(event.files());
                },
                span { "Choose a PDF, or drop it here" }
                for round in [round()] {
                    input {
                        key: "{round}",
                        r#type: "file",
                        accept: "application/pdf,.pdf",
                        disabled: busy(),
                        onchange: move |event: FormEvent| choose(event.files()),
                    }
                }
            }
            for file in chosen() {
                TitleForm {
                    key: "{file.name()} {file.size()} {file.last_modified()}",
                    title: title_from_file(&file.name()),
                    file,
                    known: known.clone(),
                    busy,
                    done,
                    cancel,
                }
            }
            p { class: "note", role: "status", "{note}" }
        }
    }
}
