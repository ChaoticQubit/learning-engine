use std::sync::Arc;

use gateway_store::{JobState, OUT_OF_TIME, Store, StoreError};

use super::attempts::{events, started, taken};
use super::case::{Case, Outcome, at, cases, equal, mine, refused};

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_released_claim_is_lost_and_its_job_can_be_taken_at_once,
        a_release_after_the_third_attempt_fails_the_job,
        a_release_leaves_a_finished_job,
    ]
}

async fn a_released_claim_is_lost_and_its_job_can_be_taken_at_once(
    store: Arc<dyn Store>,
) -> Outcome {
    let claim = started(&*store).await?;
    store.save_progress(claim, r#""half""#, at(1000)).await?;
    store.release_claims().await?;
    let saved = store.save_progress(claim, r#""late""#, at(1000)).await;
    refused(saved, &StoreError::ClaimLost, "save_progress")?;
    let job = taken(&*store, 1, 1000).await?.job;
    equal(job.progress, Some(r#""half""#.to_owned()), "progress")
}

async fn a_release_after_the_third_attempt_fails_the_job(store: Arc<dyn Store>) -> Outcome {
    started(&*store).await?;
    for now in [1, 2] {
        store.release_claims().await?;
        taken(&*store, now, 1000).await?;
    }
    store.release_claims().await?;
    let job = store.jobs(&mine()).await?.remove(0);
    equal(job.state, JobState::Failed, "state")?;
    equal(job.error, Some(OUT_OF_TIME.to_owned()), "error")
}

async fn a_release_leaves_a_finished_job(store: Arc<dyn Store>) -> Outcome {
    let claim = started(&*store).await?;
    store.finish(claim, &[]).await?;
    store.release_claims().await?;
    let job = store.jobs(&mine()).await?.remove(0);
    equal(job.state, JobState::Done, "state")?;
    let again = store.take(&events(), at(5), at(10)).await?;
    equal(again.map(|taken| taken.job.id), None, "nothing to take")
}
