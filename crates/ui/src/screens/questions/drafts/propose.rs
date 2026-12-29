use std::rc::Rc;

use contract::{BookId, CharRange, PageIndex};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::questions::offer::{Offer, offer};
use crate::screens::load::Failed;
use crate::screens::page::leaf::Loaded;
use crate::screens::questions::drafts::ai_off::AiOff;
use crate::screens::questions::drafts::ask_button::AskButton;
use crate::screens::questions::drafts::asking::{STOP, use_asking};
use crate::screens::questions::drafts::proposals::Proposals;

/// Questions the AI proposes about the page, or about the picked words of it.
/// Nothing is saved before the learner keeps one.
#[component]
pub(crate) fn ProposeQuestions(
    book: BookId,
    page: u32,
    loaded: Rc<Loaded>,
    picked: Option<CharRange>,
) -> Element {
    let backend = use_context::<Rc<dyn Backend>>();
    let mut model = use_resource(move || {
        let backend = Rc::clone(&backend);
        async move { backend.model().await }
    });
    let asking = use_asking(book, PageIndex::new(page));
    let mut onwards = asking.onwards;
    let offered = offer(model.read().as_ref(), &loaded.view, picked);
    rsx! {
        section { class: "drafting", aria_labelledby: "drafting-name",
            h2 { id: "drafting-name", "Questions by the AI" }
            match &offered {
                Offer::NothingToRead => rsx! {
                    p { "There is nothing to read on this page. It may be a picture or a scan." }
                    p { "Turn to a page with text to have questions made." }
                },
                Offer::Looking => rsx! { p { role: "status", "Looking for the AI…" } },
                Offer::Off => rsx! {
                    AiOff {
                        looking: model.pending(),
                        again: move |()| {
                            onwards.set(true);
                            model.restart();
                        },
                    }
                },
                Offer::Failed(why) => rsx! {
                    Failed { why: why.clone(), retry: move |()| model.restart() }
                },
                Offer::Ask(_) => rsx! {},
            }
            Proposals { asking, book }
            p { class: "unseen", role: "status", {asking.proposing.read().announcement()} }
            p { role: "status", {asking.proposing.read().status()} }
            if asking.waiting() && asking.proposing.read().proposals().is_empty() {
                progress {}
            }
            if asking.waiting() {
                button {
                    id: STOP,
                    r#type: "button",
                    onmounted: move |mounted| async move { drop(mounted.set_focus(true).await) },
                    onclick: move |_| asking.stop.call(()),
                    "Stop waiting"
                }
            } else if let Offer::Ask(target) = offered {
                AskButton { asking, target }
            }
        }
    }
}
