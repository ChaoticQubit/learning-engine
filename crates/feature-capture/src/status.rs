use contract::{CaptureId, MarkState, Scope, VideoPage, VideoProgress, VideoState, VideoStep};
use gateway_store::{Job, JobState, StoreError, Video};

use crate::capture::Capture;
use crate::job;
use crate::progress::{Moment, Progress, units};

/// The latest job of a video and how far it says it is.
pub(crate) struct Latest {
    pub(crate) job: Job,
    pub(crate) progress: Progress,
    pub(crate) turn: u32,
}

impl Latest {
    pub(crate) fn is_complete(&self) -> bool {
        self.progress.moments.as_ref().is_some_and(|moments| {
            let read = moments.iter().all(|moment| moment.seen.is_some());
            read && self.progress.done as usize == units(moments).len()
        })
    }

    fn is_active(&self) -> bool {
        matches!(self.job.state, JobState::Queued | JobState::Running)
    }
}

impl Capture {
    /// `NotFound` for a video the learner does not have.
    pub(crate) async fn known(&self, scope: &Scope, id: CaptureId) -> Result<Video, StoreError> {
        let video = self.parts.marks.video(scope, id).await?;
        video.ok_or(StoreError::NotFound)
    }

    /// The job of a video that waits or runs, and else the last one.
    pub(crate) async fn latest(
        &self,
        scope: &Scope,
        video: CaptureId,
    ) -> Result<Option<Latest>, StoreError> {
        let jobs = self.parts.jobs.jobs(scope).await?;
        let of_video = jobs.into_iter().filter_map(|job| {
            let asked = job::wanted(&job)?;
            let (progress, turn) = (asked.progress, asked.turn);
            (asked.video == video).then_some(Latest {
                job,
                progress,
                turn,
            })
        });
        Ok(of_video.max_by_key(|latest| (latest.is_active(), latest.turn)))
    }

    /// How far the reading of a video is.
    pub async fn progress(
        &self,
        scope: &Scope,
        id: CaptureId,
    ) -> Result<VideoProgress, StoreError> {
        let video = self.known(scope, id).await?;
        let latest = self.latest(scope, id).await?;
        let marks = self.parts.marks.marks(scope, video.book).await?;
        let marks = marks
            .iter()
            .filter(|mark| mark.video == Some(id) && mark.state != MarkState::Removed);
        let state = state(&video, latest.as_ref());
        let progress = latest.as_ref().map(|latest| latest.progress.clone());
        let progress = progress.unwrap_or_default();
        let moments = progress.moments.as_deref().unwrap_or_default();
        let read: Vec<Moment> = moments
            .iter()
            .filter(|m| m.seen.is_some())
            .copied()
            .collect();
        let failure = latest.and_then(|latest| latest.job.error);
        Ok(VideoProgress {
            id,
            state,
            step: (state != VideoState::Done).then(|| step(&progress)),
            stills: moments.len() as u32,
            stills_read: read.len() as u32,
            pages_found: units(&read).len() as u32,
            pages_done: progress.done,
            marks: marks.count() as u32,
            failure,
        })
    }

    /// What became of each page of a video.
    pub async fn pages(
        &self,
        scope: &Scope,
        video: CaptureId,
    ) -> Result<Vec<VideoPage>, StoreError> {
        self.parts.marks.video_pages(scope, video).await
    }
}

fn state(video: &Video, latest: Option<&Latest>) -> VideoState {
    let Some(latest) = latest else {
        return VideoState::Stopped;
    };
    let done = latest.job.state == JobState::Done;
    if done && latest.is_complete() {
        return VideoState::Done;
    }
    match latest.job.state {
        _ if video.stopped => VideoState::Stopped,
        JobState::Queued => VideoState::Waiting,
        JobState::Running => VideoState::Reading,
        JobState::Failed => VideoState::Failed,
        JobState::Done => VideoState::Stopped,
    }
}

fn step(progress: &Progress) -> VideoStep {
    match &progress.moments {
        None => VideoStep::FindingStillPages,
        Some(moments) if moments.iter().any(|m| m.seen.is_none()) => VideoStep::ReadingStills,
        Some(_) => VideoStep::FindingMarks,
    }
}
