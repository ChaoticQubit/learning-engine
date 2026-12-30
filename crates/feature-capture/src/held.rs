use contract::{CaptureId, Scope, Timestamp};
use gateway_store::{Claim, Video};

use crate::capture::Parts;
use crate::halt::Halt;
use crate::progress::Progress;

/// How long a claim lasts past its last renewal: the first reading of a
/// process can take 102 s and a page 34 s on a busy machine.
pub(crate) const CLAIM_MILLIS: i64 = 5 * 60 * 1000;

/// One job that is being run.
pub(crate) struct Held<'a> {
    pub(crate) parts: &'a Parts,
    pub(crate) claim: Claim,
    pub(crate) scope: Scope,
    pub(crate) video: CaptureId,
}

impl Held<'_> {
    /// Saves how far the job is, which renews the claim, and then says whether
    /// to go on.
    pub(crate) async fn save(&self, progress: &Progress) -> Result<(), Halt> {
        let text = serde_json::to_string(progress).map_err(Halt::failed)?;
        let now = (self.parts.now)().as_millis();
        let until = Timestamp::from_millis(now + CLAIM_MILLIS);
        let saved = self.parts.jobs.save_progress(self.claim, &text, until);
        saved.await?;
        self.wanted().await.map(drop)
    }

    /// The video, if it is still to be read.
    pub(crate) async fn wanted(&self) -> Result<Video, Halt> {
        let saved = self.parts.marks.video(&self.scope, self.video).await?;
        match saved {
            None => Err(Halt::Gone),
            Some(video) if video.stopped => Err(Halt::Stopped),
            Some(video) => Ok(video),
        }
    }
}
