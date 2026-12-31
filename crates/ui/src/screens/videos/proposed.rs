use std::rc::Rc;

use contract::{BookId, QuestionCard, RoundRequest};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::book::choice::Choice;
use crate::error::BackendError;
use crate::questions::listing::rows;
use crate::refusal::refusal;
use crate::screens::practise_button::PractiseButton;
use crate::screens::videos::try_again::TryAgain;
use crate::screens::videos::watched::Watched;
use crate::videos::written::from_marks;

#[derive(Clone, PartialEq)]
struct Written {
    choice: Choice,
    /// How many questions a round on the marks would choose from.
    total: u32,
    cards: Vec<QuestionCard>,
    labels: Vec<Option<String>>,
}

async fn written(backend: Rc<dyn Backend>, book: BookId) -> Result<Written, BackendError> {
    let marks = backend.marks(book).await?;
    let asked = backend.questions(book).await?;
    let choice = Choice::of_marks(book, &backend.book(book).await?.book.title);
    let request = RoundRequest {
        scope: choice.scope(),
        limit: Some(1),
    };
    Ok(Written {
        total: backend.round(&request).await?.total,
        choice,
        cards: from_marks(&asked.cards, &marks),
        labels: backend.labels(book).await?,
    })
}

/// The questions as they appear, and the way to practise from the first on.
/// `count` is how many the run has saved, so that a new one is fetched, and
/// `left` how many marks can be tried again.
#[component]
pub(crate) fn Proposed(book: BookId, count: u32, left: u32, watched: Watched) -> Element {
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
    if written.cards.is_empty() && left == 0 {
        return rsx! {};
    }
    rsx! {
        div { class: "actions",
            if written.total > 0 {
                PractiseButton {
                    choice: written.choice.clone(),
                    words: "Practise these",
                    total: written.total,
                }
            }
            if left > 0 {
                TryAgain { book, left, watched }
            }
        }
        if !written.cards.is_empty() {
            ul { class: "proposed-marks",
                for row in rows(&written.cards, &[], &written.labels) {
                    li { key: "{row.card.id.uuid()}",
                        p { {row.text} }
                    }
                }
            }
        }
    }
}
