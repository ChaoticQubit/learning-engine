use std::sync::Arc;
use std::time::Duration;

use contract::{MarkQuestionsState as State, MarkState, QuestionState};
use engine::{ModelError, Ran};
use testkit::ScriptedModel;
use testkit::samples::{id, scope};
use tokio::time::timeout;

use crate::mark_app::{App, far};
use crate::mark_replies::{Reply, asked, good, held, nothing};

fn agreeing(replies: impl IntoIterator<Item = Reply>) -> Arc<ScriptedModel> {
    Arc::new(ScriptedModel::saying(replies).agreeing())
}

#[tokio::test]
async fn every_kept_mark_gets_active_questions_that_name_it() {
    let app = App::new(&agreeing(good())).await;
    app.start().await;
    app.finishes([3, 3, 3, 0]).await;
    assert_eq!(app.named().await, [1, 1, 1]);
    let questions = app.made.questions().await;
    let active = |one: &gateway_store::Question| one.state == QuestionState::Active;
    assert!(questions.iter().all(active));
    app.asks_again([0; 4]).await;
}

#[tokio::test]
async fn a_program_stopped_after_any_mark_writes_no_question_twice() {
    for done in 0..3 {
        let first = good().into_iter().take(done);
        let stopping = Arc::new(ScriptedModel::silent_after(first).agreeing());
        let mut app = App::new(&stopping).await;
        app.start().await;
        let cut = timeout(Duration::from_secs(2), app.writer().write_next()).await;
        assert!(cut.is_err());
        let rest = agreeing(good().into_iter().skip(done));
        app.restart(&rest).await;
        assert_eq!(app.run().await, Ran::Done);
        assert_eq!(app.named().await, [1, 1, 1], "stopped after {done}");
        assert_eq!(rest.writes().len(), 3 - done);
    }
}

#[tokio::test]
async fn a_mark_that_a_question_names_already_is_not_asked_about() {
    let model = agreeing(good().into_iter().skip(1));
    let app = App::new(&model).await;
    app.start().await;
    let saved = gateway_store::Question {
        id: id(7),
        book: Some(app.made.book),
        mark: Some(app.made.marks[0]),
        ..testkit::samples::question(7)
    };
    let store = &app.made.store;
    let (learner, saved) = (scope(1), [saved]);
    let kept = gateway_store::StudyStore::add_questions(&**store, &learner, &saved, &[]);
    kept.await.expect("saved");
    assert_eq!(app.run().await, Ran::Done);
    assert_eq!(app.named().await, [1, 1, 1]);
    assert_eq!(model.writes().len(), 2);
}

#[tokio::test]
async fn a_mark_with_no_good_question_is_kept_so_and_tried_only_when_asked_again() {
    let [first, second, third] = good();
    let replies = [nothing(), nothing(), nothing(), second, third, first];
    let app = App::new(&agreeing(replies)).await;
    app.start().await;
    app.finishes([3, 3, 2, 1]).await;
    app.asks_again([1, 1, 1, 0]).await;
}

#[tokio::test]
async fn a_model_that_goes_away_puts_the_job_off_and_costs_no_attempt() {
    let [first, second, third] = good();
    let gone = || Err(ModelError::Unreachable);
    let replies = [first, gone(), gone(), gone(), gone(), second, third];
    let app = App::new(&agreeing(replies)).await;
    app.start().await;
    for _ in 0..4 {
        assert_eq!(app.run().await, Ran::Nothing);
        let waits = app.progress().await;
        assert_eq!(
            (waits.state, waits.marks_done, waits.questions),
            (State::Waiting, 1, 1)
        );
        assert!(waits.failure.is_some());
        assert_eq!(app.run().await, Ran::Nothing);
        app.pass(30_000);
    }
    assert_eq!(app.run().await, Ran::Done);
    assert_eq!(app.progress().await, far(State::Done, [3, 3, 3, 0]));
}

#[tokio::test]
async fn a_stop_ends_the_call_saves_nothing_more_and_a_new_wish_goes_on() {
    let (model, app) = held().await;
    let (writer, book) = (app.writer(), app.made.book);
    let stop = async {
        asked(&model).await;
        writer.stop(&scope(1), book).await.expect("stopped");
    };
    let both = async { tokio::join!(app.run(), stop) };
    let heard = timeout(Duration::from_secs(5), both).await;
    let (ran, ()) = heard.expect("the stop is heard");
    assert_eq!(ran, Ran::Lost);
    assert_eq!(model.open(), 0);
    assert_eq!(app.progress().await, far(State::Stopped, [3, 0, 0, 0]));
    model.release();
    app.goes_on().await;
}

#[tokio::test]
async fn a_mark_removed_while_its_question_is_written_gets_none() {
    let (model, app) = held().await;
    let videos = app.engine.videos().expect("switched on");
    let learner = scope(1);
    let remove = async {
        asked(&model).await;
        let removed = videos.set_mark(&learner, app.made.marks[0], MarkState::Removed);
        removed.await.expect("removed");
        model.release();
    };
    let (ran, ()) = tokio::join!(app.run(), remove);
    assert_eq!(ran, Ran::Done);
    assert_eq!(app.named().await, [0, 1, 1]);
    assert_eq!(app.progress().await, far(State::Done, [3, 3, 2, 0]));
}

#[tokio::test]
async fn without_the_model_the_job_is_not_taken_and_says_why() {
    let app = App::new(&Arc::new(ScriptedModel::missing())).await;
    app.start().await;
    assert_eq!(app.run().await, Ran::Nothing);
    let waits = app.progress().await;
    assert_eq!(waits.state, State::Waiting);
    assert!(waits.failure.is_some());
}

#[tokio::test]
async fn a_job_cut_three_times_at_one_mark_fails_and_a_new_wish_goes_on() {
    let silent = Arc::new(ScriptedModel::silent_after([]));
    let mut app = App::new(&silent).await;
    app.start().await;
    for _ in 0..3 {
        let cut = timeout(Duration::from_millis(500), app.writer().write_next()).await;
        assert!(cut.is_err());
        app.restart(&silent).await;
    }
    assert_eq!(app.progress().await.state, State::Failed);
    app.restart(&agreeing(good())).await;
    app.goes_on().await;
}
