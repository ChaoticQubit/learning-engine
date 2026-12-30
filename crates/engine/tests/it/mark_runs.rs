use std::sync::Arc;

use engine::{ModelError, Ran};
use testkit::ScriptedModel;

use crate::mark_app::App;
use crate::mark_replies::{Reply, agreeing, good};
use crate::marked_book::Marked;

/// A book with one mark whose two runs of ranges stand far apart.
async fn marked_twice(replies: Vec<Reply>) -> (Arc<ScriptedModel>, App) {
    let model = agreeing(replies);
    let dir = tempfile::TempDir::new().expect("a folder");
    let clock = Arc::new(crate::Hands::default());
    let engine = App::open(&dir, &clock, &model);
    let between = "Nothing here. ".repeat(20);
    let first = "Habit is the fly-wheel of society. ";
    let last = "Sleep stores what was learned during the day.";
    let line = format!("{first}{between}{last}");
    let from = u32::try_from(first.len() + between.len()).expect("a short line");
    let to = u32::try_from(line.len()).expect("a short line");
    let ranges: [&[(u32, u32)]; 1] = [&[(0, 34), (from, to)]];
    let made = Marked::new(&engine, dir.path(), &line, &ranges).await;
    let app = App {
        dir,
        clock,
        engine,
        made,
    };
    app.start().await;
    (model, app)
}

#[tokio::test]
async fn a_mark_with_two_runs_far_apart_gets_a_question_about_each() {
    let [first, _, last] = good();
    let (model, app) = marked_twice(vec![first, last]).await;
    app.finishes([1, 1, 2, 0]).await;
    assert_eq!(app.named().await, [2]);
    assert_eq!(model.writes().len(), 2);
}

#[tokio::test]
async fn a_failure_at_the_second_run_saves_nothing_of_the_mark() {
    let [first, _, last] = good();
    let [again, ..] = good();
    let busy = Err(ModelError::Busy { wait: None });
    let (_, app) = marked_twice(vec![first, busy, again, last]).await;
    assert!(matches!(app.run().await, Ran::Failed(_)));
    assert_eq!(app.named().await, [0]);
    app.pass(30_000);
    app.finishes([1, 1, 2, 0]).await;
}
