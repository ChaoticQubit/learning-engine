use std::collections::BTreeSet;
use std::rc::Rc;

use contract::{BookId, BookScore};
use dioxus::prelude::*;

use crate::book::outline::Outline;
use crate::score_shown::{ScoreShown, score_shown};
use crate::screens::book::actions::{Actions, More};
use crate::screens::book::contents::Contents;
use crate::screens::book::head::Head;
use crate::screens::book::opened::Opened;
use crate::screens::load::use_load;
use crate::screens::videos::entry::MarksEntry;

/// One book: how well it is known, its chapters, and what to do with it.
#[component]
pub(crate) fn BookScreen(book: BookId) -> Element {
    let loaded = use_load("this book", move |backend| async move {
        let view = backend.book(book).await?;
        let score = backend.score(book).await?;
        let sections = backend.sections(book).await?;
        Ok((view.book.title, score, Rc::new(Outline::new(sections))))
    });
    match loaded {
        Ok(((title, score, outline), _)) => rsx! { Shown { book, title, score, outline } },
        Err(shown) => shown,
    }
}

#[component]
fn Shown(book: BookId, title: String, score: BookScore, outline: Rc<Outline>) -> Element {
    let opened = Opened {
        open: use_signal(BTreeSet::new),
        last: use_signal(|| None),
    };
    let facts = match score_shown(Some(&Ok(score))) {
        ScoreShown::Known(words) => format!("{}. {}, {}.", words.lasts, words.answered, words.due),
        _ => "No questions yet.".to_owned(),
    };
    rsx! {
        Head { title: title.clone(), facts, due: score.due > 0, outline: outline.clone(), opened }
        Actions { book, title, questions: score.questions, outline: outline.clone(), opened }
        MarksEntry { book, questions: score.questions }
        Contents { book, outline, opened }
        More { book }
    }
}
