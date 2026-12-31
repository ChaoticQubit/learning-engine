use contract::{CaptureId, JobId, Scope};
use gateway_store::{JobState, NewJob, StoreError};

use crate::capture::Capture;
use crate::job::{Input, job_of};
use crate::status::Latest;

impl Capture {
    /// Says that the learner stopped a video. The pages that are done stay.
    pub async fn stop(&self, scope: &Scope, video: CaptureId) -> Result<(), StoreError> {
        let marks = &self.parts.marks;
        marks.set_video_stopped(scope, video, true, &[]).await
    }

    /// Has a video that was stopped or failed read on from where it was left.
    /// One that waits, runs or is done is left as it is.
    pub async fn take_up(
        &self,
        scope: &Scope,
        video: CaptureId,
        job: JobId,
    ) -> Result<(), StoreError> {
        self.known(scope, video).await?;
        let latest = self.latest(scope, video).await?;
        let state = latest.as_ref().map(|latest| latest.job.state);
        let next: Vec<_> = self.next_job(video, job, latest).into_iter().collect();
        let marks = &self.parts.marks;
        marks.set_video_stopped(scope, video, false, &next).await?;
        self.go_on(scope, video, job).await?;
        match (state, self.latest(scope, video).await?) {
            (Some(JobState::Failed), Some(latest)) => {
                self.parts.jobs.retry(scope, latest.job.id).await
            }
            _ => Ok(()),
        }
    }

    /// Adds the next job of a video that is to be read and whose last job ended
    /// before its end. The end of a run and the wish to read on can come in any
    /// order, so both ask for this afterwards. The store adds one job of both.
    pub(crate) async fn go_on(
        &self,
        scope: &Scope,
        video: CaptureId,
        job: JobId,
    ) -> Result<(), StoreError> {
        let saved = self.parts.marks.video(scope, video).await?;
        if saved.is_none_or(|saved| saved.stopped) {
            return Ok(());
        }
        let latest = self.latest(scope, video).await?;
        let next: Vec<_> = self.next_job(video, job, latest).into_iter().collect();
        self.parts.jobs.add_jobs(scope, &next).await.map(drop)
    }

    /// The job after `latest`, unless that one still works or is complete.
    fn next_job(&self, video: CaptureId, id: JobId, latest: Option<Latest>) -> Option<NewJob> {
        let (start, turn) = match latest {
            None => Default::default(),
            Some(latest) if latest.job.state != JobState::Done || latest.is_complete() => {
                return None;
            }
            Some(latest) => (latest.progress, latest.turn.saturating_add(1)),
        };
        let input = Input { video, start, turn };
        Some(job_of(&input, id, (self.parts.now)()))
    }
}
