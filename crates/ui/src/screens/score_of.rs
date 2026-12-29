use std::rc::Rc;

use contract::BookId;
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::score_shown::{ScoreShown, score_shown};

/// Asks for the score of one book, so that a slow or failed score leaves the
/// book and the other books as they are.
pub(crate) fn use_score(book: BookId) -> (ScoreShown, Callback<()>) {
    let backend = use_context::<Rc<dyn Backend>>();
    let mut answer = use_resource(move || {
        let backend = Rc::clone(&backend);
        async move { backend.score(book).await }
    });
    let again = use_callback(move |()| answer.restart());
    (score_shown(answer.read().as_ref()), again)
}
