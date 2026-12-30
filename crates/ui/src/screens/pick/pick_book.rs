use std::collections::BTreeSet;
use std::rc::Rc;

use contract::BookId;
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::book::choice::Choice;
use crate::book::counted::counted;
use crate::book::outline::{Line, Outline};
use crate::error::BackendError;
use crate::score_shown::ScoreShown;
use crate::screens::load::{Failed, Waiting};
use crate::screens::practice::Practice;
use crate::screens::rows::row::{Row, Said};
use crate::screens::score_of::use_score;

/// A book to tick, and once opened its chapters and sections.
#[component]
pub(crate) fn PickBook(book: BookId, title: String) -> Element {
    let mut practice = use_context::<Practice>();
    let (score, _) = use_score(book);
    let open = practice.opened.read().contains(&book);
    let quiet = score == ScoreShown::NoQuestions;
    let note = match score {
        ScoreShown::Known(words) => format!("{}, {}", words.lasts, words.due),
        ScoreShown::NoQuestions => "No questions".to_owned(),
        ScoreShown::Failed(why) => why,
        ScoreShown::Waiting => "Reading the score…".to_owned(),
    };
    let said = Said {
        depth: 0,
        title: title.clone(),
        note,
        quiet,
        open: Some(open),
    };
    let tick = practice.ticks.read().book_tick(book);
    let press = move |()| {
        practice.tick(|choice: &mut Choice| match quiet {
            true => choice.untick_book(book),
            false => choice.toggle_book(book, &title),
        });
    };
    let flip = move |()| {
        let closed = practice.opened.write().remove(&book);
        if !closed {
            practice.opened.write().insert(book);
        }
    };
    rsx! {
        Row { said, tick: Some(tick), href: None, press, flip }
        if open {
            PickSections { book }
        }
    }
}

#[component]
fn PickSections(book: BookId) -> Element {
    let backend = use_context::<Rc<dyn Backend>>();
    let practice = use_context::<Practice>();
    let open = use_signal(|| None::<BTreeSet<usize>>);
    let mut loaded = use_resource(move || {
        let backend = Rc::clone(&backend);
        async move {
            let sections = backend.sections(book).await?;
            Ok::<_, BackendError>(Rc::new(Outline::new(sections)))
        }
    });
    let again = use_callback(move |()| loaded.restart());
    let outline = match &*loaded.read() {
        None => return rsx! { li { class: "under", Waiting { what: "the chapters" } } },
        Some(Err(why)) => {
            return rsx! { li { class: "under", Failed { why: why.clone(), retry: again } } };
        }
        Some(Ok(outline)) => outline.clone(),
    };
    let shown = open().unwrap_or_else(|| above_ticked(&practice.ticks.peek(), book, &outline));
    rsx! {
        for line in outline.visible(&shown) {
            PickLine { key: "{line.at}", book, line, outline: outline.clone(), open, shown: shown.clone() }
        }
    }
}

/// The sections to open so that each ticked one can be seen.
fn above_ticked(choice: &Choice, book: BookId, outline: &Outline) -> BTreeSet<usize> {
    let mut open = BTreeSet::new();
    for held in choice.sections_of(book) {
        let mut above = outline.parent(held);
        while let Some(section) = above {
            open.insert(section);
            above = outline.parent(section);
        }
    }
    open
}

#[component]
fn PickLine(
    book: BookId,
    line: Line,
    outline: Rc<Outline>,
    open: Signal<Option<BTreeSet<usize>>>,
    shown: BTreeSet<usize>,
) -> Element {
    let practice = use_context::<Practice>();
    let at = line.at;
    let Some(section) = outline.section(at) else {
        return rsx! {};
    };
    let below = !outline.children(Some(at)).is_empty();
    let said = Said {
        depth: line.depth.saturating_add(1),
        title: section.title.clone(),
        note: counted(section.questions, section.due),
        quiet: section.questions == 0,
        open: below.then(|| shown.contains(&at)),
    };
    let tick = practice.ticks.read().tick(book, &outline, at);
    let ticked = outline.clone();
    let press = move |()| practice.tick(|choice| choice.toggle(book, &ticked, at));
    let flip = move |()| {
        let mut next = shown.clone();
        if !next.remove(&at) {
            next.insert(at);
        }
        open.set(Some(next));
    };
    rsx! {
        Row { said, tick: Some(tick), href: None, press, flip }
    }
}
