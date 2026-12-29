use std::rc::Rc;

use contract::{Round, RoundRequest};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::book::choice::Choice;
use crate::error::BackendError;
use crate::place::Place;
use crate::refusal::refusal;
use crate::screens::address::go;
use crate::screens::chosen::out_of_date;
use crate::screens::icon::{Icon, Picture};
use crate::screens::practice::Practice;

/// How many questions the ticks hold, from what, and the way to start. `turn`
/// goes up when the trees have to be loaded again.
#[component]
pub(crate) fn Bar(turn: Signal<u32>) -> Element {
    let practice = use_context::<Practice>();
    let mut stale = use_signal(|| false);
    let counted = use_count(practice);
    use_effect(move || {
        let gone = matches!(&*counted.read(), Some(Some(Err(why))) if out_of_date(why));
        if gone {
            stale.set(true);
            turn += 1;
            practice.tick(|choice| *choice = Choice::default());
        }
    });
    let words = practice.ticks.read().words();
    let empty = practice.ticks.read().is_empty();
    rsx! {
        div { class: "pick-bar", role: "status",
            if empty && stale() {
                p { "The book changed. Tick again." }
            } else if empty {
                p { "Tick a book, a chapter or a section." }
            } else {
                match &*counted.read() {
                    Some(Some(Ok(round))) => rsx! { Start { total: round.total, words } },
                    Some(Some(Err(why))) => rsx! { p { class: "failed", {refusal(why)} } },
                    _ => rsx! { p { "Counting…" } },
                }
            }
        }
    }
}

/// The program counts what the ticks hold. One card is asked for, as only the
/// total is shown.
fn use_count(practice: Practice) -> Resource<Option<Result<Round, BackendError>>> {
    let backend = use_context::<Rc<dyn Backend>>();
    use_resource(move || {
        let backend = Rc::clone(&backend);
        let scope = practice.ticks.read().scope();
        async move {
            if scope.0.is_empty() {
                return None;
            }
            let limit = Some(1);
            Some(backend.round(&RoundRequest { scope, limit }).await)
        }
    })
}

#[component]
fn Start(total: u32, words: String) -> Element {
    let practice = use_context::<Practice>();
    let questions = if total == 1 { "question" } else { "questions" };
    rsx! {
        p { "{total} {questions} from {words}" }
        if total > 0 {
            button {
                class: "main",
                r#type: "button",
                onclick: move |_| {
                    practice.choose(practice.ticks.peek().clone());
                    go(Place::Chosen);
                },
                "Practise "
                span { class: "number", "{total}" }
                Icon { picture: Picture::Go }
            }
        }
    }
}
