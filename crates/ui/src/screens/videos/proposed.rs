use std::rc::Rc;

use contract::{BookId, QuestionCard};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::book::choice::Choice;
use crate::error::BackendError;
use crate::place::Place;
use crate::questions::listing::rows;
use crate::refusal::refusal;
use crate::screens::address::go;
use crate::screens::icon::{Icon, Picture};
use crate::screens::practice::Practice;
use crate::videos::written::from_marks;

#[derive(Clone, PartialEq)]
struct Written {
    title: String,
    cards: Vec<QuestionCard>,
    labels: Vec<Option<String>>,
}

async fn written(backend: Rc<dyn Backend>, book: BookId) -> Result<Written, BackendError> {
    let marks = backend.marks(book).await?;
    let asked = backend.questions(book).await?;
    Ok(Written {
        title: backend.book(book).await?.book.title,
        cards: from_marks(&asked.cards, &marks),
        labels: backend.labels(book).await?,
    })
}

/// The questions as they appear, and the way to practise from the first on.
/// `count` is how many the run has saved, so that a new one is fetched.
#[component]
pub(crate) fn Proposed(book: BookId, count: u32) -> Element {
    let practice = use_context::<Practice>();
    let backend = use_context::<Rc<dyn Backend>>();
    let loaded = use_resource(use_reactive((&count,), move |_| {
        written(Rc::clone(&backend), book)
    }));
    let written = match &*loaded.read() {
        None => return rsx! {},
        Some(Err(why)) => {
            return rsx! { p { class: "failed", role: "alert", {refusal(why)} } };
        }
        Some(Ok(written)) => written.clone(),
    };
    if written.cards.is_empty() {
        return rsx! {};
    }
    let title = written.title.clone();
    rsx! {
        div { class: "actions",
            button {
                class: "main",
                r#type: "button",
                onclick: move |_| {
                    let mut choice = Choice::default();
                    choice.toggle_book(book, &title);
                    practice.choose(choice);
                    go(Place::Chosen);
                },
                "Practise these"
                Icon { picture: Picture::Go }
            }
        }
        ul { class: "proposed-marks",
            for row in rows(&written.cards, &[], &written.labels) {
                li { key: "{row.card.id.uuid()}",
                    p { {row.text} }
                }
            }
        }
    }
}
