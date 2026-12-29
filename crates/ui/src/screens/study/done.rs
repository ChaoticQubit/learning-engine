use contract::{Grade, StudyCard};
use dioxus::prelude::*;

use crate::phase::Outcome;
use crate::screens::chosen::AfterRound;
use crate::screens::heading::Heading;
use crate::session::Session;
use crate::study::ask_text::ask_text;
use crate::study::result::Tone;
use crate::study::when::when;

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
    let lit = session
        .results()
        .filter(|(_, end)| end.grade == Some(Grade::Good) && !end.partly);
    let soonest = lit
        .filter_map(|(_, end)| end.due)
        .min_by_key(|due| due.as_millis());
    rsx! {
        Heading { text: title }
        if session.total() > 0 {
            Counts {
                right: session.count(Some(Grade::Good)),
                wrong: session.count(Some(Grade::Again)),
                left: session.count(None),
            }
        }
        if !dark.is_empty() {
            ul { class: "results",
                for (card, end) in dark.into_iter().take(NAMED) {
                    li { key: "{card.question.uuid()}",
                        p { {ask_text(&card.ask)} }
                        p { class: "back", "{ended(end)}, {when(end.due, now)}" }
                    }
                }
            }
        }
        if unnamed > 0 {
            p { class: "back", "And {unnamed} more." }
        }
        if let Some(due) = soonest {
            p { class: "back", "Next lit one {when(Some(due), now)}." }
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
        Some(_) => Tone::Wrong.title(),
        None => "Not counted",
    }
}

#[component]
fn Counts(right: usize, wrong: usize, left: usize) -> Element {
    rsx! {
        p { class: "counts",
            span { class: "good", "Right: {right}" }
            span { class: "bad", "Not right: {wrong}" }
            if left > 0 {
                span { "Left out: {left}" }
            }
        }
    }
}
