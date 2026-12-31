use contract::BookId;
use dioxus::prelude::*;

use crate::place::Place;
use crate::screens::videos::watched::use_way;
use crate::videos::told::step_words;
use crate::videos::way::Way;

/// On the book's screen: where its pencil marks are.
#[component]
pub(crate) fn MarksEntry(book: BookId) -> Element {
    let watched = use_way(book);
    let shown = watched.read().clone();
    let said = match &shown {
        Some(Ok(Way::Reading(video))) => Some(format!("Your video: {}", step_words(video))),
        Some(Ok(Way::Halted(_))) => Some("Your video stopped".to_owned()),
        Some(Ok(Way::Look { .. })) => Some("Look over your marks".to_owned()),
        Some(Ok(Way::Writing(_))) => Some("Questions from your marks".to_owned()),
        Some(Ok(Way::Written(_))) => Some("Your marks".to_owned()),
        _ => None,
    };
    rsx! {
        div { class: "marks-entry",
            if let Some(said) = said {
                a { class: "button", href: Place::Marks { book }.address(), {said} }
            } else if let Some(Ok(Way::Off(why))) = shown {
                p { class: "quiet", "No pencil marks here: {why}." }
            }
        }
    }
}
