use std::sync::Arc;

use contract::{Code, MarkQuestionsState as State};
use testkit::ScriptedModel;
use testkit::samples::{id, scope};

use crate::mark_app::{App, far};
use crate::marked_book::with_marks;

fn silent() -> Arc<ScriptedModel> {
    Arc::new(ScriptedModel::default())
}

#[tokio::test]
async fn a_wish_waits_until_it_is_taken_and_a_stop_ends_it() {
    let app = App::new(&silent()).await;
    let (writer, book) = (app.writer(), app.made.book);
    assert_eq!(app.progress().await, far(State::Idle, [0; 4]));
    let nothing_to_stop = writer.stop(&scope(1), book).await;
    assert_eq!(nothing_to_stop, Ok(()));
    app.start().await;
    app.start().await;
    assert_eq!(app.progress().await, far(State::Waiting, [3, 0, 0, 0]));
    writer.stop(&scope(1), book).await.expect("stopped");
    assert_eq!(app.progress().await, far(State::Stopped, [3, 0, 0, 0]));
    app.start().await;
    assert_eq!(app.progress().await, far(State::Waiting, [3, 0, 0, 0]));
}

#[tokio::test]
async fn nothing_is_started_without_a_model_a_book_or_the_switch() {
    let app = App::new(&silent()).await;
    let unknown = app.writer().start(&scope(1), id(999)).await;
    assert_eq!(unknown.map_err(|why| why.code), Err(Code::NotFound));
    let theirs = app.writer().progress(&scope(2), app.made.book).await;
    assert_eq!(theirs.map_err(|why| why.code), Err(Code::NotFound));
    let (_dir, plain, _clock) = crate::engine();
    let off = plain.mark_writer().map(drop).map_err(|why| why.code);
    assert_eq!(off, Err(Code::NotFound));
    let videos = with_marks(plain, app.dir.path());
    let writer = videos.mark_writer().expect("switched on");
    let none = writer.start(&scope(1), id(999)).await;
    assert_eq!(none.map_err(|why| why.code), Err(Code::NoModel));
}
