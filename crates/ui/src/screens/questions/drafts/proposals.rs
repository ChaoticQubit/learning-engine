use contract::BookId;
use dioxus::prelude::*;

use crate::screens::questions::drafts::asking::{Asking, LIST};
use crate::screens::questions::drafts::card::Card;

/// The proposals, each with its own words of the book.
#[component]
pub(crate) fn Proposals(asking: Asking, book: BookId) -> Element {
    let proposals = asking.proposing.read().proposals().to_vec();
    if proposals.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "proposals",
            h3 {
                id: LIST,
                tabindex: "-1",
                onmounted: move |mounted| asking.take_focus(mounted),
                "Proposed questions"
            }
            p { "Written by the AI on this computer. It may be wrong, so check each one against its words." }
            ul { class: "questions",
                for proposal in proposals {
                    Card { key: "{proposal.question.id.uuid()}", proposal, book, asking }
                }
            }
        }
    }
}
