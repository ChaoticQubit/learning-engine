use std::sync::Arc;

use contract::MarkQuestionsState as State;
use engine::Ran;
use gateway_store::JobStore;
use testkit::ScriptedModel;
use testkit::samples::scope;

use crate::mark_app::App;
use crate::mark_replies::{agreeing, good};

/// A book with a wish whose model is switched off.
async fn off() -> (Arc<ScriptedModel>, App) {
    let model = agreeing(good());
    model.switch(false);
    let app = App::new(&model).await;
    app.start().await;
    (model, app)
}

#[tokio::test]
async fn the_model_is_not_asked_whether_it_is_there_while_nobody_waits() {
    let model = Arc::new(ScriptedModel::default());
    let app = App::new(&model).await;
    let writer = app.writer();
    for _ in 0..3 {
        assert_eq!(writer.write_next().await, Ok(Ran::Nothing));
    }
    assert_eq!(model.probes(), 0);
}

#[tokio::test]
async fn a_wish_without_the_model_waits_in_one_job_until_the_model_is_back() {
    let (model, app) = off().await;
    let writer = app.writer();
    for _ in 0..4 {
        assert_eq!(writer.write_next().await, Ok(Ran::Nothing));
        app.pass(30_000);
    }
    let jobs = app.made.store.jobs(&scope(1)).await.expect("the jobs");
    assert_eq!(jobs.len(), 2);
    let stands = app.progress().await;
    assert_eq!((stands.state, stands.marks_done), (State::Waiting, 0));
    assert!(stands.failure.is_some());
    model.switch(true);
    app.finishes([3, 3, 3, 0]).await;
}

#[tokio::test]
async fn a_stopped_wish_has_the_model_asked_no_more() {
    let (model, app) = off().await;
    let writer = app.writer();
    assert_eq!(writer.write_next().await, Ok(Ran::Nothing));
    writer
        .stop(&scope(1), app.made.book)
        .await
        .expect("stopped");
    let asked = model.probes();
    for _ in 0..3 {
        assert_eq!(writer.write_next().await, Ok(Ran::Nothing));
    }
    assert_eq!(model.probes(), asked);
}
