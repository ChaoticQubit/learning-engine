use std::path::PathBuf;
use std::sync::Arc;

use contract::{CaptureId, Scope, Timestamp};
use gateway_ocr::TextReader;
use gateway_store::{FileStore, JobStore, LibraryStore, MarkStore, StoreError, Taken, Wanted};
use gateway_video::VideoReader;

use crate::film::remove_copy;
use crate::halt::Halt;
use crate::held::{CLAIM_MILLIS, Held};
use crate::upload::LARGEST_VIDEO;
use crate::{job, kind, run};

/// How long after a failure a job is tried again.
const RETRY_MILLIS: i64 = 30 * 1000;

/// The time now, as the program that uses the feature reads it.
pub type Now = Arc<dyn Fn() -> Timestamp + Send + Sync>;

/// What reading videos works with.
pub struct Parts {
    pub jobs: Arc<dyn JobStore>,
    pub marks: Arc<dyn MarkStore>,
    pub books: Arc<dyn LibraryStore>,
    pub files: Arc<dyn FileStore>,
    pub videos: Arc<dyn VideoReader>,
    pub reader: Arc<dyn TextReader>,
    pub now: Now,
    /// A folder of this program for copies of videos while they are read. It
    /// is closed to other users.
    pub folder: PathBuf,
}

/// How one call of [`Capture::run_next`] ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ran {
    /// No video waits to be read.
    Nothing,
    Done,
    Stopped,
    /// The job was taken by somebody else. Nothing was written after that.
    Lost,
    Failed(String),
}

/// Reads the videos of marked pages, one at a time.
#[derive(Clone)]
pub struct Capture {
    pub(crate) parts: Arc<Parts>,
    /// The most bytes of a video that is added.
    pub(crate) largest: u64,
}

impl Capture {
    pub fn new(parts: Parts) -> Self {
        Self {
            parts: Arc::new(parts),
            largest: LARGEST_VIDEO,
        }
    }

    /// The same, refusing a video that has more bytes than this.
    pub fn taking_videos_up_to(self, largest: u64) -> Self {
        Self { largest, ..self }
    }

    /// Says that the learner stopped a video. The pages that are done stay.
    pub async fn stop(&self, scope: &Scope, video: CaptureId) -> Result<(), StoreError> {
        let marks = &self.parts.marks;
        marks.set_video_stopped(scope, video, true, &[]).await
    }

    /// Takes the next video that waits and reads it to its end.
    pub async fn run_next(&self) -> Result<Ran, StoreError> {
        let wanted = Wanted {
            events: false,
            kinds: vec![kind()],
        };
        let now = (self.parts.now)();
        let until = Timestamp::from_millis(now.as_millis() + CLAIM_MILLIS);
        match self.parts.jobs.take(&wanted, now, until).await? {
            Some(taken) => self.run(taken).await,
            None => Ok(Ran::Nothing),
        }
    }

    async fn run(&self, taken: Taken) -> Result<Ran, StoreError> {
        let claim = taken.claim;
        let Some((video, progress)) = job::wanted(&taken.job) else {
            let why = "the job cannot be read".to_owned();
            return self.end(claim, Halt::Failed(why)).await;
        };
        let held = Held {
            parts: &self.parts,
            claim,
            scope: taken.job.scope,
            video,
        };
        let ran = match run::read_video(&held, progress).await {
            Ok(()) => self.finished(claim, Ran::Done).await,
            Err(halt) => self.end(claim, halt).await,
        };
        if ran != Ok(Ran::Lost) {
            remove_copy(&self.parts.folder, video);
        }
        ran
    }

    async fn finished(&self, claim: gateway_store::Claim, ran: Ran) -> Result<Ran, StoreError> {
        match self.parts.jobs.finish(claim, &[]).await {
            Ok(()) => Ok(ran),
            Err(StoreError::ClaimLost) => Ok(Ran::Lost),
            Err(why) => Err(why),
        }
    }

    async fn end(&self, claim: gateway_store::Claim, halt: Halt) -> Result<Ran, StoreError> {
        let why = match halt {
            Halt::Lost => return Ok(Ran::Lost),
            Halt::Stopped => return self.finished(claim, Ran::Stopped).await,
            Halt::Gone => return self.finished(claim, Ran::Done).await,
            Halt::Failed(why) => why,
        };
        let at = (self.parts.now)().as_millis() + RETRY_MILLIS;
        let at = Timestamp::from_millis(at);
        match self.parts.jobs.fail(claim, &why, at).await {
            Ok(()) => Ok(Ran::Failed(why)),
            Err(StoreError::ClaimLost) => Ok(Ran::Lost),
            Err(why) => Err(why),
        }
    }
}
