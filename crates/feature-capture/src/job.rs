use contract::{CaptureId, JobId, Timestamp};
use gateway_store::{Job, NewJob, TaskKind, Work};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::progress::Progress;

const KIND: &str = "read-video";

/// What a job that reads a video is given.
#[derive(Serialize, Deserialize)]
pub(crate) struct Input {
    pub(crate) video: CaptureId,
    /// What an earlier job that was stopped had done.
    #[serde(default)]
    pub(crate) start: Progress,
    /// How many jobs of the video came before, which tells the last one where
    /// two became ready in the same moment.
    #[serde(default)]
    pub(crate) turn: u32,
}

/// The id for the next job of the same video, where nobody gives one.
pub(crate) fn id_after(job: JobId) -> JobId {
    JobId::from_uuid(Uuid::from_u128(job.uuid().as_u128().wrapping_add(1)))
}

/// What a job asks for, as far as it is by now.
pub(crate) struct Asked {
    pub(crate) video: CaptureId,
    pub(crate) progress: Progress,
    pub(crate) turn: u32,
}

pub fn kind() -> TaskKind {
    KIND.parse().expect("a name of letters and a hyphen")
}

/// The job that reads one video, to be saved together with the video. Only one
/// such job of a video waits or runs at a time.
pub fn new_job(video: CaptureId, id: JobId, ready: Timestamp) -> NewJob {
    let input = Input {
        video,
        start: Progress::default(),
        turn: 0,
    };
    job_of(&input, id, ready)
}

pub(crate) fn job_of(input: &Input, id: JobId, ready: Timestamp) -> NewJob {
    NewJob {
        id,
        key: format!("{KIND}:{}", input.video.uuid()),
        work: Work::Task {
            kind: kind(),
            input: serde_json::to_string(input).expect("plain data is written"),
        },
        ready,
    }
}

/// The video of a job and where to go on. Nothing for a job that is not one of
/// these or cannot be read.
pub(crate) fn wanted(job: &Job) -> Option<Asked> {
    let Work::Task { input, .. } = &job.work else {
        return None;
    };
    let input: Input = serde_json::from_str(input).ok()?;
    let saved = job.progress.as_deref();
    let progress = match saved {
        Some(text) => serde_json::from_str(text).ok()?,
        None => input.start,
    };
    Some(Asked {
        video: input.video,
        progress,
        turn: input.turn,
    })
}
