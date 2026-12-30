use dioxus::prelude::*;

use crate::outgoing::Outgoing;
use crate::phase::Phase;
use crate::scenery::mood::Mood;
use crate::screens::scenery::wick::Wick;
use crate::session::Session;
use crate::study::result::Tone;
use crate::study::wick_line::{asking_line, marked_line};

/// Wick beside the question, with a word about it. Screen readers hear the mark
/// from the screen's own region, so the bubble is not one.
#[component]
pub(crate) fn Beside(session: Signal<Session>) -> Element {
    let session = session.read();
    let (mood, line) = manner(&session);
    rsx! {
        div { class: "by",
            p { class: "bubble", {line} }
            Wick { mood, plate: "Pet Wick", class: "" }
        }
    }
}

fn manner(session: &Session) -> (Mood, &'static str) {
    let asking = asking_line(session.outcomes().len(), session.total());
    match session.phase() {
        Phase::Sending(pending) if matches!(pending.outgoing, Outgoing::Ruling { .. }) => {
            (Mood::Chewing, "Chewing on your answer.")
        }
        Phase::Shown(verdict) => {
            let tone = Tone::of(verdict);
            (tone.mood(), marked_line(tone))
        }
        Phase::Unsure(_) => (Mood::Idle, "You tell me. I only carry the lamps."),
        Phase::Failed(..) => (Mood::Idle, "That did not get through."),
        Phase::Done => (Mood::Asleep, "That was the way for now."),
        _ => (Mood::Idle, asking),
    }
}
