use std::rc::Rc;

use contract::{BookId, PageIndex, QuestionId, Rect};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::screens::page::mark::Mark;

/// The question whose passage the learner is looking for.
#[derive(Clone, Copy)]
pub(crate) struct Sought(pub(crate) Signal<Option<QuestionId>>);

/// The boxes of the passage on `page`, none when it is not to be found.
pub(crate) fn use_sought(book: BookId, page: u32) -> Vec<Rect> {
    let backend = use_context::<Rc<dyn Backend>>();
    let sought = use_context::<Sought>().0;
    let boxes = use_resource(move || {
        let (backend, question) = (Rc::clone(&backend), sought());
        async move {
            match question {
                Some(question) => passage(&*backend, book, page, question).await,
                None => Vec::new(),
            }
        }
    });
    boxes().unwrap_or_default()
}

async fn passage(
    backend: &dyn Backend,
    book: BookId,
    page: u32,
    question: QuestionId,
) -> Vec<Rect> {
    let asked = backend.questions(book).await;
    let cards = asked.map(|asked| asked.cards).unwrap_or_default();
    let card = cards.into_iter().find(|card| card.id == question);
    let quotes = card.map(|card| card.quotes).unwrap_or_default();
    let here = quotes
        .into_iter()
        .filter(|quote| quote.page == PageIndex::new(page));
    here.flat_map(|quote| quote.boxes).collect()
}

/// The marks of the passage. The first one is brought into view.
#[component]
pub(crate) fn SoughtMarks(places: Vec<Rect>) -> Element {
    rsx! {
        for (index, place) in places.into_iter().enumerate() {
            Mark { key: "{index}", class: "underline sought", place, show: index == 0 }
        }
    }
}
