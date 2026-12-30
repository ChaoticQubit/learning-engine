use std::future::poll_fn;
use std::pin::Pin;

use axum::Json;
use axum::body::HttpBody;
use axum::extract::{Extension, State};
use axum::http::StatusCode;
use axum::routing::{MethodRouter, post};
use contract::{CaptureId, Scope, VideoCard, VideoPage, VideoProgress, VideosState};
use engine::Engine;

use crate::error::ApiError;
use crate::input::{Ids, OwnBook, SaidJson, VideoBody};

/// Takes a video, which goes to disk as it arrives. It is refused before a
/// byte of it is read when it could not be read here.
pub(crate) async fn add(
    State(engine): State<Engine>,
    OwnBook(scope, book): OwnBook,
    VideoBody(mut body): VideoBody,
) -> Result<Json<VideoCard>, ApiError> {
    let videos = engine.videos()?;
    let mut upload = videos.upload(&scope, book).await?;
    while let Some(frame) = poll_fn(|context| Pin::new(&mut body).poll_frame(context)).await {
        let frame = frame.map_err(|_| ApiError::bad_request("the body did not arrive"))?;
        if let Ok(bytes) = frame.into_data() {
            upload = upload.write(bytes).await?;
        }
    }
    Ok(Json(videos.add(&scope, book, upload).await?))
}

pub(crate) async fn state(State(engine): State<Engine>) -> Json<VideosState> {
    Json(engine.videos_state())
}

pub(crate) async fn list(
    State(engine): State<Engine>,
    OwnBook(scope, book): OwnBook,
) -> Result<Json<Vec<VideoCard>>, ApiError> {
    Ok(Json(engine.videos()?.list(&scope, book).await?))
}

pub(crate) async fn progress(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    Ids(video): Ids<CaptureId>,
) -> Result<Json<VideoProgress>, ApiError> {
    Ok(Json(engine.videos()?.progress(&scope, video).await?))
}

pub(crate) async fn pages(
    State(engine): State<Engine>,
    Extension(scope): Extension<Scope>,
    Ids(video): Ids<CaptureId>,
) -> Result<Json<Vec<VideoPage>>, ApiError> {
    Ok(Json(engine.videos()?.pages(&scope, video).await?))
}

/// What a learner asks of a video, with no body to say it in.
#[derive(Clone, Copy)]
pub(crate) enum Wish {
    Stop,
    TakeUp,
}

pub(crate) fn asks(wish: Wish) -> MethodRouter<Engine> {
    post(
        move |State(engine): State<Engine>,
              Extension(scope): Extension<Scope>,
              Ids(video): Ids<CaptureId>,
              _: SaidJson| async move {
            let videos = engine.videos()?;
            match wish {
                Wish::Stop => videos.stop(&scope, video).await?,
                Wish::TakeUp => videos.take_up(&scope, video).await?,
            }
            Ok::<_, ApiError>(StatusCode::NO_CONTENT)
        },
    )
}
