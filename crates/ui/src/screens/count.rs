use std::rc::Rc;

use contract::{Code, Round, RoundRequest, StudyScope};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::error::BackendError;

pub(crate) type Counted = Option<(StudyScope, Result<Round, BackendError>)>;

/// Whether a number that was chosen is no longer in its book.
pub(crate) fn out_of_date(why: &BackendError) -> bool {
    matches!(why, BackendError::Answered(body) if body.code == Code::OutOfDate)
}

/// The program counts what `scope` holds. One card is asked for, as only the
/// total is shown, and the answer comes with what it was asked about.
pub(crate) fn use_count(scope: impl Fn() -> StudyScope + 'static) -> Resource<Counted> {
    let backend = use_context::<Rc<dyn Backend>>();
    use_resource(move || {
        let backend = Rc::clone(&backend);
        let scope = scope();
        async move {
            if scope.0.is_empty() {
                return None;
            }
            let asked = RoundRequest {
                scope: scope.clone(),
                limit: Some(1),
            };
            Some((scope, backend.round(&asked).await))
        }
    })
}
