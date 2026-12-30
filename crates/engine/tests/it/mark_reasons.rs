use std::sync::Arc;

use gateway_store::JobStore;
use serde_json::{Value, json};
use testkit::ScriptedModel;
use testkit::samples::scope;

use crate::mark_app::{App, LINE};
use crate::mark_replies::{Reply, but_the_first, nothing, wished};
use crate::marked_book::Marked;

/// A question whose proof stands nowhere in the passage.
pub(crate) fn unproven() -> Reply {
    let question = json!({"proof": "a proof that is not there", "kind": "short",
        "question": "What is the fly-wheel of society?", "answer": "Habit", "wrong": []});
    Ok(json!({ "questions": [question] }).to_string())
}

impl App {
    /// The words the latest job gives for each mark without a question.
    pub(crate) async fn reasons(&self) -> Vec<String> {
        let jobs = self.made.store.jobs(&scope(1)).await.expect("the jobs");
        let saved = jobs.last().and_then(|job| job.progress.as_deref());
        let saved: Value = serde_json::from_str(saved.expect("progress")).expect("JSON");
        let without = saved["without"].as_array().expect("a list");
        let why = |one: &Value| one["why"].as_str().expect("words").to_owned();
        without.iter().map(why).collect()
    }
}

/// The reason of the first mark when every try of it gets `reply`.
async fn reason_for(reply: fn() -> Reply) -> Vec<String> {
    let every = || [reply(), reply(), reply()];
    let replies = but_the_first(every(), every());
    wished(replies, [3, 3, 2, 1]).await.reasons().await
}

#[tokio::test]
async fn a_mark_without_a_question_says_which_check_threw_it_out() {
    assert_eq!(
        reason_for(nothing).await,
        ["the model proposed no question"]
    );
    assert_eq!(
        reason_for(unproven).await,
        ["the proof is not in the passage"]
    );
}

#[tokio::test]
async fn a_mark_that_cannot_be_asked_about_is_settled_and_blocks_no_other() {
    let dir = tempfile::TempDir::new().expect("a folder");
    let clock = Arc::new(crate::Hands::default());
    let model = Arc::new(ScriptedModel::saying([]).agreeing());
    let engine = App::open(&dir, &clock, &model);
    let beyond: [&[(u32, u32)]; 1] = [&[(500, 510)]];
    let made = Marked::new(&engine, dir.path(), LINE, &beyond).await;
    let app = App {
        dir,
        clock,
        engine,
        made,
    };
    app.start().await;
    app.finishes([1, 1, 0, 1]).await;
    assert_eq!(model.calls(), 0);
}
