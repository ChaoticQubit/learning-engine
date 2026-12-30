use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use contract::{BookId, Mark, MarkQuestionsState, PageIndex, PageView};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::error::BackendError;
use crate::page_name::page_name;
use crate::screens::load::use_load;
use crate::screens::videos::film_button::FilmButton;
use crate::screens::videos::make_button::MakeButton;
use crate::screens::videos::mark_card::MarkCard;
use crate::screens::videos::page_dialog::{PageDialog, PageName};
use crate::screens::videos::watched::Watched;
use crate::videos::gave_nothing::gave_nothing;
use crate::videos::look::{Looked, Said, of_pages};
use crate::videos::way::fresh;

/// What the marks to look over are shown with.
#[derive(PartialEq)]
pub(crate) struct Found {
    pub(crate) marks: Vec<Mark>,
    pub(crate) labels: Vec<Option<String>>,
    pub(crate) views: BTreeMap<u32, PageView>,
    /// Why parts of the newest video gave nothing.
    nothing: Vec<String>,
}

/// What the learner does on this screen, and the page they look at.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Looking {
    pub(crate) said: Signal<Said>,
    pub(crate) shown: Signal<Option<PageName>>,
    pub(crate) failed: Signal<Option<String>>,
}

async fn found(backend: Rc<dyn Backend>, book: BookId) -> Result<Rc<Found>, BackendError> {
    let idle = backend.mark_questions(book).await?.state == MarkQuestionsState::Idle;
    let mut marks = backend.marks(book).await?;
    marks.retain(|mark| fresh(mark, idle));
    marks.sort_by_key(|mark| mark.page.get());
    let mut views = BTreeMap::new();
    let pages: BTreeSet<u32> = marks.iter().map(|mark| mark.page.get()).collect();
    for page in pages {
        views.insert(page, backend.page(book, PageIndex::new(page)).await?);
    }
    let nothing = match backend.videos(book).await?.last() {
        Some(video) => gave_nothing(&backend.video_pages(video.id).await?),
        None => Vec::new(),
    };
    Ok(Rc::new(Found {
        labels: backend.labels(book).await?,
        marks,
        views,
        nothing,
    }))
}

/// Every mark that has no question yet, the unsure ones first. `after_run`
/// is set below the questions of a run, where an empty list says nothing.
#[component]
pub(crate) fn LookOver(book: BookId, watched: Watched, after_run: bool) -> Element {
    let looking = Looking {
        said: use_signal(Said::new),
        shown: use_signal(|| None),
        failed: use_signal(|| None),
    };
    let loaded = use_load("your marks", move |backend| found(backend, book));
    let found = match loaded {
        Ok((found, _)) => found,
        Err(shown) => return shown,
    };
    if after_run && found.marks.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "panel look-over",
            Listed { found: Rc::clone(&found), looking, after_run }
            if let Some(why) = (looking.failed)() {
                p { class: "failed", role: "alert", {why} }
            }
            MakeButton { book, found: Rc::clone(&found), said: looking.said, watched }
            if found.marks.is_empty() && found.nothing.is_empty() {
                FilmButton { book, label: "Film these again", how: false }
            }
            if !found.nothing.is_empty() {
                details { class: "gave-nothing",
                    summary { {found.nothing.join(", ")} }
                    FilmButton { book, label: "Film these again", how: false, plain: true }
                }
            }
        }
        PageDialog { book, found, shown: looking.shown }
    }
}

#[component]
fn Listed(found: Rc<Found>, looking: Looking, after_run: bool) -> Element {
    let Looked { unsure, pages } = of_pages(&found.marks);
    let count = found.marks.len();
    let marks = if count == 1 { "mark" } else { "marks" };
    let title = match count {
        0 => "No marks found".to_owned(),
        _ => format!("{count} {marks} to look over"),
    };
    rsx! {
        if !after_run {
            h1 { tabindex: "-1", {title} }
        }
        if !unsure.is_empty() {
            h2 { "Is this a mark?" }
            ul { class: "found-marks unsure",
                for mark in unsure {
                    MarkCard { key: "{mark.found.id.uuid()}", mark, found: Rc::clone(&found), looking, unsure: true }
                }
            }
        }
        for (page, marks) in pages {
            PageMarks { key: "{page.get()}", page, marks, found: Rc::clone(&found), looking }
        }
    }
}

#[component]
fn PageMarks(page: PageIndex, marks: Vec<Mark>, found: Rc<Found>, looking: Looking) -> Element {
    let mut shown = looking.shown;
    let name = page_name(page.get(), &found.labels);
    let opener = format!("page-{}", page.get());
    let open = PageName {
        page,
        name: name.clone(),
        opener: opener.clone(),
    };
    rsx! {
        section { class: "marked-page",
            h2 {
                button {
                    id: opener,
                    r#type: "button",
                    aria_haspopup: "dialog",
                    class: "page-link",
                    onclick: move |_| shown.set(Some(open.clone())),
                    {name}
                }
            }
            ul { class: "found-marks",
                for mark in marks {
                    MarkCard { key: "{mark.found.id.uuid()}", mark, found: Rc::clone(&found), looking, unsure: false }
                }
            }
        }
    }
}
