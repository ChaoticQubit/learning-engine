use contract::{CaptureId, JobId, Scope};
use gateway_store::{JobState, StoreError};

use crate::capture::Capture;
use crate::job::job_from;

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
        let done = latest.as_ref().is_some_and(|latest| latest.is_complete());
        let again = match latest {
            _ if done => None,
            Some(latest) if latest.job.state == JobState::Done => Some(latest.progress),
            None => Some(Default::default()),
            Some(_) => None,
        };
        let now = (self.parts.now)();
        let jobs: Vec<_> = again
            .map(|start| job_from(video, job, now, start))
            .into_iter()
            .collect();
        let marks = &self.parts.marks;
        marks.set_video_stopped(scope, video, false, &jobs).await?;
        match (state, self.latest(scope, video).await?) {
            (Some(JobState::Failed), Some(latest)) => {
                self.parts.jobs.retry(scope, latest.job.id).await
            }
            _ => Ok(()),
        }
    }
}
