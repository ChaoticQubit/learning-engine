use contract::{Grade, StudyCard};
use dioxus::prelude::*;

use crate::phase::Outcome;
use crate::screens::chosen::AfterRound;
use crate::screens::heading::Heading;
use crate::session::Session;
use crate::study::ask_text::ask_text;
use crate::study::result::{Tone, ended_line, next_question};

/// The most questions named at the end; the rest are only counted.
const NAMED: usize = 6;

/// The end of a round: how many lamps are lit, and what comes back when.
#[component]
pub(crate) fn Done(session: Signal<Session>) -> Element {
    let session = session.read();
    let title = if session.total() == 0 {
        "Nothing is due"
    } else {
        "Done for now"
    };
    let now = js_sys::Date::now() as i64;
    let dark: Vec<(&StudyCard, &Outcome)> = session
        .results()
        .filter(|(_, end)| end.grade != Some(Grade::Good) || end.partly)
        .collect();
    let unnamed = dark.len().saturating_sub(NAMED);
    let next = next_question(session.results().map(|(_, end)| end.due), now);
    rsx! {
        Heading { text: title }
        if session.total() > 0 {
            Counts {
                right: session.count(Some(Grade::Good)),
                wrong: session.not_right(),
                guessed: session.guessed(),
                left: session.count(None),
            }
        }
        if !dark.is_empty() {
            ul { class: "results",
                for (card, end) in dark.into_iter().take(NAMED) {
                    li { key: "{card.question.uuid()}",
                        p { {ask_text(&card.ask)} }
                        p { class: "back", {ended_line(ended(end), end.due, now)} }
                    }
                }
            }
        }
        if unnamed > 0 {
            p { class: "back", "And {unnamed} more." }
        }
        if let Some(next) = next {
            p { class: "back", {next} }
        }
        if session.left_out() > 0 {
            p { class: "failed", "Questions that cannot be read: {session.left_out()}." }
        }
        AfterRound {}
    }
}

fn ended(end: &Outcome) -> &'static str {
    match end.grade {
        _ if end.partly => Tone::Partly.title(),
        _ if end.guessed => Tone::Guessed.title(),
        Some(_) => Tone::Wrong.title(),
        None => "Not counted",
    }
}

#[component]
fn Counts(right: usize, wrong: usize, guessed: usize, left: usize) -> Element {
    rsx! {
        p { class: "counts",
            span { class: "good", "Right: {right}" }
            span { class: "bad", "Not right: {wrong}" }
            if guessed > 0 {
                span { class: "guessed", "Guessed right: {guessed}" }
            }
            if left > 0 {
                span { "Left out: {left}" }
            }
        }
    }
}
