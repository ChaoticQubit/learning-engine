use contract::Grade;
use dioxus::prelude::*;

use crate::outgoing::Outgoing;
use crate::phase::Phase;
use crate::scenery::mood::Mood;
use crate::screens::scenery::wick::Wick;
use crate::session::Session;
use crate::study::result::Tone;
use crate::study::wick_line::{asking_line, done_line, marked_line};

/// Wick beside the question, with a word about it. Screen readers hear the mark
/// from the screen's own region, so the bubble is not one.
#[component]
pub(crate) fn Beside(session: Signal<Session>) -> Element {
    let session = session.read();
    let (mood, line) = match session.phase() {
        Phase::Done => at_the_end(&session),
        _ => manner(&session),
    };
    rsx! {
        div { class: "by",
            p { class: "bubble", {line} }
            Wick { mood, plate: "Pet Wick", class: "" }
        }
    }
}

fn at_the_end(session: &Session) -> (Mood, String) {
    let lit = session.count(Some(Grade::Good));
    let total = session.total();
    let mood = if total > 0 && lit * 2 >= total {
        Mood::Glad
    } else {
        Mood::Asleep
    };
    (mood, done_line(lit, total))
}

fn manner(session: &Session) -> (Mood, String) {
    let asking = asking_line(session.outcomes().len(), session.total());
    let (mood, line) = match session.phase() {
        Phase::Sending(pending) if matches!(pending.outgoing, Outgoing::Ruling { .. }) => {
            (Mood::Chewing, "Chewing on your answer.")
        }
        Phase::Shown(verdict) => {
            let tone = Tone::of(verdict);
            (tone.mood(), marked_line(tone))
        }
        Phase::Unsure(_) => (Mood::Idle, "You tell me. I only carry the lamps."),
        Phase::Failed(..) => (Mood::Idle, "That did not get through."),
        _ => (Mood::Idle, asking),
    };
    (mood, line.to_owned())
}
