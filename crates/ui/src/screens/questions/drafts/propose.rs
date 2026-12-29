use std::rc::Rc;

use contract::{BookId, Quote};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::screens::load::Failed;
use crate::screens::questions::drafts::asking::{STOP, use_asking};
use crate::screens::questions::drafts::proposals::Proposals;
use crate::screens::questions::drafts::wish_fields::WishFields;

/// Questions a model proposes from the picked words. Nothing is saved before
/// the learner keeps one.
#[component]
pub(crate) fn ProposeQuestions(book: BookId, quote: Option<Quote>) -> Element {
    let backend = use_context::<Rc<dyn Backend>>();
    let mut model = use_resource(move || {
        let backend = Rc::clone(&backend);
        async move { backend.model().await }
    });
    let asking = use_asking(book);
    let picked = quote.clone();
    let ready = match &*model.read() {
        Some(Ok(state)) => state.ready,
        Some(Err(why)) if quote.is_some() => {
            return rsx! { Failed { why: why.clone(), retry: move |()| model.restart() } };
        }
        _ => return rsx! {},
    };
    if !ready {
        return rsx! {
            if quote.is_some() {
                p { class: "details",
                    "No model on this computer. To have questions proposed, run Ollama with a model and start the program with --ollama and its name."
                }
            }
        };
    }
    rsx! {
        section { class: "drafting", aria_label: "Questions by a model",
            p { role: "status", {asking.proposing.read().status()} }
            if asking.waiting() {
                progress {}
                button {
                    id: STOP,
                    r#type: "button",
                    onmounted: move |mounted| async move { drop(mounted.set_focus(true).await) },
                    onclick: move |_| asking.stop.call(()),
                    "Stop waiting"
                }
            }
            Proposals { asking, book, picked }
            if let Some(quote) = quote.filter(|_| !asking.waiting()) {
                WishFields { asking, quote }
            }
        }
    }
}
