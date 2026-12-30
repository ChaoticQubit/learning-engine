use std::rc::Rc;

use contract::BookId;
use dioxus::prelude::*;

use crate::book::choice::Choice;
use crate::book::outline::Outline;
use crate::place::Place;
use crate::screens::address::go;
use crate::screens::book::opened::Opened;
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
    let heading = if outline.children(None).is_empty() {
        "Questions"
    } else {
        "Chapters"
    };
    rsx! {
        div { class: "book-actions",
            h2 { {heading} }
            a { class: "button", href: Place::Page { book, page: 0 }.address(), "Read" }
            a {
                class: "button",
                href: Place::Pick.address(),
                onclick: move |_| {
                    practice.opened.write().insert(book);
                },
                "Pick what to practise"
            }
            Practise { book, title, questions, outline, opened }
        }
    }
}

/// Practises the section opened last, or the whole book when none is open or
/// the open one has no questions.
#[component]
fn Practise(
    book: BookId,
    title: String,
    questions: u32,
    outline: Rc<Outline>,
    opened: Opened,
) -> Element {
    let practice = use_context::<Practice>();
    let last = (opened.last)().filter(|&at| {
        let section = outline.section(at);
        section.is_some_and(|section| section.questions > 0)
    });
    let (what, count) = match last.and_then(|at| Some((at, outline.section(at)?))) {
        Some((at, section)) => (outline.kind(at), section.questions),
        None => ("book", questions),
    };
    if count == 0 {
        return rsx! {};
    }
    rsx! {
        button {
            class: "main",
            r#type: "button",
            onclick: move |_| {
                let mut choice = Choice::default();
                match last {
                    Some(at) => choice.toggle(book, &outline, at),
                    None => choice.toggle_book(book, &title),
                }
                practice.choose(choice);
                go(Place::Chosen);
            },
            "Practise this {what} "
            span { class: "number", "{count}" }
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
            a { class: "button", href: Place::Page { book, page: 0 }.address(), "Make questions with AI" }
        }
    }
}
