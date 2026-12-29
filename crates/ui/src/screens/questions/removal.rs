use std::rc::Rc;

use contract::QuestionId;
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::refusal::refusal;

/// A question and the name of its button that is to take the focus.
pub(crate) type Next = (QuestionId, &'static str);

/// Taking one question out of its book and back. What fails leaves the
/// question as it was, with the reason.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Removal {
    pub(crate) flip: Callback<()>,
    pub(crate) busy: Signal<bool>,
    pub(crate) failed: Signal<Option<String>>,
}

/// `removed` holds what this screen took out, `focus` the button that takes over
/// from the pressed one; `changed` is told after an undo.
pub(crate) fn use_removal(
    question: QuestionId,
    removed: Signal<Vec<QuestionId>>,
    mut focus: Signal<Option<Next>>,
    changed: EventHandler<()>,
) -> Removal {
    let backend = use_context::<Rc<dyn Backend>>();
    let mut busy = use_signal(|| false);
    let mut failed = use_signal(|| None);
    let mut removed = removed;
    let flip = use_callback(move |()| {
        if busy() {
            return;
        }
        busy.set(true);
        failed.set(None);
        let backend = Rc::clone(&backend);
        let undoing = removed().contains(&question);
        spawn(async move {
            let done = if undoing {
                backend.restore(question).await
            } else {
                backend.reject(question).await
            };
            busy.set(false);
            match done {
                Ok(()) if undoing => {
                    focus.set(Some((question, "Remove")));
                    removed.write().retain(|held| *held != question);
                    changed.call(());
                }
                Ok(()) => {
                    focus.set(Some((question, "Undo")));
                    removed.write().push(question);
                }
                Err(why) => failed.set(Some(refusal(&why))),
            }
        });
    });
    Removal { flip, busy, failed }
}
