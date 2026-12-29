use contract::BookCard;
use dioxus::html::FileData;
use dioxus::prelude::*;

use crate::adding::title_from_file;
use crate::screens::add_guide::AddGuide;
use crate::screens::file_way::FileWay;
use crate::screens::title_form::TitleForm;

/// Choose or drop a PDF, check its title, send it. The input is new for each
/// round, so that the same file can be chosen again. No other file is taken
/// while one is being sent. `step` says how far the adding is.
#[component]
pub(crate) fn AddBook(
    known: Vec<BookCard>,
    added: EventHandler<()>,
    step: Signal<&'static str>,
) -> Element {
    let mut chosen = use_signal(|| None::<FileData>);
    let mut note = use_signal(String::new);
    let mut round = use_signal(|| 0_u32);
    let busy = use_signal(|| false);
    let choose = move |files: Vec<FileData>| {
        if let Some(file) = files.into_iter().next().filter(|_| !busy()) {
            note.set(String::new());
            chosen.set(Some(file));
            step.set("mid-way");
        }
    };
    let done = move |said: String| {
        note.set(said);
        chosen.set(None);
        round += 1;
        step.set("home");
        added.call(());
    };
    let cancel = move |()| {
        chosen.set(None);
        round += 1;
        step.set("start");
    };
    rsx! {
        div { class: "asks",
            AddGuide { busy: busy(), done: !note.read().is_empty() }
            section { class: "panel add", aria_label: "Add a book",
                h2 { "What do you want to add?" }
                FileWay { round: round(), busy: busy(), choose }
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
}
