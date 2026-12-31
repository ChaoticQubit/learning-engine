use std::sync::Arc;

use engine::{ModelError, Ran};
use gateway_store::{JobStore, NewJob, Work};
use serde_json::json;
use testkit::ScriptedModel;
use testkit::samples::{id, scope};

use crate::mark_app::App;
use crate::mark_replies::{Reply, agreeing, but_the_first, good, unanswered};

/// The first mark gets nothing, then the other two their questions, and then
/// come the replies of the second try.
fn first_thrown(then: impl IntoIterator<Item = Reply>) -> Vec<Reply> {
    but_the_first(unanswered(), then)
}

#[tokio::test]
async fn a_mark_thrown_out_is_asked_once_more_after_all_others() {
    let [first, ..] = good();
    let model = agreeing(first_thrown([first]));
    let app = App::new(&model).await;
    app.goes_on().await;
    assert_eq!(app.counts().await, [3, 3, 0]);
    assert_eq!(model.writes().len(), 6);
}

#[tokio::test]
async fn a_mark_thrown_out_twice_gave_none_and_is_not_asked_a_third_time() {
    let model = agreeing(first_thrown(unanswered()));
    let app = App::new(&model).await;
    app.start().await;
    app.finishes([3, 3, 2, 1]).await;
    assert_eq!(model.writes().len(), 8);
}

#[tokio::test]
async fn a_program_stopped_before_the_second_try_gives_no_third() {
    let stopping = Arc::new(ScriptedModel::silent_after(first_thrown(None)).agreeing());
    let mut app = App::new(&stopping).await;
    app.start().await;
    app.is_cut().await;
    assert_eq!(app.counts().await, [2, 2, 0], "only settled marks count");
    let rest = agreeing(unanswered());
    app.restart(&rest).await;
    app.finishes([3, 3, 2, 1]).await;
    assert_eq!(rest.writes().len(), 3);
}

#[tokio::test]
async fn a_model_that_fails_at_the_second_try_leaves_the_mark_open() {
    let [first, ..] = good();
    let busy = Err(ModelError::Busy { wait: None });
    let app = App::new(&agreeing(first_thrown([busy, first]))).await;
    app.start().await;
    assert!(matches!(app.run().await, Ran::Failed(_)));
    assert_eq!(app.counts().await, [2, 2, 0]);
    app.pass(30_000);
    app.finishes([3, 3, 3, 0]).await;
}

#[tokio::test]
async fn a_job_saved_before_there_was_a_second_try_is_still_done() {
    let app = App::new(&agreeing(good())).await;
    let book = app.made.book;
    let start = json!({"marks": app.made.marks, "done": 0, "without": [],
        "waiting": false, "note": null});
    let job = NewJob {
        id: id(5),
        key: format!("mark-questions:{}", book.uuid()),
        work: Work::Task {
            kind: "mark-questions".parse().expect("a kind"),
            input: json!({"book": book, "run": 0, "start": start}).to_string(),
        },
        ready: contract::Timestamp::from_millis(0),
    };
    let added = app.made.store.add_jobs(&scope(1), &[job]).await;
    added.expect("added");
    app.finishes([3, 3, 3, 0]).await;
}
