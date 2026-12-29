use std::rc::Rc;

use contract::BookId;
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::book::counted::counted;
use crate::book::outline::{Line, Outline};
use crate::book::placed::{Placed, placed};
use crate::error::BackendError;
use crate::place::Place;
use crate::screens::book::opened::Opened;
use crate::screens::book::questions::Questions;
use crate::screens::rows::row::{Row, Said};

type Asking = Resource<Result<Option<Rc<Placed>>, BackendError>>;

/// The tree of a book. Only the open rows are drawn, and the questions are
/// asked for once the first section opens.
#[component]
pub(crate) fn Contents(book: BookId, outline: Rc<Outline>, opened: Opened) -> Element {
    let flat = outline.children(None).is_empty();
    let (questions, again) = use_questions(book, outline.clone(), opened, flat);
    let lines = outline.visible(&opened.open.read());
    rsx! {
        if flat {
            Questions { book, at: None, loaded: questions, again }
        } else {
            ul { class: "nodes",
                for line in lines {
                    Branch { key: "{line.at}", book, line, outline: outline.clone(), opened, questions, again }
                }
            }
        }
    }
}

fn use_questions(
    book: BookId,
    outline: Rc<Outline>,
    opened: Opened,
    flat: bool,
) -> (Asking, Callback<()>) {
    let backend = use_context::<Rc<dyn Backend>>();
    let wanted = use_memo(move || flat || !opened.open.read().is_empty());
    let mut answer = use_resource(move || {
        let (backend, outline, wanted) = (Rc::clone(&backend), outline.clone(), wanted());
        async move {
            if !wanted {
                return Ok(None);
            }
            let found = backend.questions(book).await?;
            Ok(Some(Rc::new(placed(&outline, &found.cards))))
        }
    });
    (answer, use_callback(move |()| answer.restart()))
}

#[component]
fn Branch(
    book: BookId,
    line: Line,
    outline: Rc<Outline>,
    opened: Opened,
    questions: Asking,
    again: Callback<()>,
) -> Element {
    let Some(section) = outline.section(line.at) else {
        return rsx! {};
    };
    let below = !outline.children(Some(line.at)).is_empty();
    let expandable = below || section.questions > 0;
    let open = opened.open.read().contains(&line.at);
    let said = Said {
        depth: line.depth,
        title: section.title.clone(),
        note: counted(section.questions, section.due),
        quiet: section.questions == 0,
        open: expandable.then_some(open),
    };
    let page = section.start.page.get();
    let href = (!expandable).then(|| Place::Page { book, page }.address());
    let at = line.at;
    let flip = use_callback(move |()| opened.flip(&outline, at));
    rsx! {
        Row { said, tick: None, href, press: flip, flip }
        if open && expandable {
            li { class: "under depth-{line.depth.min(4)}",
                Questions { book, at: Some(at), loaded: questions, again }
            }
        }
    }
}
