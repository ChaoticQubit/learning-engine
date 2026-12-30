use std::sync::Arc;
use std::time::Duration;

use contract::{Scope, Timestamp};
use gateway_store::{Claim, JobStore, StoreError};
use tokio::time::sleep;

use super::job::Progress;
use crate::Clock;

const CLAIM_MILLIS: i64 = 60 * 1000;
/// How often a claim is renewed while a mark is written, and so how soon a
/// stop of the learner is heard.
const HEARTBEAT: Duration = Duration::from_secs(1);

/// Why a run ended before the last mark.
pub(super) enum Halt {
    /// The learner stopped it, or somebody else holds the job. Nothing more is
    /// written.
    Lost,
    /// The model is off or cannot be reached.
    ModelGone(String),
    /// The book was removed.
    Gone,
    /// What went wrong, with no text of the book in it.
    Failed(String),
}

impl From<StoreError> for Halt {
    fn from(why: StoreError) -> Self {
        match why {
            StoreError::ClaimLost => Self::Lost,
            StoreError::NotFound => Self::Gone,
            StoreError::Unavailable(_) => Self::Failed("the database is not available".to_owned()),
            _ => Self::Failed("the database refused a step of the writing".to_owned()),
        }
    }
}

/// The job that is worked on, with its progress.
pub(super) struct Held {
    pub(super) jobs: Arc<dyn JobStore>,
    pub(super) clock: Arc<dyn Clock>,
    pub(super) claim: Claim,
    pub(super) scope: Scope,
    pub(super) progress: Progress,
}

impl Held {
    /// Saves the progress and renews the claim.
    pub(super) async fn save(&self) -> Result<(), Halt> {
        let progress = serde_json::to_string(&self.progress).expect("plain data is written");
        let until = Timestamp::from_millis(self.clock.now().as_millis() + CLAIM_MILLIS);
        let saved = self.jobs.save_progress(self.claim, &progress, until);
        Ok(saved.await?)
    }

    /// Renews the claim for as long as it holds, and says why it no longer does.
    pub(super) async fn keep(&self) -> Halt {
        loop {
            sleep(HEARTBEAT).await;
            if let Err(halt) = self.save().await {
                return halt;
            }
        }
    }

    pub(super) fn claimed_until(now: Timestamp) -> Timestamp {
        Timestamp::from_millis(now.as_millis() + CLAIM_MILLIS)
    }
}
