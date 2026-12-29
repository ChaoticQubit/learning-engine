use std::sync::Arc;

use contract::{Code, Grade, Scope};
use engine::ModelError;
use serde_json::json;
use testkit::ScriptedModel;
use testkit::samples::{id, scope};

use crate::{book_with_question, engine, reply};

fn right() -> Result<String, ModelError> {
    Ok(json!({ "reason": "You said why.", "verdict": "right" }).to_string())
}

/// What a check gives where `small` is asked before `large`, and how often
/// each was asked.
async fn check(
    small: ScriptedModel,
    large: Option<ScriptedModel>,
) -> (Result<Grade, Code>, usize, usize) {
    let (small, large) = (Arc::new(small), large.map(Arc::new));
    let (_dir, engine, _clock) = engine();
    let engine = match &large {
        Some(large) => engine.with_judge(large.clone()),
        None => engine,
    };
    let engine = engine.with_first_judge(small.clone());
    let me: Scope = scope(1);
    let (_, asked) = book_with_question(&engine, &me).await;
    let said = engine.study().answer(&me, &reply(6, asked, "Lyon")).await;
    said.expect("a verdict");
    let verdict = engine.study().ask_judge(&me, asked, id(6)).await;
    let grade = verdict.map(|verdict| verdict.grade);
    let of_large = large.map_or(0, |large| large.calls());
    (grade.map_err(|why| why.code), small.calls(), of_large)
}

#[tokio::test]
async fn a_model_that_is_missing_is_stood_in_for() {
    let large = ScriptedModel::saying([right()]);
    let done = check(ScriptedModel::missing(), Some(large)).await;
    assert_eq!(done, (Ok(Grade::Good), 1, 1));
}

#[tokio::test]
async fn a_model_that_is_there_is_the_only_one_asked() {
    let small = ScriptedModel::saying([right()]);
    let done = check(small, Some(ScriptedModel::default())).await;
    assert_eq!(done, (Ok(Grade::Good), 1, 0));
}

#[tokio::test]
async fn a_model_that_fails_in_another_way_is_not_stood_in_for() {
    let small = ScriptedModel::saying([Err(ModelError::Unreachable)]);
    let done = check(small, Some(ScriptedModel::default())).await;
    assert_eq!(done, (Err(Code::NoModel), 1, 0));
}

#[tokio::test]
async fn a_missing_model_with_none_to_stand_in_is_said() {
    let done = check(ScriptedModel::missing(), None).await;
    assert_eq!(done, (Err(Code::NoModel), 1, 0));
}

#[tokio::test]
async fn the_stand_in_is_loaded_when_the_model_is_missing() {
    let small = Arc::new(ScriptedModel::missing());
    let large = Arc::new(ScriptedModel::default());
    let (_dir, engine, _clock) = engine();
    let engine = engine
        .with_judge(large.clone())
        .with_first_judge(small.clone());
    book_with_question(&engine, &scope(1)).await;
    let cards = engine.study().cards(&scope(1), 20).await;
    cards.expect("cards");
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
    assert_eq!((small.loads(), large.loads()), (1, 1));
}
