use std::rc::Rc;

use contract::{BookId, DraftsRequest, PageIndex, QuestionId};
use dioxus::core::Task;
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::backend::Backend;
use crate::questions::offer::Target;
use crate::questions::proposing::{Proposing, Round};
use crate::questions::wish::Wish;
use crate::screens::questions::removal::Next;

/// The id of the button that gives up the wait.
pub(crate) const STOP: &str = "stop-proposing";
pub(crate) const ASK: &str = "propose-questions";
pub(crate) const LIST: &str = "proposed-questions";

/// The wish on one page, what came of it and where the focus goes next.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Asking {
    pub(crate) proposing: Signal<Proposing>,
    pub(crate) wish: Signal<Wish>,
    pub(crate) missing: Signal<Option<&'static str>>,
    pub(crate) focus: Signal<Option<Next>>,
    /// Set when the button or heading that stands next is to take the focus.
    pub(crate) onwards: Signal<bool>,
    pub(crate) propose: Callback<Target>,
    pub(crate) stop: Callback<()>,
    pub(crate) keep: Callback<QuestionId>,
}

pub(crate) fn use_asking(book: BookId, page: PageIndex) -> Asking {
    let mut proposing = use_signal(Proposing::default);
    let wish = use_signal(Wish::default);
    let missing = use_signal(|| None);
    let mut onwards = use_signal(|| false);
    let focus = use_signal(|| None);
    let task = use_signal(|| None::<Task>);
    let propose = use_propose((book, page), (proposing, wish, missing), (task, onwards));
    let stop = use_callback(move |()| {
        if let Some(task) = task() {
            task.cancel();
        }
        onwards.set(true);
        proposing.write().stop();
    });
    let keep = use_keep(proposing, focus);
    Asking {
        proposing,
        wish,
        missing,
        focus,
        onwards,
        propose,
        stop,
        keep,
    }
}

type Wished = (
    Signal<Proposing>,
    Signal<Wish>,
    Signal<Option<&'static str>>,
);

/// Asks for proposals. The task is held, so that giving up ends the request.
fn use_propose(
    (book, page): (BookId, PageIndex),
    (mut proposing, wish, mut missing): Wished,
    (mut task, mut onwards): (Signal<Option<Task>>, Signal<bool>),
) -> Callback<Target> {
    let backend = use_context::<Rc<dyn Backend>>();
    use_callback(move |target: Target| {
        let held = proposing.peek().held();
        let wanted = match held.map_or_else(|| wish().wanted(), Err) {
            Ok(wanted) => wanted,
            Err(why) => return missing.set(Some(why)),
        };
        missing.set(None);
        let Some(ticket) = proposing.write().ask(target.about) else {
            return;
        };
        let request = DraftsRequest {
            page,
            range: target.range,
            wanted,
        };
        let backend = Rc::clone(&backend);
        task.set(Some(spawn(async move {
            let reply = backend.drafts(book, &request).await;
            if focused_id().as_deref() == Some(STOP) {
                onwards.set(true);
            }
            proposing.write().reply(ticket, reply);
        })));
    })
}

/// Keeps one proposal with the call that saves a question written by hand.
fn use_keep(
    mut proposing: Signal<Proposing>,
    mut focus: Signal<Option<Next>>,
) -> Callback<QuestionId> {
    let backend = use_context::<Rc<dyn Backend>>();
    use_callback(move |id| {
        let Some(question) = proposing.write().keep(id) else {
            return;
        };
        let backend = Rc::clone(&backend);
        spawn(async move {
            match backend.save(&question).await {
                Ok(card) => {
                    focus.set(Some((id, "Kept")));
                    proposing.write().kept(id, card.content);
                }
                Err(why) => proposing.write().not_kept(id, &why),
            }
        });
    })
}

impl Asking {
    pub(crate) fn waiting(&self) -> bool {
        matches!(self.proposing.read().round, Round::Waiting(_))
    }

    /// Takes a proposal out of sight and goes on with what stays.
    pub(crate) fn remove(mut self, id: QuestionId) {
        self.proposing.write().remove(id);
        let emptied = self.proposing.peek().proposals().is_empty();
        focus_on(if emptied { ASK } else { LIST });
    }

    /// Gives the focus to what was just drawn, once, when it is its turn.
    pub(crate) async fn take_focus(mut self, mounted: MountedEvent) {
        if *self.onwards.peek() {
            self.onwards.set(false);
            drop(mounted.set_focus(true).await);
        }
    }
}

fn focused_id() -> Option<String> {
    let document = web_sys::window()?.document()?;
    Some(document.active_element()?.id())
}

fn focus_on(id: &str) {
    let document = web_sys::window().and_then(|window| window.document());
    let found = document.and_then(|document| document.get_element_by_id(id));
    if let Some(Ok(found)) = found.map(JsCast::dyn_into::<HtmlElement>) {
        drop(found.focus());
    }
}
