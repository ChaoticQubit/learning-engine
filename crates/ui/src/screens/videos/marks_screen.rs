use contract::BookId;
use dioxus::prelude::*;

use crate::place::Place;
use crate::scenery::mood::Mood;
use crate::screens::heading::Heading;
use crate::screens::load::{Failed, Waiting};
use crate::screens::videos::film_button::FilmButton;
use crate::screens::videos::look_over::LookOver;
use crate::screens::videos::reading::{Halted, Reading, Says, Told};
use crate::screens::videos::send_bar::SendBar;
use crate::screens::videos::uploads::Uploads;
use crate::screens::videos::watched::{Watched, use_way};
use crate::screens::videos::writing::Writing;
use crate::videos::way::Way;

/// The pencil marks of a book, at whatever step they are.
#[component]
pub(crate) fn MarksScreen(book: BookId) -> Element {
    let uploads = use_context::<Uploads>();
    let watched = use_way(book);
    rsx! {
        div { class: "marks-screen",
            a { class: "button back", href: Place::Book { book }.address(), "Back to the book" }
            if let Some(sending) = uploads.of(book) {
                SendBar { book, sending }
            } else {
                Step { book, watched }
            }
        }
    }
}

#[component]
fn Step(book: BookId, watched: Watched) -> Element {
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
                FilmButton { book }
            }
        },
        Way::Reading(video) => rsx! { Reading { video, watched } },
        Way::Halted(video) => rsx! {
            Told { mood: Mood::Asleep, line: "I stopped on the way.",
                Halted { video, watched }
                FilmButton { book, label: "Film these again", how: false }
            }
        },
        Way::Look { halted } => rsx! {
            Says { mood: Mood::Glad, line: "Your pencil, or a scratch?" }
            if let Some(video) = halted {
                section { class: "panel",
                    Halted { video, watched }
                }
            }
            LookOver { book, watched, after_run: false }
        },
        Way::Writing(asked) => rsx! { Writing { book, asked, left: 0, watched } },
        Way::Written { asked, left } => rsx! {
            Writing { book, asked, left, watched }
            LookOver { book, watched, after_run: true }
        },
    }
}
