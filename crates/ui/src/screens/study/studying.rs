use std::rc::Rc;

use contract::{Grade, StudyCards};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::event::Event;
use crate::new_id::new_id;
use crate::outgoing::send;
use crate::phase::Phase;
use crate::screens::load::{Waiting, use_load};
use crate::screens::study::asking::Asking;
use crate::screens::study::attempt::{Attempt, use_attempt};
use crate::screens::study::done::Done;
use crate::screens::study::failed::SendFailed;
use crate::screens::study::keyboard::asked_by;
use crate::screens::study::unsure::Unsure;
use crate::screens::study::verdict::Shown;
use crate::session::Session;
use crate::study::ask_text::ask_text;

/// The most questions one round asks.
const ROUND: u32 = 20;

/// Studying what is due.
#[component]
pub(crate) fn Study() -> Element {
    let due = use_load("your questions", |backend| async move {
        backend.cards(ROUND).await
    });
    match due {
        Ok((cards, _)) => rsx! { Round { cards } },
        Err(shown) => shown,
    }
}

#[component]
fn Round(cards: StudyCards) -> Element {
    let session = use_signal(|| Session::new(cards.clone()));
    let step = use_step(session);
    let attempt = use_attempt();
    let number = session.read().outcomes().len();
    let total = session.read().total();
    rsx! {
        section {
            class: "study",
            tabindex: "-1",
            onkeydown: move |event| {
                let asked = asked_by(&session.read(), &event);
                if let Some(action) = asked {
                    event.prevent_default();
                    let (help, taken) = (attempt.help(), attempt.taken_ms());
                    step.call(Event::of(action, new_id(), help, taken));
                }
            },
            p { class: "announce", role: "status", {announced(session.read().phase())} }
            if number < total {
                p { class: "count", "Question {number + 1} of {total}" }
                for number in [number] {
                    Card { key: "{number}", session, step, attempt }
                }
            } else {
                Done { session }
            }
        }
    }
}

/// What a screen reader is told as soon as a reply is judged.
fn announced(phase: &Phase) -> &'static str {
    match phase {
        Phase::Shown(verdict) if verdict.grade == Grade::Good => "Right.",
        Phase::Shown(_) => "Not right.",
        Phase::Unsure(_) => "Were you right?",
        Phase::Asking | Phase::Sending(_) | Phase::Failed(..) | Phase::Done => "",
    }
}

/// Takes the session one event further, and sends what that asks to be sent.
fn use_step(mut session: Signal<Session>) -> Callback<Event> {
    let backend = use_context::<Rc<dyn Backend>>();
    let mut answered = use_signal(|| None::<Event>);
    let step = use_callback(move |event: Event| {
        let before = session.peek().clone();
        let was_sending = before.outgoing().is_some();
        let after = before.step(event);
        let outgoing = after.outgoing().filter(|_| !was_sending).cloned();
        session.set(after);
        if let Some(outgoing) = outgoing {
            let backend = Rc::clone(&backend);
            spawn(async move {
                answered.set(Some(send(backend.as_ref(), &outgoing).await));
            });
        }
    });
    use_effect(move || {
        if let Some(event) = answered() {
            step.call(event);
        }
    });
    step
}

/// The card being asked, in whatever state it is.
#[component]
fn Card(session: Signal<Session>, step: Callback<Event>, attempt: Attempt) -> Element {
    let phase = session.read().phase().clone();
    let asked = session.read().card().map(|card| ask_text(&card.ask));
    let is_over = !matches!(phase, Phase::Asking | Phase::Done);
    rsx! {
        if let Some(asked) = asked.filter(|_| is_over) {
            p { id: "question", class: "asked", {asked} }
        }
        match phase {
            Phase::Asking => rsx! { Asking { session, step, attempt } },
            Phase::Sending(_) => rsx! { Waiting { what: "the result" } },
            Phase::Failed(pending, why) => rsx! {
                SendFailed { session, step, pending, why }
            },
            Phase::Unsure(verdict) => rsx! { Unsure { session, step, verdict } },
            Phase::Shown(verdict) => rsx! { Shown { session, step, verdict } },
            Phase::Done => rsx! {},
        }
    }
}
