use std::rc::Rc;

use contract::{BookId, CaptureId};
use dioxus::prelude::*;

use crate::backend::Backend;
use crate::error::BackendError;
use crate::refusal::refusal;
use crate::screens::videos::look_over::Found;
use crate::screens::videos::watched::Watched;
use crate::videos::look::{Said, make_questions};

/// What a button asks of the program.
pub(crate) enum Press {
    StopVideo(CaptureId),
    ResumeVideo(CaptureId),
    Write(BookId),
    StopWriting(BookId),
    /// Keeps the marks that go and asks for their questions.
    Make(BookId, Rc<Found>, Said),
}

async fn done(backend: Rc<dyn Backend>, press: Press) -> Result<(), BackendError> {
    match press {
        Press::StopVideo(video) => backend.stop_video(video).await,
        Press::ResumeVideo(video) => backend.resume_video(video).await,
        Press::Write(book) => backend.write_mark_questions(book).await,
        Press::StopWriting(book) => backend.stop_mark_questions(book).await,
        Press::Make(book, found, said) => {
            make_questions(backend.as_ref(), book, &found.marks, &said).await
        }
    }
}

/// Does what is pressed, one press at a time, then asks where the book is. The
/// first signal says why the last press did not work, the second that one is on
/// the way.
pub(crate) fn use_pressed(
    mut watched: Watched,
) -> (Callback<Press>, Signal<Option<String>>, Signal<bool>) {
    let backend = use_context::<Rc<dyn Backend>>();
    let mut failed = use_signal(|| None);
    let mut busy = use_signal(|| false);
    let press = use_callback(move |press| {
        if busy() {
            return;
        }
        busy.set(true);
        let done = done(Rc::clone(&backend), press);
        spawn(async move {
            failed.set(done.await.err().map(|why| refusal(&why)));
            busy.set(false);
            watched.restart();
        });
    });
    (press, failed, busy)
}

/// Why the last press did not work, when it did not.
#[component]
pub(crate) fn Why(failed: Signal<Option<String>>) -> Element {
    let Some(why) = failed() else {
        return rsx! {};
    };
    rsx! {
        p { class: "failed", role: "alert", {why} }
    }
}
