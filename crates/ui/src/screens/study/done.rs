use contract::Grade;
use dioxus::prelude::*;

use crate::place::Place;
use crate::screens::heading::Heading;
use crate::session::Session;
use crate::study::ask_text::ask_text;
use crate::study::when::when;

/// The end of a round: what was right and what comes when.
#[component]
pub(crate) fn Done(session: Signal<Session>) -> Element {
    let session = session.read();
    let right = session.count(Some(Grade::Good));
    let wrong = session.count(Some(Grade::Again));
    let left = session.count(None);
    let title = if session.total() == 0 {
        "Nothing is due"
    } else {
        "Done for now"
    };
    let now = js_sys::Date::now() as i64;
    rsx! {
        Heading { text: title }
        if session.total() > 0 {
            p { "Right: {right}. Not right: {wrong}. Left out: {left}." }
        }
        ul { class: "results",
            for (card, end) in session.results() {
                li { key: "{card.question.uuid()}",
                    p { {ask_text(&card.ask)} }
                    p { class: "details",
                        match end.grade {
                            _ if end.partly => "Partly right, ",
                            Some(Grade::Good) => "Right, ",
                            Some(_) => "Not right, ",
                            None => "Not counted, ",
                        }
                        {when(end.due, now)}
                    }
                }
            }
        }
        if session.left_out() > 0 {
            p { class: "failed", "Questions that cannot be read: {session.left_out()}." }
        }
        a { class: "button main", href: Place::Today.address(), "Back to Today" }
    }
}
