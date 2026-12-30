use std::rc::Rc;

use dioxus::prelude::*;

use crate::page_name::{Found, find_page, sheet_name};

/// Where to type the page to go to.
#[component]
pub(crate) fn GoTo(
    labels: Rc<[Option<String>]>,
    to: EventHandler<u32>,
    close: EventHandler<()>,
) -> Element {
    let mut typed = use_signal(String::new);
    let mut missed = use_signal(|| None::<(String, Found)>);
    let numbered = labels.iter().any(Option::is_some);
    let count = labels.len();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        match find_page(&typed(), &labels) {
            Found::Page(page) => to.call(page),
            other => missed.set(Some((typed().trim().to_owned(), other))),
        }
    };
    rsx! {
        form {
            class: "go-to",
            onsubmit: submit,
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    close.call(());
                }
            },
            label { r#for: "go-to", if numbered { "Go to page" } else { "Go to sheet" } }
            input {
                id: "go-to",
                inputmode: if numbered { "text" } else { "numeric" },
                value: "{typed}",
                onmounted: move |mounted| async move { drop(mounted.set_focus(true).await) },
                oninput: move |event| typed.set(event.value()),
            }
            if let Some((asked, found)) = missed() {
                p { class: "failed", role: "alert",
                    if numbered {
                        "No page is numbered “{asked}”."
                    } else {
                        "This book has sheets 1 to {count} of the PDF."
                    }
                }
                if let Found::Sheet(page) = found {
                    button {
                        r#type: "button",
                        onclick: move |_| to.call(page),
                        "Show: {sheet_name(page)}"
                    }
                }
            }
        }
    }
}
