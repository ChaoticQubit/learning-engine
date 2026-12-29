use std::sync::Arc;
use std::time::Duration;

use contract::{Code, Grade, Judgement, QuestionId, Ruling, Scope, Verdict};
use engine::{Engine, Model, ModelError};
use serde_json::json;
use testkit::ScriptedModel;
use testkit::samples::{id, scope};

use crate::{book_with_question, engine, reply};

type Said = Result<String, ModelError>;

fn said(verdict: &str) -> Said {
    Ok(json!({ "reason": "You said why.", "verdict": verdict }).to_string())
}

/// An engine where learner 1 has a reply, answer 6, that the app cannot tell.
async fn unsure(judge: Option<Arc<ScriptedModel>>) -> (tempfile::TempDir, Engine, QuestionId) {
    let (dir, engine, _clock) = engine();
    let engine = match judge {
        Some(model) => engine.with_judge(model),
        None => engine,
    };
    let (_, asked) = book_with_question(&engine, &scope(1)).await;
    answer(&engine, asked, 6).await;
    (dir, engine, asked)
}

async fn answer(engine: &Engine, question: QuestionId, number: u128) {
    let said = reply(number, question, "Lyon");
    let verdict = engine.study().answer(&scope(1), &said).await;
    assert_eq!(verdict.expect("a verdict").grade, Grade::Unsure);
}

async fn rule(engine: &Engine, question: QuestionId, number: u128) -> Result<Verdict, Code> {
    let me: Scope = scope(1);
    let ruled = engine.study().ask_judge(&me, question, id(number)).await;
    ruled.map_err(|why| why.code)
}

#[tokio::test]
async fn a_saved_reply_is_ruled_on_once() {
    let model = Arc::new(ScriptedModel::saying([said("partly")]));
    let (_dir, engine, asked) = unsure(Some(model.clone())).await;
    let first = rule(&engine, asked, 6).await.expect("ruled");
    assert_eq!(first.grade, Grade::Again);
    let ruling = first.reading.as_ref().map(|reading| reading.ruling);
    assert_eq!(ruling, Some(Ruling::Partly));
    assert_eq!(rule(&engine, asked, 6).await, Ok(first));
    assert_eq!(model.calls(), 1);
}

#[tokio::test]
async fn two_requests_at_once_ask_once_and_get_one_verdict() {
    let model = Arc::new(ScriptedModel::held([said("right")]));
    let (_dir, engine, asked) = unsure(Some(model.clone())).await;
    let release = async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        model.release();
    };
    let (one, other, ()) = tokio::join!(rule(&engine, asked, 6), rule(&engine, asked, 6), release);
    assert_eq!(one.as_ref().expect("ruled").grade, Grade::Good);
    assert_eq!(one, other);
    assert_eq!(model.calls(), 1);
}

#[tokio::test]
async fn a_ruling_that_comes_after_the_next_reply_is_refused() {
    let model = Arc::new(ScriptedModel::held([said("right"), said("wrong")]));
    let (_dir, engine, asked) = unsure(Some(model.clone())).await;
    let next = async {
        while model.calls() == 0 {
            tokio::task::yield_now().await;
        }
        answer(&engine, asked, 7).await;
        model.release();
    };
    let (late, ()) = tokio::join!(rule(&engine, asked, 6), next);
    assert_eq!(late, Err(Code::Refused));
    let second = rule(&engine, asked, 7).await.expect("ruled");
    assert_eq!(second.grade, Grade::Again);
}

#[tokio::test]
async fn without_a_judge_the_reply_stays_for_the_learner() {
    let drafting = Arc::new(ScriptedModel::saying([said("right")]));
    let (_dir, engine, asked) = unsure(None).await;
    let drafts_only: Arc<dyn Model> = drafting.clone();
    let engine = engine.with_model(drafts_only);
    assert_eq!(rule(&engine, asked, 6).await, Err(Code::NoModel));
    assert_eq!(drafting.calls(), 0, "an answer went to the drafting model");
    let myself = Judgement {
        id: id(8),
        question: asked,
        answer: id(6),
        knew: true,
        taken_ms: 100,
    };
    let verdict = engine.study().judge(&scope(1), &myself).await;
    assert_eq!(verdict.expect("a verdict").grade, Grade::Good);
}

#[tokio::test]
async fn a_judge_that_fails_is_said_in_a_code_and_may_be_asked_again() {
    let failures: [(Said, Code); 3] = [
        (Err(ModelError::Unreachable), Code::NoModel),
        (
            Err(ModelError::Rejected { status: Some(500) }),
            Code::Unavailable,
        ),
        (Ok("I think so".to_owned()), Code::Unavailable),
    ];
    for (failure, code) in failures {
        let model = Arc::new(ScriptedModel::saying([failure, said("right")]));
        let (_dir, engine, asked) = unsure(Some(model)).await;
        assert_eq!(rule(&engine, asked, 6).await, Err(code));
        let second = rule(&engine, asked, 6).await.expect("ruled");
        assert_eq!(second.grade, Grade::Good);
    }
}

#[tokio::test(start_paused = true)]
async fn a_judge_has_30_seconds() {
    let (_dir, engine, asked) = unsure(Some(Arc::new(ScriptedModel::silent_after([])))).await;
    let began = tokio::time::Instant::now();
    assert_eq!(rule(&engine, asked, 6).await, Err(Code::Unavailable));
    assert_eq!(began.elapsed().as_secs(), 30);
}

#[tokio::test]
async fn questions_being_written_do_not_hold_up_a_ruling() {
    let none = || Ok(r#"{"questions":[]}"#.to_owned());
    let writing = Arc::new(ScriptedModel::held([none(), none(), none()]));
    let judging = Arc::new(ScriptedModel::saying([said("right")]));
    let (_dir, engine, _clock) = engine();
    let engine = engine.with_model(writing.clone()).with_judge(judging);
    let (book, asked) = book_with_question(&engine, &scope(1)).await;
    answer(&engine, asked, 6).await;
    let drafts = engine.drafts();
    let request = crate::drafts::request();
    let me = scope(1);
    let ruled = async {
        while writing.calls() == 0 {
            tokio::task::yield_now().await;
        }
        let ruled = rule(&engine, asked, 6).await;
        writing.release();
        ruled
    };
    let (_, ruled) = tokio::join!(drafts.propose(&me, book, request), ruled);
    assert_eq!(ruled.expect("ruled").grade, Grade::Good);
}
