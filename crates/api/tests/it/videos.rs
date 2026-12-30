use std::sync::Arc;

use api::router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use engine::{Engine, Ran, VideoTools};
use serde_json::{Value, json};
use tempfile::TempDir;
use testkit_film::{DrawnReader, DrawnVideos, Shot, film};

use crate::{Answer, App, ByHeader, sent};

/// A PDF with the first page of the drawn book, its lines under each other.
fn drawn_book() -> Vec<u8> {
    let lines: Vec<String> = testkit_film::drawn_text(0)
        .lines()
        .map(|line| format!("({line}) Tj 0 -20 Td"))
        .collect();
    let content = format!("BT /F1 12 Tf 20 900 Td {} ET", lines.join(" "));
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 1000 1000] /Contents 5 0 R \
         /Resources << /Font << /F1 3 0 R >> >> >>"
            .to_owned(),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
    ];
    testkit::pdf::file(&objects, "")
}

/// An app that reads drawn videos, one of its learners' books, and its engine.
pub(crate) async fn app(missing: Option<&str>) -> (App, Engine, String, TempDir) {
    app_with(missing, |engine| engine).await
}

/// [`app`] with what `more` adds to its engine.
pub(crate) async fn app_with(
    missing: Option<&str>,
    more: impl FnOnce(Engine) -> Engine,
) -> (App, Engine, String, TempDir) {
    let folder = TempDir::new().expect("a folder");
    let tools = VideoTools {
        videos: Arc::new(DrawnVideos),
        reader: Arc::new(DrawnReader),
        folder: folder.path().to_owned(),
        missing: missing.map(str::to_owned),
    };
    let mut engine = None;
    let app = App::on(|plain| {
        let made = more(plain).with_videos(tools);
        engine = Some(made.clone());
        router(made, ByHeader)
    });
    let added = app.post("/v1/books?title=drawn", "application/pdf", drawn_book());
    let id = added.await.json()["book"]["id"].as_str().map(str::to_owned);
    let path = format!("/v1/books/{}", id.expect("an added book"));
    (app, engine.expect("an engine"), path, folder)
}

fn files_in(folder: &TempDir) -> usize {
    let files = std::fs::read_dir(folder.path()).expect("the folder");
    files.count()
}

fn video() -> Vec<u8> {
    let shot = Shot {
        tenths: 7,
        underlines: vec![[1, 1, 3]],
        ..Shot::default()
    };
    film(&[shot])
}

pub(crate) async fn get(app: &App, path: &str) -> (StatusCode, Value) {
    let answer = app.get(path).await;
    (answer.status, answer.json())
}

pub(crate) async fn press(app: &App, path: &str) -> StatusCode {
    app.post(path, "application/json", "").await.status
}

pub(crate) async fn add_video(app: &App, book: &str) -> Answer {
    let to = format!("{book}/videos");
    app.post(&to, "video/mp4", video()).await
}

#[tokio::test]
async fn a_video_is_added_read_and_its_marks_are_decided() {
    let (app, engine, book, _folder) = app(None).await;
    let added = add_video(&app, &book).await;
    assert_eq!(added.status, StatusCode::OK);
    let id = added.json()["id"].as_str().expect("an id").to_owned();
    let (_, listed) = get(&app, &format!("{book}/videos")).await;
    assert_eq!(listed, json!([added.json()]));
    let (_, waiting) = get(&app, &format!("/v1/videos/{id}")).await;
    assert_eq!(waiting["state"], "waiting");
    let videos = engine.videos().expect("switched on");
    assert_eq!(videos.read_next().await.expect("a turn"), Ran::Done);
    let (_, done) = get(&app, &format!("/v1/videos/{id}")).await;
    assert_eq!(done["state"], "done");
    let (_, pages) = get(&app, &format!("/v1/videos/{id}/pages")).await;
    assert_eq!(pages.as_array().map(Vec::len), Some(1));
    let (_, marks) = get(&app, &format!("{book}/marks")).await;
    assert_eq!(marks[0]["state"], "waiting");
    let mark = marks[0]["id"].as_str().expect("a mark");
    let removed = press(&app, &format!("/v1/marks/{mark}/remove")).await;
    assert_eq!(removed, StatusCode::NO_CONTENT);
    let kept = press(&app, &format!("{book}/marks/keep")).await;
    assert_eq!(kept, StatusCode::NO_CONTENT);
    let (_, marks) = get(&app, &format!("{book}/marks")).await;
    assert_eq!(marks[0]["state"], "removed");
}

#[tokio::test]
async fn a_video_is_stopped_and_taken_up() {
    let (app, _, book, _folder) = app(None).await;
    let added = add_video(&app, &book).await;
    let path = format!("/v1/videos/{}", added.json()["id"].as_str().expect("id"));
    let stopped = press(&app, &format!("{path}/stop")).await;
    assert_eq!(stopped, StatusCode::NO_CONTENT);
    assert_eq!(get(&app, &path).await.1["state"], "stopped");
    let taken = press(&app, &format!("{path}/resume")).await;
    assert_eq!(taken, StatusCode::NO_CONTENT);
    assert_eq!(get(&app, &path).await.1["state"], "waiting");
}

#[tokio::test]
async fn what_is_no_video_or_too_large_or_of_nobody_is_refused() {
    let (app, _, book, folder) = app(None).await;
    let to = format!("{book}/videos");
    let text = app.post(&to, "video/mp4", "a text, not a video").await;
    assert_eq!(text.status, StatusCode::BAD_REQUEST);
    assert_eq!(text.json()["code"], "bad-file");
    let kind = app.post(&to, "text/plain", video()).await;
    assert_eq!(kind.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    let large = Request::post(&to)
        .header(header::CONTENT_TYPE, "video/quicktime")
        .header(header::CONTENT_LENGTH, "900000001");
    let large = app.send(sent(large, Body::empty())).await;
    assert_eq!(large.status, StatusCode::PAYLOAD_TOO_LARGE);
    let other = "/v1/books/00000000-0000-0000-0000-000000000000/videos";
    let other = app.post(other, "video/mp4", video()).await;
    assert_eq!(other.status, StatusCode::NOT_FOUND);
    assert_eq!(files_in(&folder), 0);
}

#[tokio::test]
async fn a_machine_that_cannot_read_videos_says_so_before_the_body() {
    let (app, _, book, folder) = app(Some("ffmpeg and ffprobe are not installed")).await;
    let refused = app
        .post(&format!("{book}/videos"), "video/mp4", video())
        .await;
    assert_eq!(refused.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        refused.json()["message"],
        "ffmpeg and ffprobe are not installed"
    );
    assert_eq!(files_in(&folder), 0);
}

#[tokio::test]
async fn while_it_is_switched_off_there_are_no_videos() {
    let app = App::new();
    let book = app.add_book("drawn", "a line").await;
    let path = format!("/v1/books/{}", book.book.id.uuid());
    for route in ["videos", "marks"] {
        let (status, _) = get(&app, &format!("{path}/{route}")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{route}");
    }
}
