use contract::{BookId, Quote};
use dioxus::prelude::*;

use crate::screens::questions::drafts::asking::{Asking, LIST};
use crate::screens::questions::drafts::card::Card;

/// The proposals beside the passage they were asked for, which may no longer
/// be the one picked.
#[component]
pub(crate) fn Proposals(asking: Asking, book: BookId, picked: Option<Quote>) -> Element {
    let proposing = asking.proposing.read();
    let proposals = proposing.proposals().to_vec();
    let waiting = asking.waiting();
    let Some(passage) = proposing
        .asked()
        .filter(|_| waiting || !proposals.is_empty())
    else {
        return rsx! {};
    };
    let elsewhere = proposing.elsewhere(picked.as_ref());
    rsx! {
        div { class: if elsewhere { "proposals" } else { "proposals here" },
            if !proposals.is_empty() {
                h2 {
                    id: LIST,
                    tabindex: "-1",
                    onmounted: move |mounted| asking.take_focus(mounted),
                    "Proposed questions"
                }
                p { "Written by a model on this computer. It may be wrong, so check it against the passage." }
            }
            if elsewhere {
                p { class: "details", "For the passage below, not the words picked now." }
            }
            blockquote { class: "asked", "{passage.text}" }
            ul { class: "questions",
                for proposal in proposals {
                    Card { key: "{proposal.question.id.uuid()}", proposal, book, asking }
                }
            }
        }
    }
}
