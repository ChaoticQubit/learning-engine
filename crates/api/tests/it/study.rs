use api::router;
use axum::body::Body;
use axum::http::{Request, header};
use contract::{
    BookQuestions, BookScore, Grade, QuestionCard, QuestionState, Ruling, StudyCards, Verdict,
};
use serde_json::{Value, json};
use testkit::ScriptedModel;
use testkit::samples::id;

use crate::{Answer, App, ByHeader, app_with_book, sent};

const JSON: &str = "application/json";

fn typed(number: u128, book: &str) -> String {
    let book = book.trim_start_matches("/v1/books/");
    let question: contract::QuestionId = id(number);
    let content = json!({
        "format": "typed",
        "prompt": "capital of France",
        "accepted": ["Paris"],
        "wrong": [],
    });
    let new = json!({"id": question, "book": book, "content": content, "quotes": []});
    new.to_string()
}

fn read<T: serde::de::DeserializeOwned>(answer: &Answer) -> T {
    assert_eq!(answer.status.as_u16(), 200, "{}", answer.json());
    serde_json::from_value(answer.json()).expect("the body")
}

/// The path of question `number`.
fn path_of(number: u128) -> String {
    let question: contract::QuestionId = id(number);
    format!("/v1/questions/{}", question.uuid())
}

fn reply(number: u128, text: &str) -> String {
    let answer: contract::AnswerId = id(number);
    let question: contract::QuestionId = id(5);
    let reply = json!({
        "id": answer, "question": question, "text": text, "help": "none", "taken_ms": 9,
    });
    reply.to_string()
}

async fn app_with_question() -> (App, String) {
    let (app, book) = app_with_book().await;
    let added = app.post("/v1/questions", JSON, typed(5, &book)).await;
    let added: QuestionCard = read(&added);
    assert_eq!(added.state, QuestionState::Active);
    (app, book)
}

async fn states(app: &App, book: &str) -> Vec<QuestionState> {
    let listed = app.get(&format!("{book}/questions")).await;
    let listed: BookQuestions = read(&listed);
    listed.cards.iter().map(|card| card.state).collect()
}

async fn done(app: &App, path: &str) -> u16 {
    app.post(path, JSON, Body::empty()).await.status.as_u16()
}

#[tokio::test]
async fn a_question_is_asked_and_the_reply_graded() {
    let (app, _book) = app_with_question().await;
    let due: StudyCards = read(&app.get("/v1/study/cards?limit=10").await);
    assert_eq!((due.cards.len(), due.left_out), (1, 0));
    let unsure = app.post("/v1/study/answers", JSON, reply(6, "Lyon")).await;
    let unsure: Verdict = read(&unsure);
    assert_eq!(unsure.grade, Grade::Unsure);
    let answer: contract::AnswerId = id(7);
    let question: contract::QuestionId = id(5);
    let replied: contract::AnswerId = id(6);
    let said = json!({
        "id": answer, "question": question, "answer": replied, "knew": true, "taken_ms": 1,
    });
    let judged = app
        .post("/v1/study/judgements", JSON, said.to_string())
        .await;
    let judged: Verdict = read(&judged);
    assert_eq!(
        (judged.grade, judged.solution.as_str()),
        (Grade::Good, "Paris")
    );
}

#[tokio::test]
async fn a_question_is_replaced_and_the_request_may_come_again() {
    let (app, book) = app_with_question().await;
    let replace = format!("{}/replace", path_of(5));
    for _ in 0..2 {
        let made = app.post(&replace, JSON, typed(8, &book)).await;
        let made: QuestionCard = read(&made);
        assert_eq!(made.id, id(8));
    }
    let other = app.post(&replace, JSON, typed(9, &book)).await;
    assert_eq!(other.status.as_u16(), 422);
    let expected = [QuestionState::Rejected, QuestionState::Active];
    assert_eq!(states(&app, &book).await, expected);
}

#[tokio::test]
async fn a_question_is_accepted_and_rejected() {
    let (app, book) = app_with_question().await;
    let question = path_of(5);
    assert_eq!(done(&app, &format!("{question}/accept")).await, 204);
    assert_eq!(done(&app, &format!("{question}/reject")).await, 204);
    assert_eq!(done(&app, &format!("{question}/accept")).await, 422);
    assert_eq!(states(&app, &book).await, [QuestionState::Rejected]);
    assert_eq!(done(&app, &format!("{}/accept", path_of(9))).await, 404);
}

#[tokio::test]
async fn a_post_without_a_body_still_says_it_is_json() {
    let (app, book) = app_with_question().await;
    for action in ["accept", "reject", "restore"] {
        let path = format!("{}/{action}", path_of(5));
        let bare = app.send(sent(Request::post(&path), Body::empty())).await;
        assert_eq!(bare.status.as_u16(), 415);
        let form = app.post(&path, "text/plain", Body::empty()).await;
        assert_eq!(form.status.as_u16(), 415);
    }
    assert_eq!(states(&app, &book).await, [QuestionState::Active]);
}

#[tokio::test]
async fn a_limit_is_1_to_200() {
    let app = App::new();
    for (query, status) in [("?limit=0", 422), ("?limit=201", 422), ("", 400)] {
        let answer = app.get(&format!("/v1/study/cards{query}")).await;
        assert_eq!(answer.status.as_u16(), status, "{query}");
    }
}

#[tokio::test]
async fn another_learner_can_neither_see_nor_answer() {
    let (app, book) = app_with_question().await;
    let theirs = |request: axum::http::request::Builder, body: String| {
        let request = request
            .header("x-learner", "2")
            .header(header::CONTENT_TYPE, JSON);
        app.send(request.body(Body::from(body)).expect("a request"))
    };
    let listed = theirs(Request::get(format!("{book}/questions")), String::new()).await;
    assert_eq!(listed.json()["cards"], Value::Array(Vec::new()));
    let due = theirs(Request::get("/v1/study/cards?limit=5"), String::new()).await;
    assert_eq!(due.json()["cards"], Value::Array(Vec::new()));
    let answered = theirs(Request::post("/v1/study/answers"), reply(6, "Paris")).await;
    assert_eq!(answered.status.as_u16(), 404);
    let rejected = theirs(
        Request::post(format!("{}/reject", path_of(5))),
        String::new(),
    )
    .await;
    assert_eq!(rejected.status.as_u16(), 404);
    assert_eq!(done(&app, &format!("{}/reject", path_of(5))).await, 204);
    let restored = theirs(
        Request::post(format!("{}/restore", path_of(5))),
        String::new(),
    )
    .await;
    assert_eq!(restored.status.as_u16(), 404);
    assert_eq!(states(&app, &book).await, [QuestionState::Rejected]);
}

#[tokio::test]
async fn a_rejected_question_is_taken_back() {
    let (app, book) = app_with_question().await;
    let question = path_of(5);
    assert_eq!(done(&app, &format!("{question}/reject")).await, 204);
    assert_eq!(done(&app, &format!("{question}/restore")).await, 204);
    assert_eq!(states(&app, &book).await, [QuestionState::Active]);
    let due: StudyCards = read(&app.get("/v1/study/cards?limit=10").await);
    assert_eq!(due.cards.len(), 1);
    assert_eq!(done(&app, &format!("{}/restore", path_of(9))).await, 404);
}

#[tokio::test]
async fn the_score_of_a_book_is_served() {
    let (app, book) = app_with_question().await;
    let path = format!("{book}/score");
    let new: BookScore = read(&app.get(&path).await);
    assert_eq!((new.points, new.questions, new.due), (Some(0), 1, 1));
    let answered = app.post("/v1/study/answers", JSON, reply(6, "Paris")).await;
    let _: Verdict = read(&answered);
    let after: BookScore = read(&app.get(&path).await);
    assert_eq!(
        (after.coverage, after.answered, after.due),
        (Some(100), 1, 0)
    );
    let other: contract::BookId = id(99);
    let gone = app.get(&format!("/v1/books/{}/score", other.uuid())).await;
    assert_eq!(gone.status.as_u16(), 404, "{}", gone.json());
    assert_eq!(gone.json()["code"], "not-found");
}

fn ask_judge(number: u128) -> (String, String) {
    let answer: contract::AnswerId = id(number);
    let question: contract::QuestionId = id(5);
    let path = format!("/v1/study/answers/{}/judge", answer.uuid());
    (path, json!({ "question": question }).to_string())
}

/// Sends a reply the app cannot tell, and asks the judge about it.
async fn replied_and_ruled(app: &App) -> Answer {
    let answered = app.post("/v1/study/answers", JSON, reply(6, "Lyon")).await;
    let _: Verdict = read(&answered);
    let (path, body) = ask_judge(6);
    app.post(&path, JSON, body).await
}

#[tokio::test]
async fn a_judge_rules_on_a_saved_reply_and_says_why() {
    let said = json!({"reason": "You named a city.", "verdict": "wrong"}).to_string();
    let model = std::sync::Arc::new(ScriptedModel::saying([Ok(said)]));
    let app = App::on(|engine| router(engine.with_judge(model.clone()), ByHeader));
    let added = app.add_book("t", "a").await;
    let book = added.book.id.uuid().to_string();
    let added = app.post("/v1/questions", JSON, typed(5, &book)).await;
    let _: QuestionCard = read(&added);

    for _ in 0..2 {
        let ruled: Verdict = read(&replied_and_ruled(&app).await);
        let reading = ruled.reading.expect("what was said");
        assert_eq!(ruled.grade, Grade::Again);
        assert_eq!(
            (reading.ruling, reading.reason.as_str()),
            (Ruling::Wrong, "You named a city.")
        );
    }

    assert_eq!(model.calls(), 1);
    let (missing, body) = ask_judge(9);
    let missing = app.post(&missing, JSON, body).await;
    assert_eq!(missing.status.as_u16(), 404);
}

#[tokio::test]
async fn without_a_model_a_ruling_is_refused_in_words() {
    let (app, _book) = app_with_question().await;
    let refused = replied_and_ruled(&app).await;
    assert_eq!(refused.json()["code"], "no-model", "{}", refused.json());
    assert_eq!(refused.json()["message"], "no model is set up");
}
