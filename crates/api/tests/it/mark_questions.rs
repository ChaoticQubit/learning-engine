use std::sync::Arc;

use api::router;
use axum::http::StatusCode;
use engine::{Engine, Ran, VideoTools};
use serde_json::{Value, json};
use tempfile::TempDir;
use testkit::ScriptedModel;

use crate::videos::{add_video, app_with, get, press};
use crate::{App, ByHeader};

/// An app with a model that finds nothing to ask, and one kept mark in a book.
async fn app() -> (App, Engine, String, TempDir) {
    let nothing = [(); 3].map(|()| Ok(r#"{"questions":[]}"#.to_owned()));
    let model = Arc::new(ScriptedModel::saying(nothing));
    let (app, engine, book, folder) = app_with(None, |plain| plain.with_model(model)).await;
    add_video(&app, &book).await;
    let videos = engine.videos().expect("switched on");
    assert_eq!(videos.read_next().await.expect("a turn"), Ran::Done);
    press(&app, &format!("{book}/marks/keep")).await;
    (app, engine, book, folder)
}

fn stands(state: &str, [marks, done, questions, without]: [u32; 4]) -> Value {
    json!({"state": state, "marks": marks, "marks_done": done, "questions": questions,
        "without": without, "failure": null})
}

#[tokio::test]
async fn questions_are_asked_for_followed_and_stopped() {
    let (app, engine, book, _folder) = app().await;
    let path = format!("{book}/marks/questions");
    assert_eq!(get(&app, &path).await.1, stands("idle", [0; 4]));
    let stop = format!("{path}/stop");
    for (press_on, state) in [(&path, "waiting"), (&stop, "stopped"), (&path, "waiting")] {
        assert_eq!(press(&app, press_on).await, StatusCode::NO_CONTENT);
        let stood = get(&app, &path).await.1;
        assert_eq!(stood, stands(state, [1, 0, 0, 0]));
    }
    let writer = engine.mark_writer().expect("switched on");
    assert_eq!(writer.write_next().await.expect("a turn"), Ran::Done);
    assert_eq!(get(&app, &path).await.1, stands("done", [1, 1, 0, 1]));
    let (_, marks) = get(&app, &format!("{book}/marks")).await;
    assert_eq!(marks[0]["questions"], 0);
}

#[tokio::test]
async fn a_wish_without_json_or_of_nobody_is_refused() {
    let (app, _, book, _folder) = app().await;
    let path = format!("{book}/marks/questions");
    let text = app.post(&path, "text/plain", "").await;
    assert_eq!(text.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    let nobody = "/v1/books/00000000-0000-0000-0000-000000000000/marks/questions";
    assert_eq!(get(&app, nobody).await.0, StatusCode::NOT_FOUND);
    assert_eq!(press(&app, nobody).await, StatusCode::NOT_FOUND);
    let stop = press(&app, &format!("{nobody}/stop")).await;
    assert_eq!(stop, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn there_is_no_way_in_while_videos_are_off_and_no_wish_without_a_model() {
    let off = App::new();
    let added = off.add_book("t", "a line").await;
    let path = format!("/v1/books/{}/marks/questions", added.book.id.uuid());
    assert_eq!(get(&off, &path).await.0, StatusCode::NOT_FOUND);
    assert_eq!(press(&off, &path).await, StatusCode::NOT_FOUND);
    let folder = TempDir::new().expect("a folder");
    let tools = VideoTools::of_this_machine(folder.path().to_owned(), None);
    let app = App::on(|plain| router(plain.with_videos(tools), ByHeader));
    let added = app.add_book("t", "a line").await;
    let path = format!("/v1/books/{}/marks/questions", added.book.id.uuid());
    let refused = app.post(&path, "application/json", "").await;
    assert_eq!(refused.json()["code"], "no-model");
}
