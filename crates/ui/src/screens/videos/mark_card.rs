use std::rc::Rc;

use contract::{Mark, MarkState};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::page_name::page_name;
use crate::refusal::refusal;
use crate::screens::videos::look_over::{Found, Looking};
use crate::screens::videos::page_dialog::PageName;
use crate::videos::look::state_of;
use crate::videos::sentence::{Piece, in_its_sentence};

/// One mark: its words in their sentence, and what the learner says of it.
#[component]
pub(crate) fn MarkCard(mark: Mark, found: Rc<Found>, looking: Looking, unsure: bool) -> Element {
    let state = state_of(&mark, &looking.said.read());
    let removed = state == MarkState::Removed;
    let id = mark.found.id;
    let words = format!("mark-{}", id.uuid());
    let text = found
        .views
        .get(&mark.page.get())
        .map(|view| view.text.as_str());
    let pieces = match text {
        Some(text) => in_its_sentence(text, mark.found.ranges.as_slice()),
        None => vec![Piece {
            text: mark.found.words.as_str().to_owned(),
            marked: true,
        }],
    };
    let say = use_say(looking);
    rsx! {
        li { class: if removed { "mark-card left-out" } else { "mark-card" },
            p { id: words.clone(), class: "words",
                for (at, piece) in pieces.into_iter().enumerate() {
                    if piece.marked {
                        mark { key: "{at}", {piece.text} }
                    } else {
                        span { key: "{at}", {piece.text} }
                    }
                }
            }
            div { class: "row",
                if unsure {
                    PageLink { mark: mark.clone(), found: Rc::clone(&found), looking }
                    button {
                        r#type: "button",
                        aria_pressed: state == MarkState::Kept,
                        aria_describedby: words.clone(),
                        onclick: move |_| say.call((id, MarkState::Kept)),
                        "Keep"
                    }
                    button {
                        r#type: "button",
                        aria_pressed: removed,
                        aria_describedby: words.clone(),
                        onclick: move |_| say.call((id, MarkState::Removed)),
                        "Remove"
                    }
                } else {
                    if removed {
                        span { class: "quiet", role: "status", "Left out" }
                    }
                    button {
                        r#type: "button",
                        aria_describedby: words.clone(),
                        onclick: move |_| {
                            let next = if removed { MarkState::Kept } else { MarkState::Removed };
                            say.call((id, next));
                        },
                        if removed { "Put it back" } else { "Leave out" }
                    }
                }
            }
        }
    }
}

#[component]
fn PageLink(mark: Mark, found: Rc<Found>, looking: Looking) -> Element {
    let mut shown = looking.shown;
    let name = page_name(mark.page.get(), &found.labels);
    let opener = format!("open-{}", mark.found.id.uuid());
    let open = PageName {
        page: mark.page,
        name: name.clone(),
        opener: opener.clone(),
    };
    rsx! {
        button {
            id: opener,
            class: "page-link",
            r#type: "button",
            aria_haspopup: "dialog",
            onclick: move |_| shown.set(Some(open.clone())),
            {name}
        }
    }
}

/// Tells the program what the learner said, then shows it.
fn use_say(looking: Looking) -> Callback<(contract::HighlightId, MarkState)> {
    let backend = use_context::<Rc<dyn Backend>>();
    let (mut said, mut failed) = (looking.said, looking.failed);
    use_callback(move |(id, state)| {
        let backend = Rc::clone(&backend);
        spawn(async move {
            let done = match state {
                MarkState::Removed => backend.remove_mark(id).await,
                _ => backend.keep_mark(id).await,
            };
            match done {
                Ok(()) => {
                    said.write().insert(id, state);
                    failed.set(None);
                }
                Err(why) => failed.set(Some(refusal(&why))),
            }
        });
    })
}
