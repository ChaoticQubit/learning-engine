use api::router;
use serde_json::json;

use crate::videos::app;
use crate::{App, ByHeader};

#[tokio::test]
async fn a_screen_learns_whether_videos_can_be_read_here() {
    let off = App::on(|plain| router(plain, ByHeader));
    let answer = off.get("/v1/videos/state").await.json();
    let why = "reading videos is switched off";
    assert_eq!(answer, json!({"ready": false, "why": why}));

    let why = "ffmpeg and ffprobe are not installed";
    let (broken, ..) = app(Some(why)).await;
    let answer = broken.get("/v1/videos/state").await.json();
    assert_eq!(answer, json!({"ready": false, "why": why}));

    let (able, ..) = app(None).await;
    let answer = able.get("/v1/videos/state").await.json();
    assert_eq!(answer, json!({"ready": true, "why": null}));
}
