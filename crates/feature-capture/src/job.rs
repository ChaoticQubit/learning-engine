use contract::{CaptureId, JobId, Timestamp};
use gateway_store::{Job, NewJob, TaskKind, Work};
use serde::{Deserialize, Serialize};

use crate::progress::Progress;

const KIND: &str = "read-video";

/// What a job that reads a video is given.
#[derive(Serialize, Deserialize)]
pub(crate) struct Input {
    pub(crate) video: CaptureId,
    /// What an earlier job that was stopped had done.
    #[serde(default)]
    pub(crate) start: Progress,
}

pub fn kind() -> TaskKind {
    KIND.parse().expect("a name of letters and a hyphen")
}

/// The job that reads one video, to be saved together with the video. Only one
/// such job of a video waits or runs at a time.
pub fn new_job(video: CaptureId, id: JobId, ready: Timestamp) -> NewJob {
    job_from(video, id, ready, Progress::default())
}

/// The job that goes on where `start` says an earlier one stopped.
pub(crate) fn job_from(video: CaptureId, id: JobId, ready: Timestamp, start: Progress) -> NewJob {
    let input = Input { video, start };
    NewJob {
        id,
        key: format!("{KIND}:{}", video.uuid()),
        work: Work::Task {
            kind: kind(),
            input: serde_json::to_string(&input).expect("plain data is written"),
        },
        ready,
    }
}

/// The video of a job and where to go on. Nothing for a job that is not one of
/// these or cannot be read.
pub(crate) fn wanted(job: &Job) -> Option<(CaptureId, Progress)> {
    let Work::Task { input, .. } = &job.work else {
        return None;
    };
    let input: Input = serde_json::from_str(input).ok()?;
    let saved = job.progress.as_deref();
    let progress = match saved {
        Some(text) => serde_json::from_str(text).ok()?,
        None => input.start,
    };
    Some((input.video, progress))
}
