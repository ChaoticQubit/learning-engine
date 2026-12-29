use std::rc::Rc;

use dioxus::prelude::*;

use crate::backend::Backend;
use crate::error::BackendError;
use crate::refusal::refusal;

/// Asks the program for what a screen shows. Gives the answer with the way to
/// ask again, or what stands in its place until there is one.
pub(crate) fn use_load<T, F>(
    what: &'static str,
    ask: impl Fn(Rc<dyn Backend>) -> F + 'static,
) -> Result<(T, Callback<()>), Element>
where
    T: Clone + 'static,
    F: Future<Output = Result<T, BackendError>> + 'static,
{
    let backend = use_context::<Rc<dyn Backend>>();
    let mut answer = use_resource(move || ask(Rc::clone(&backend)));
    let again = use_callback(move |()| answer.restart());
    match &*answer.read() {
        None => Err(rsx! { Waiting { what } }),
        Some(Err(why)) => Err(rsx! {
            Failed { why: why.clone(), retry: again }
        }),
        Some(Ok(value)) => Ok((value.clone(), again)),
    }
}

/// What a screen shows until the program answers.
#[component]
pub(crate) fn Waiting(what: &'static str) -> Element {
    rsx! {
        div { class: "waiting", role: "status",
            p { "Loading {what}…" }
            progress {}
        }
    }
}

/// What a screen shows instead when there is no answer to show.
#[component]
pub(crate) fn Failed(why: BackendError, retry: EventHandler<()>) -> Element {
    rsx! {
        div { class: "failed", role: "alert",
            p { {refusal(&why)} }
            button { r#type: "button", onclick: move |_| retry.call(()), "Try again" }
        }
    }
}
