use contract::{Grade, Ruling, Verdict};
use dioxus::prelude::*;

use crate::event::Event;
use crate::screens::questions::rewrite::Rewrite;
use crate::screens::study::compare::Compare;
use crate::screens::study::focus::take_focus;
use crate::screens::study::last_word::LastWord;
use crate::session::Session;

/// How the reply went.
#[component]
pub(crate) fn Shown(session: Signal<Session>, step: Callback<Event>, verdict: Verdict) -> Element {
    let said = session.read().said().map(str::to_owned);
    let is_last = session.read().outcomes().len() + 1 == session.read().total();
    let reading = verdict.reading.clone();
    let partly = reading.as_ref().is_some_and(|r| r.ruling == Ruling::Partly);
    let (class, title) = match verdict.grade {
        _ if partly => ("partly", "Partly right"),
        Grade::Good => ("good", "Right"),
        Grade::Again | Grade::Unsure => ("bad", "Not right"),
    };
    let next = if is_last { "Finish" } else { "Next question" };
    let rewritten = use_signal(|| false);
    let overrules = session.read().can_overrule() && !rewritten();
    let concedes = session.read().can_concede() && !rewritten();
    let question = session.read().card().map(|card| card.question);
    let worn = question
        .zip(verdict.book)
        .filter(|_| verdict.needs_rewrite && verdict.grade == Grade::Again);
    rsx! {
        h1 { class, aria_describedby: "question reason", {title} }
        if let Some(reading) = reading {
            p { id: "reason", class: "reason", {reading.reason} }
        }
        Compare { said, verdict, question }
        if let Some((question, book)) = worn {
            Rewrite { book, question, saved: rewritten }
        }
        div { class: "actions",
            button {
                class: "main",
                r#type: "button",
                onmounted: take_focus,
                onclick: move |_| step.call(Event::Next),
                {next}
            }
            LastWord { step, right: overrules, wrong: concedes }
        }
    }
}
