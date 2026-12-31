use std::rc::Rc;

use contract::BookId;
use dioxus::prelude::*;

use crate::book::choice::Choice;
use crate::book::outline::Outline;
use crate::book::promised::promised;
use crate::place::Place;
use crate::screens::address::go;
use crate::screens::book::opened::Opened;
use crate::screens::count::use_count;
use crate::screens::icon::{Icon, Picture};
use crate::screens::practice::Practice;

/// Read, pick, and the one gold button.
#[component]
pub(crate) fn Actions(
    book: BookId,
    title: String,
    questions: u32,
    outline: Rc<Outline>,
    opened: Opened,
) -> Element {
    let mut practice = use_context::<Practice>();
    let flat = outline.children(None).is_empty();
    let open = (opened.last)();
    let start = outline.reading(open);
    let start = start.map_or(Place::Read { book }, |page| Place::Page { book, page });
    let read = match open {
        Some(at) => format!("Read this {}", outline.kind(at)),
        None => "Read".to_owned(),
    };
    rsx! {
        div { class: "book-actions",
            if !flat {
                h2 { "Chapters" }
            }
            a { class: "button", href: start.address(), "{read}" }
            if questions > 0 {
                a {
                    class: "button",
                    href: Place::Pick.address(),
                    onclick: move |_| {
                        practice.opened.write().insert(book);
                    },
                    "Pick what to practise"
                }
                Practise { book, title, outline, opened }
            }
        }
    }
}

/// Practises the section opened last, or the whole book when none is open or
/// the open one has no questions. The program counts what a round would give.
#[component]
fn Practise(book: BookId, title: String, outline: Rc<Outline>, opened: Opened) -> Element {
    let practice = use_context::<Practice>();
    let tree = outline.clone();
    let wanted = use_memo(move || {
        let held = |at: &usize| tree.section(*at).is_some_and(|one| one.questions > 0);
        let last = (opened.last)().filter(held);
        let mut choice = Choice::default();
        match last {
            Some(at) => choice.toggle(book, &tree, at),
            None => choice.toggle_book(book, &title),
        }
        (last, choice)
    });
    let counted = use_count(move || wanted.read().1.scope());
    let (last, choice) = wanted();
    let what = last.map_or("book", |at| outline.kind(at));
    let total = match &*counted.read() {
        Some(Some((scope, Ok(round)))) if *scope == choice.scope() => Some(round.total),
        _ => None,
    };
    if total == Some(0) {
        return rsx! {};
    }
    rsx! {
        button {
            class: "main",
            r#type: "button",
            onclick: move |_| {
                practice.choose(choice.clone());
                go(Place::Chosen);
            },
            "Practise this {what} "
            if let Some(total) = total {
                span { class: "number", "{promised(total)}" }
            }
            Icon { picture: Picture::Go }
        }
    }
}

/// The ways to the list of questions and to making more.
#[component]
pub(crate) fn More(book: BookId) -> Element {
    rsx! {
        nav { class: "book-more", aria_label: "More for this book",
            a { class: "button", href: Place::Questions { book }.address(), "Questions" }
            a { class: "button", href: Place::Read { book }.address(), "Make questions with AI" }
        }
    }
}
