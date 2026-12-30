use std::sync::Arc;

use contract::{ChoiceContent, Content, Grade, NewQuestion, RoundRequest, Scope, StudyScope};
use engine::Engine;
use testkit::ScriptedModel;
use testkit::samples::{id, scope};

use crate::{add_book, book_with_question, engine, reply};

/// Lets what was started in the background run.
async fn settle() {
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
}

async fn open(engine: &Engine, scope: &Scope) -> usize {
    let cards = engine.study().cards(scope, 20).await.expect("cards");
    settle().await;
    cards.cards.len()
}

async fn answer(engine: &Engine, scope: &Scope, number: u128, question: u128) {
    let said = reply(number, id(question), "Lyon");
    let verdict = engine.study().answer(scope, &said).await;
    assert_eq!(verdict.expect("a verdict").grade, Grade::Unsure);
    settle().await;
}

fn judged(model: &Arc<ScriptedModel>) -> (tempfile::TempDir, Engine) {
    let (dir, engine, _clock) = engine();
    (dir, engine.with_judge(model.clone()))
}

/// An engine that judges, where learner 1 has a typed question to study.
async fn studying(model: &Arc<ScriptedModel>) -> (tempfile::TempDir, Engine) {
    let (dir, engine) = judged(model);
    book_with_question(&engine, &scope(1)).await;
    (dir, engine)
}

async fn add_choice(engine: &Engine, scope: &Scope) {
    let book = add_book(engine, scope, "Spain").await;
    let question = NewQuestion {
        id: id(15),
        book,
        content: Content::Choice(ChoiceContent {
            prompt: "capital of Spain".into(),
            options: vec!["Madrid".into(), "Lyon".into()],
            right: 0,
        }),
        quotes: Vec::new(),
    };
    let added = engine.questions().add(scope, question).await;
    added.expect("a good question");
}

#[tokio::test]
async fn opening_a_session_with_a_typed_question_loads_the_judge() {
    let model = Arc::new(ScriptedModel::default());
    let (_dir, engine) = studying(&model).await;
    assert_eq!(open(&engine, &scope(1)).await, 1);
    assert_eq!(model.loads(), 1);
}

#[tokio::test]
async fn a_round_the_learner_chose_loads_the_judge_too() {
    let model = Arc::new(ScriptedModel::default());
    let (_dir, engine) = studying(&model).await;
    let everything = RoundRequest {
        scope: StudyScope::default(),
        limit: None,
    };
    let round = engine.study().round(&scope(1), &everything).await;
    settle().await;
    assert_eq!(round.expect("a round").cards.len(), 1);
    assert_eq!(model.loads(), 1);
}

#[tokio::test]
async fn a_session_the_judge_has_no_part_in_loads_nothing() {
    let model = Arc::new(ScriptedModel::default());
    let (_dir, engine) = judged(&model);
    assert_eq!(open(&engine, &scope(1)).await, 0);
    add_choice(&engine, &scope(1)).await;
    assert_eq!(open(&engine, &scope(1)).await, 1);
    assert_eq!(model.loads(), 0);
}

#[tokio::test]
async fn each_answer_of_such_a_session_keeps_the_judge_loaded() {
    let model = Arc::new(ScriptedModel::default());
    let (_dir, engine) = studying(&model).await;
    open(&engine, &scope(1)).await;
    answer(&engine, &scope(1), 6, 5).await;
    assert_eq!(model.loads(), 2);
}

#[tokio::test]
async fn an_answer_outside_such_a_session_loads_nothing() {
    let model = Arc::new(ScriptedModel::default());
    let (_dir, engine) = studying(&model).await;
    answer(&engine, &scope(1), 6, 5).await;
    assert_eq!(model.loads(), 0);
}

#[tokio::test]
async fn a_model_that_only_writes_questions_is_not_loaded_for_a_session() {
    let model = Arc::new(ScriptedModel::default());
    let (_dir, engine, _clock) = engine();
    let engine = engine.with_model(model.clone());
    book_with_question(&engine, &scope(1)).await;
    open(&engine, &scope(1)).await;
    assert_eq!(model.loads(), 0);
}

#[tokio::test]
async fn a_slow_load_is_not_waited_for_and_not_asked_for_twice() {
    let model = Arc::new(ScriptedModel::never_loaded([]));
    let (_dir, engine) = studying(&model).await;
    for _ in 0..2 {
        assert_eq!(open(&engine, &scope(1)).await, 1);
    }
    answer(&engine, &scope(1), 6, 5).await;
    assert_eq!(model.loads(), 1);
}
