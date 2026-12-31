use contract::BookId;
use dioxus::prelude::*;

use crate::place::Place;
use crate::scenery::mood::Mood;
use crate::screens::heading::Heading;
use crate::screens::load::{Failed, Waiting};
use crate::screens::videos::reading::{Halted, Reading, Told};
use crate::screens::videos::watched::{Watched, use_way};
use crate::videos::way::Way;

/// The pencil marks of a book, at whatever step they are.
#[component]
pub(crate) fn MarksScreen(book: BookId) -> Element {
    let watched = use_way(book);
    rsx! {
        div { class: "marks-screen",
            a { class: "button back", href: Place::Book { book }.address(), "Back to the book" }
            Step { watched }
        }
    }
}

#[component]
fn Step(watched: Watched) -> Element {
    let again = use_callback(move |()| {
        let mut watched = watched;
        watched.restart();
    });
    let found = match &*watched.read() {
        None => return rsx! { Waiting { what: "your marks" } },
        Some(Err(why)) => return rsx! { Failed { why: why.clone(), retry: again } },
        Some(Ok(found)) => found.clone(),
    };
    match found {
        Way::Off(why) => rsx! {
            Told { mood: Mood::Asleep, line: "I cannot watch videos here.",
                Heading { text: "Pencil marks" }
                p { "Videos cannot be read here: {why}." }
            }
        },
        Way::Add => rsx! {
            Told { mood: Mood::Idle, line: "Show me your pencil.",
                Heading { text: "Pencil marks" }
            }
        },
        Way::Reading(video) => rsx! { Reading { video, watched } },
        Way::Halted(video) => rsx! {
            Told { mood: Mood::Asleep, line: "I stopped on the way.",
                Halted { video, watched }
            }
        },
        _ => rsx! {
            Told { mood: Mood::Glad, line: "I found your pencil.",
                Heading { text: "Your marks" }
            }
        },
    }
}
