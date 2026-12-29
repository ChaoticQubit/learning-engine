use contract::BookId;
use dioxus::prelude::*;

use crate::page_size::page_number;
use crate::place::Place;
use crate::screens::address::go;

/// Forward, back and "go to page". The buttons stay in the tab order at the
/// ends of the book, so that the focus is never lost.
#[component]
pub(crate) fn PageTurner(book: BookId, page: u32, count: u32) -> Element {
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
            p { role: "status", "Page {page + 1} of {count}" }
            button {
                r#type: "button",
                aria_disabled: page + 1 >= count,
                onclick: move |_| turn(page.checked_add(1)),
                "Next page"
            }
            GoTo { count, to: move |page| turn(Some(page)) }
        }
    }
}

#[component]
fn GoTo(count: u32, to: EventHandler<u32>) -> Element {
    let mut typed = use_signal(String::new);
    let mut wrong = use_signal(|| false);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let number = page_number(&typed(), count);
        wrong.set(number.is_none());
        if let Some(page) = number {
            typed.set(String::new());
            to.call(page);
        }
    };
    rsx! {
        form { class: "go-to", onsubmit: submit,
            label { r#for: "go-to", "Go to page" }
            input {
                id: "go-to",
                inputmode: "numeric",
                value: "{typed}",
                oninput: move |event| typed.set(event.value()),
            }
            button { r#type: "submit", "Go" }
            if wrong() {
                p { class: "failed", role: "alert", "This book has pages 1 to {count}." }
            }
        }
    }
}
