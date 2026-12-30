use std::rc::Rc;

use contract::{Code, Round as Cards, RoundRequest, StudyCards};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::book::choice::Choice;
use crate::error::BackendError;
use crate::place::Place;
use crate::screens::load::{Failed, Waiting};
use crate::screens::practice::Practice;
use crate::screens::study::studying::Round;

/// The most cards the program gives for one round.
const MOST: u32 = 200;

/// What the end of a round on a choice says and offers.
#[derive(Clone, PartialEq)]
struct After {
    choice: Choice,
    again: Signal<u32>,
}

/// Whether a number that was chosen is no longer in its book.
pub(crate) fn out_of_date(why: &BackendError) -> bool {
    matches!(why, BackendError::Answered(body) if body.code == Code::OutOfDate)
}

/// Studying what was chosen.
#[component]
pub(crate) fn ChosenStudy() -> Element {
    let again = use_signal(|| 0_u32);
    rsx! {
        for turn in [again()] {
            Turn { key: "{turn}", again }
        }
    }
}

#[component]
fn Turn(again: Signal<u32>) -> Element {
    let practice = use_context::<Practice>();
    let choice = use_hook(|| practice.chosen());
    let backend = use_context::<Rc<dyn Backend>>();
    let scope = choice.scope();
    let nothing = scope.0.is_empty();
    let mut loaded = use_resource(move || {
        let (backend, scope) = (Rc::clone(&backend), scope.clone());
        let limit = Some(MOST);
        async move { backend.round(&RoundRequest { scope, limit }).await }
    });
    let retry = use_callback(move |()| loaded.restart());
    if nothing {
        return rsx! { Gone { said: "Nothing is chosen.", choice } };
    }
    match &*loaded.read() {
        None => rsx! { Waiting { what: "your questions" } },
        Some(Err(why)) if out_of_date(why) => rsx! {
            Gone { said: "The book changed. Choose again.", choice }
        },
        Some(Err(why)) => rsx! { Failed { why: BackendError::clone(why), retry } },
        Some(Ok(cards)) => rsx! { Studying { cards: cards.clone(), choice, again } },
    }
}

#[component]
fn Gone(said: &'static str, choice: Choice) -> Element {
    let back = back_to(&choice).unwrap_or(Place::Pick);
    rsx! {
        p { role: "alert", {said} }
        a { class: "button main", href: back.address(), "Choose" }
    }
}

#[component]
fn Studying(cards: Cards, choice: Choice, again: Signal<u32>) -> Element {
    use_context_provider(|| After { choice, again });
    let shown = cards.cards.len();
    let total = cards.total;
    let round = StudyCards {
        cards: cards.cards,
        left_out: cards.left_out,
    };
    rsx! {
        if shown < total as usize {
            p { class: "quiet", "{shown} of {total} this time" }
        }
        Round { cards: round }
    }
}

/// The book of a choice made in one book.
fn back_to(choice: &Choice) -> Option<Place> {
    match choice.books().as_slice() {
        [book] => Some(Place::Book { book: *book }),
        _ => None,
    }
}

/// The end of a round: after a choice what was practised, once more, and back
/// to the book. After what is due, back to Today.
#[component]
pub(crate) fn AfterRound() -> Element {
    let Some(mut after) = try_use_context::<After>() else {
        return rsx! {
            a { class: "button main", href: Place::Today.address(), "Back to Today" }
        };
    };
    let back = back_to(&after.choice);
    let (to, label) = match back {
        Some(book) => (book, "Back to the book"),
        None => (Place::Today, "Back to Today"),
    };
    rsx! {
        p { "You practised {after.choice.words()}." }
        div { class: "actions",
            button {
                class: "main",
                r#type: "button",
                onclick: move |_| after.again += 1,
                "Again"
            }
            a { class: "button", href: to.address(), {label} }
        }
    }
}
