use std::rc::Rc;

use contract::BookId;
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::error::BackendError;
use crate::screens::videos::uploads::Uploads;
use crate::videos::pause::pause;
use crate::videos::way::{Way, way};

const EVERY: i32 = 1000;

pub(crate) type Watched = Resource<Result<Way, BackendError>>;

/// Where the videos of a book are, asked again each second while the program
/// works on them, and when a video has arrived.
pub(crate) fn use_way(book: BookId) -> Watched {
    let backend = use_context::<Rc<dyn Backend>>();
    let uploads = use_context::<Uploads>();
    let mut watched = use_resource(move || {
        let backend = Rc::clone(&backend);
        let _arrived = (uploads.arrived)();
        async move { way(backend.as_ref(), book).await }
    });
    use_effect(move || {
        let moving = matches!(&*watched.read(), Some(Ok(found)) if works(found));
        if moving {
            spawn(async move {
                pause(EVERY).await;
                watched.restart();
            });
        }
    });
    watched
}

/// Whether the program is at work, so that what it holds changes by itself.
fn works(found: &Way) -> bool {
    use contract::MarkQuestionsState::{Waiting, Writing};
    match found {
        Way::Reading(_) => true,
        Way::Writing(asked) => matches!(asked.state, Waiting | Writing),
        _ => false,
    }
}
