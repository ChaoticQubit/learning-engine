use contract::Verdict;
use dioxus::prelude::*;

use crate::event::Event;
use crate::screens::icon::{Icon, Picture};
use crate::screens::more::More;
use crate::screens::questions::rewrite::Rewrite;
use crate::screens::study::answered::Answered;
use crate::screens::study::focus::take_focus;
use crate::screens::study::last_word::LastWord;
use crate::screens::study::passage::Passage;
use crate::session::Session;
use crate::study::result::{Tone, back};

/// How the reply went.
#[component]
pub(crate) fn Shown(session: Signal<Session>, step: Callback<Event>, verdict: Verdict) -> Element {
    let is_last = session.read().outcomes().len() + 1 == session.read().total();
    let tone = Tone::of(&verdict);
    let next = if is_last { "Finish" } else { "Next question" };
    let rewritten = use_signal(|| false);
    let overrules = session.read().can_overrule() && !rewritten();
    let concedes = session.read().can_concede() && !rewritten();
    let question = session.read().card().map(|card| card.question);
    let worn = question
        .zip(verdict.book)
        .filter(|_| verdict.needs_rewrite && matches!(tone, Tone::Wrong | Tone::Guessed));
    rsx! {
        Answered { session, solution: verdict.solution.clone(), tone }
        div { class: "verdict",
            div {
                h2 { class: tone.class(), aria_describedby: "question reason", {tone.title()} }
                if let Some(back) = back(verdict.due, js_sys::Date::now() as i64) {
                    p { class: "back", {back} }
                }
            }
            button {
                class: "main",
                r#type: "button",
                onmounted: take_focus,
                onclick: move |_| step.call(Event::Next),
                {next}
                Icon { picture: Picture::Go }
            }
        }
        if let Some(reading) = &verdict.reading {
            p { id: "reason", class: "reason", "{reading.reason}" }
        }
        Passage { verdict: verdict.clone(), question }
        if overrules || concedes || worn.is_some() {
            div { class: "actions",
                LastWord { step, right: overrules, wrong: false }
                if concedes || worn.is_some() {
                    More {
                        LastWord { step, right: false, wrong: concedes }
                        if let Some((question, book)) = worn {
                            Rewrite { book, question, saved: rewritten }
                        }
                    }
                }
            }
        }
    }
}
