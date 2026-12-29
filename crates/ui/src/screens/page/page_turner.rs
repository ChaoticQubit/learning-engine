use std::rc::Rc;

use contract::BookId;
use dioxus::prelude::*;

use crate::page_name::{Found, find_page, page_name, sheet_name};
use crate::place::Place;
use crate::screens::address::go;

/// Forward, back and "go to page". The buttons stay in the tab order at the
/// ends of the book, so that the focus is never lost.
#[component]
pub(crate) fn PageTurner(book: BookId, page: u32, labels: Rc<[Option<String>]>) -> Element {
    let count = u32::try_from(labels.len()).unwrap_or(u32::MAX);
    let turn = move |to: Option<u32>| {
        if let Some(page) = to.filter(|to| *to < count) {
            go(Place::Page { book, page });
        }
    };
    rsx! {
        nav { class: "turner", aria_label: "Pages",
            button {
                r#type: "button",
                aria_disabled: page == 0,
                onclick: move |_| turn(page.checked_sub(1)),
                "Previous page"
            }
            p { role: "status", "{page_name(page, &labels)} · {count} sheets in all" }
            button {
                r#type: "button",
                aria_disabled: page + 1 >= count,
                onclick: move |_| turn(page.checked_add(1)),
                "Next page"
            }
            GoTo { labels, to: move |page| turn(Some(page)) }
        }
    }
}

#[component]
fn GoTo(labels: Rc<[Option<String>]>, to: EventHandler<u32>) -> Element {
    let mut typed = use_signal(String::new);
    let mut missed = use_signal(|| None::<(String, Found)>);
    let numbered = labels.iter().any(Option::is_some);
    let count = labels.len();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        match find_page(&typed(), &labels) {
            Found::Page(page) => {
                missed.set(None);
                typed.set(String::new());
                to.call(page);
            }
            other => missed.set(Some((typed().trim().to_owned(), other))),
        }
    };
    rsx! {
        form { class: "go-to", onsubmit: submit,
            label { r#for: "go-to", if numbered { "Go to page" } else { "Go to sheet" } }
            input {
                id: "go-to",
                inputmode: if numbered { "text" } else { "numeric" },
                value: "{typed}",
                oninput: move |event| typed.set(event.value()),
            }
            button { r#type: "submit", "Go" }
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
                        onclick: move |_| {
                            missed.set(None);
                            typed.set(String::new());
                            to.call(page);
                        },
                        "Show: {sheet_name(page)}"
                    }
                }
            }
        }
    }
}
