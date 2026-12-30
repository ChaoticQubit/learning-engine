use contract::BookId;
use dioxus::prelude::*;

use crate::place::Place;
use crate::screens::videos::film_button::FilmButton;
use crate::screens::videos::try_again::TryAgain;
use crate::screens::videos::uploads::Uploads;
use crate::screens::videos::watched::use_way;
use crate::videos::told::step_words;
use crate::videos::way::Way;

/// On the book's screen: the way to add pencil marks, or where they are.
#[component]
pub(crate) fn MarksEntry(book: BookId) -> Element {
    let uploads = use_context::<Uploads>();
    let watched = use_way(book);
    let shown = watched.read().clone();
    let said = if uploads.of(book).is_some() {
        Some("Sending your video".to_owned())
    } else {
        match &shown {
            Some(Ok(Way::Reading(video))) => Some(format!("Your video: {}", step_words(video))),
            Some(Ok(Way::Halted(_))) => Some("Your video stopped".to_owned()),
            Some(Ok(Way::Look { .. })) => Some("Look over your marks".to_owned()),
            Some(Ok(Way::Writing(_))) => Some("Questions from your marks".to_owned()),
            _ => None,
        }
    };
    rsx! {
        div { class: "marks-entry",
            if let Some(said) = said {
                a { class: "button", href: Place::Marks { book }.address(), {said} }
            } else {
                match shown {
                    Some(Ok(Way::Add)) => rsx! { FilmButton { book } },
                    Some(Ok(Way::Written { left, .. })) => rsx! {
                        FilmButton { book }
                        if left > 0 {
                            TryAgain { book, left, watched }
                        }
                        a { href: Place::Marks { book }.address(), "Your marks" }
                    },
                    Some(Ok(Way::Off(why))) => rsx! {
                        p { class: "quiet", "No pencil marks here: {why}." }
                    },
                    _ => rsx! {},
                }
            }
        }
    }
}
