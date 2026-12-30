use std::sync::Arc;

use gateway_store::{Job, JobState, OUT_OF_TIME, Store, StoreError};

use super::attempts::{events, started, taken};
use super::case::{Case, Outcome, at, cases, equal, mine, refused};

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_released_claim_is_lost_and_its_job_can_be_taken_at_once,
        a_release_after_the_third_attempt_fails_the_job,
        a_release_leaves_a_finished_job,
        progress_that_moved_on_counts_the_attempts_again,
        a_job_that_stops_three_times_at_one_step_fails,
    ]
}

async fn only_job(store: &dyn Store) -> Result<Job, StoreError> {
    Ok(store.jobs(&mine()).await?.remove(0))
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
    let job = only_job(&*store).await?;
    equal(job.state, JobState::Failed, "state")?;
    equal(job.error, Some(OUT_OF_TIME.to_owned()), "error")
}

async fn a_release_leaves_a_finished_job(store: Arc<dyn Store>) -> Outcome {
    let claim = started(&*store).await?;
    store.finish(claim, &[]).await?;
    store.release_claims().await?;
    let job = only_job(&*store).await?;
    equal(job.state, JobState::Done, "state")?;
    let again = store.take(&events(), at(5), at(10)).await?;
    equal(again.map(|taken| taken.job.id), None, "nothing to take")
}

async fn progress_that_moved_on_counts_the_attempts_again(store: Arc<dyn Store>) -> Outcome {
    let claim = started(&*store).await?;
    store.save_progress(claim, r#""one""#, at(100)).await?;
    store.release_claims().await?;
    let claim = taken(&*store, 1, 100).await?.claim;
    store.release_claims().await?;
    let claim_of_third = taken(&*store, 2, 100).await?.claim;
    refused(
        store.save_progress(claim, r#""late""#, at(100)).await,
        &StoreError::ClaimLost,
        "the old claim",
    )?;
    store
        .save_progress(claim_of_third, r#""two""#, at(100))
        .await?;
    let job = only_job(&*store).await?;
    equal(job.attempts, 1, "attempts")
}

async fn a_job_that_stops_three_times_at_one_step_fails(store: Arc<dyn Store>) -> Outcome {
    let mut claim = started(&*store).await?;
    for now in [1, 2] {
        store.save_progress(claim, r#""one""#, at(100)).await?;
        store.release_claims().await?;
        claim = taken(&*store, now, 100).await?.claim;
    }
    store.save_progress(claim, r#""one""#, at(100)).await?;
    store.release_claims().await?;
    let job = only_job(&*store).await?;
    equal(job.state, JobState::Failed, "state")
}
