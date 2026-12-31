use std::sync::Arc;

use gateway_store::{Claim, JobState, Store, StoreError, Wanted};

use super::attempts::{broken, events, reads, started, taken};
use super::case::{Case, Outcome, Standing, Why, at, cases, equal, mine, other, refused};
use super::jobs::{add, added, job_of, keyed, lists, other_contents, ready_at, same_jobs};
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        save_progress_saves_and_moves_the_end_of_the_time,
        finish_ends_the_job_and_saves_the_follow_ups,
        the_key_of_a_finished_job_is_free_for_its_follow_ups,
        follow_ups_follow_the_job_rules,
        a_refused_follow_up_leaves_the_job_running,
        finish_again_changes_nothing,
        fail_queues_the_job_with_the_message_and_retry_at,
        the_third_failure_fails_the_job,
        fail_again_changes_nothing,
        a_finished_claim_takes_no_fail_or_progress,
        a_failed_claim_takes_no_finish_or_progress,
        a_claim_is_lost_once_the_job_is_taken_again,
        a_claim_stays_lost_after_retry,
        a_claim_is_lost_once_a_take_applied_its_end,
        a_claim_on_no_job_is_lost,
        cancel_ends_a_waiting_job_and_frees_its_key,
        a_claim_is_lost_once_the_job_is_cancelled,
        cancel_leaves_an_ended_job_as_it_is,
        cancel_of_a_job_of_somebody_else_is_not_found,
    ]
}

/// Takes job 1 and fails it as "broken", to be tried again at `retry_at`.
async fn failed(store: &dyn Store, retry_at: i64) -> Result<Claim, Why> {
    let claim = started(store).await?;
    store.fail(claim, "broken", at(retry_at)).await?;
    Ok(claim)
}

async fn lost<T: std::fmt::Debug>(answer: Result<T, StoreError>, what: &str) -> Outcome {
    refused(answer, &StoreError::ClaimLost, what)
}

async fn progress_is_lost(store: &dyn Store, claim: Claim, until: i64) -> Outcome {
    let saved = store.save_progress(claim, r#""late""#, at(until)).await;
    lost(saved, "save_progress").await
}

async fn save_progress_saves_and_moves_the_end_of_the_time(store: Arc<dyn Store>) -> Outcome {
    let claim = started(&*store).await?;
    store.save_progress(claim, r#""half""#, at(500)).await?;
    store.save_progress(claim, r#""most""#, at(500)).await?;
    let early = store.take(&events(), at(499), at(600)).await?;
    equal(early.map(|taken| taken.job.id), None, "before the new end")?;
    let job = taken(&*store, 500, 600).await?.job;
    equal(job.progress, Some(r#""most""#.to_owned()), "progress")
}

async fn finish_ends_the_job_and_saves_the_follow_ups(store: Arc<dyn Store>) -> Outcome {
    let theirs = samples::job(1);
    let batch = std::slice::from_ref(&theirs);
    store.add_jobs(&other(), batch).await?;
    let claim = taken(&*store, 0, 100).await?.claim;
    let next = samples::job(2);
    store.finish(claim, std::slice::from_ref(&next)).await?;
    let done = Standing {
        state: JobState::Done,
        attempts: 1,
        ..Standing::added(&theirs)
    };
    let want = vec![(&theirs, done), (&next, Standing::added(&next))];
    lists(&*store, other(), want).await?;
    equal(store.jobs(&mine()).await?, Vec::new(), "my jobs")
}

async fn the_key_of_a_finished_job_is_free_for_its_follow_ups(store: Arc<dyn Store>) -> Outcome {
    let claim = started(&*store).await?;
    let next = keyed(2, 1);
    store.finish(claim, std::slice::from_ref(&next)).await?;
    reads(&*store, &next, Standing::added(&next)).await
}

async fn follow_ups_follow_the_job_rules(store: Arc<dyn Store>) -> Outcome {
    let claim = started(&*store).await?;
    let waiting = ready_at(2, 900);
    add(&*store, std::slice::from_ref(&waiting)).await?;
    let follow_ups = [waiting, keyed(3, 2), samples::job(4), keyed(5, 4)];
    store.finish(claim, &follow_ups).await?;
    let jobs = store.jobs(&mine()).await?;
    let ids: Vec<_> = jobs.into_iter().map(|job| job.id).collect();
    let want = [1, 4, 2].map(samples::id);
    equal(ids, want.to_vec(), "jobs")
}

async fn a_refused_follow_up_leaves_the_job_running(store: Arc<dyn Store>) -> Outcome {
    added(&*store).await?;
    let claim = taken(&*store, 0, 1).await?.claim;
    store.fail(claim, "broken", at(0)).await?;
    let claim = taken(&*store, 0, 100).await?.claim;
    let [torn, _] = other_contents(&samples::job(2));
    let follow_ups = [samples::job(3), samples::job(2), torn];
    same_jobs(&*store, async {
        let finished = store.finish(claim, &follow_ups).await;
        refused(finished, &StoreError::Duplicate, "finish")
    })
    .await?;
    store.finish(claim, &[]).await?;
    let job = job_of(&*store, claim.job).await?;
    equal(job.state, JobState::Done, "the claim is still good")
}

async fn finish_again_changes_nothing(store: Arc<dyn Store>) -> Outcome {
    let claim = started(&*store).await?;
    store.finish(claim, &[samples::job(2)]).await?;
    let [torn, _] = other_contents(&samples::job(2));
    let late = [samples::job(3), torn];
    same_jobs(&*store, async { Ok(store.finish(claim, &late).await?) }).await
}

async fn fail_queues_the_job_with_the_message_and_retry_at(store: Arc<dyn Store>) -> Outcome {
    failed(&*store, 700).await?;
    let new = samples::job(1);
    let want = Standing {
        attempts: 1,
        ..broken(&new, 700)
    };
    reads(&*store, &new, want).await
}

async fn the_third_failure_fails_the_job(store: Arc<dyn Store>) -> Outcome {
    let new = added(&*store).await?;
    for (message, retry_at) in [("first", 3), ("second", 3), ("third", 7)] {
        let claim = taken(&*store, 3, 100).await?.claim;
        store.fail(claim, message, at(retry_at)).await?;
    }
    let want = Standing {
        state: JobState::Failed,
        attempts: 3,
        ready: at(7),
        error: Some("third".to_owned()),
        ..Standing::added(&new)
    };
    reads(&*store, &new, want).await
}

async fn fail_again_changes_nothing(store: Arc<dyn Store>) -> Outcome {
    let claim = failed(&*store, 7).await?;
    same_jobs(&*store, async {
        Ok(store.fail(claim, "worse", at(9)).await?)
    })
    .await
}

async fn a_finished_claim_takes_no_fail_or_progress(store: Arc<dyn Store>) -> Outcome {
    let claim = started(&*store).await?;
    store.finish(claim, &[]).await?;
    same_jobs(&*store, async {
        lost(store.fail(claim, "broken", at(7)).await, "fail").await?;
        progress_is_lost(&*store, claim, 9).await
    })
    .await
}

async fn a_failed_claim_takes_no_finish_or_progress(store: Arc<dyn Store>) -> Outcome {
    let claim = failed(&*store, 7).await?;
    same_jobs(&*store, async {
        let finished = store.finish(claim, &[samples::job(2)]).await;
        lost(finished, "finish").await?;
        progress_is_lost(&*store, claim, 9).await
    })
    .await
}

/// Every method that takes a claim refuses this one and changes nothing.
async fn is_lost(store: &dyn Store, claim: Claim) -> Outcome {
    same_jobs(store, async {
        progress_is_lost(store, claim, 9000).await?;
        let finished = store.finish(claim, &[samples::job(8)]).await;
        lost(finished, "finish").await?;
        lost(store.fail(claim, "late", at(9)).await, "fail").await
    })
    .await
}

async fn a_claim_is_lost_once_the_job_is_taken_again(store: Arc<dyn Store>) -> Outcome {
    let expired = started(&*store).await?;
    let failed = taken(&*store, 100, 200).await?.claim;
    is_lost(&*store, expired).await?;
    store.fail(failed, "broken", at(100)).await?;
    let finished = taken(&*store, 100, 200).await?.claim;
    is_lost(&*store, failed).await?;
    store.finish(finished, &[]).await?;
    is_lost(&*store, failed).await
}

async fn a_claim_stays_lost_after_retry(store: Arc<dyn Store>) -> Outcome {
    let old = started(&*store).await?;
    let mut last = old;
    for now in [100, 200] {
        last = taken(&*store, now, now + 100).await?.claim;
    }
    store.fail(last, "broken", at(200)).await?;
    store.retry(&mine(), old.job).await?;
    let new = taken(&*store, 200, 300).await?.claim;
    equal(new.turn > last.turn, true, "the turn rose")?;
    is_lost(&*store, old).await?;
    is_lost(&*store, last).await
}

/// Lets a `take` that wants no work apply the times that ended by `now`.
async fn time_passes(store: &dyn Store, now: i64) -> Outcome {
    let idle = Wanted {
        events: false,
        kinds: Vec::new(),
    };
    let taken = store.take(&idle, at(now), at(now)).await?;
    equal(taken.map(|taken| taken.job), None, "an idle take")
}

async fn a_claim_is_lost_once_a_take_applied_its_end(store: Arc<dyn Store>) -> Outcome {
    let failed = started(&*store).await?;
    store.fail(failed, "broken", at(0)).await?;
    let second = taken(&*store, 0, 100).await?.claim;
    time_passes(&*store, 100).await?;
    let job = job_of(&*store, second.job).await?;
    let want = (JobState::Queued, Some("broken".to_owned()));
    equal((job.state, job.error), want, "the job keeps its error")?;
    is_lost(&*store, second).await?;
    let third = taken(&*store, 100, 200).await?.claim;
    time_passes(&*store, 200).await?;
    is_lost(&*store, third).await?;
    store.retry(&mine(), third.job).await?;
    is_lost(&*store, third).await
}

async fn a_claim_on_no_job_is_lost(store: Arc<dyn Store>) -> Outcome {
    let claim = Claim {
        job: samples::id(1),
        turn: 1,
    };
    is_lost(&*store, claim).await
}

async fn cancel_ends_a_waiting_job_and_frees_its_key(store: Arc<dyn Store>) -> Outcome {
    let job = added(&*store).await?;
    store.cancel(&mine(), job.id).await?;
    let done = Standing {
        state: JobState::Done,
        ..Standing::added(&job)
    };
    reads(&*store, &job, done).await?;
    let again = keyed(2, 1);
    let taken = add(&*store, std::slice::from_ref(&again)).await?;
    equal(taken, vec![again.id], "added with the freed key")
}

async fn a_claim_is_lost_once_the_job_is_cancelled(store: Arc<dyn Store>) -> Outcome {
    let claim = started(&*store).await?;
    store.cancel(&mine(), claim.job).await?;
    progress_is_lost(&*store, claim, 500).await?;
    lost(store.finish(claim, &[]).await, "finish").await?;
    lost(store.fail(claim, "late", at(9)).await, "fail").await
}

async fn cancel_leaves_an_ended_job_as_it_is(store: Arc<dyn Store>) -> Outcome {
    let claim = started(&*store).await?;
    store.finish(claim, &[]).await?;
    equal(store.cancel(&mine(), claim.job).await, Ok(()), "cancel")?;
    Ok(store.finish(claim, &[]).await?)
}

async fn cancel_of_a_job_of_somebody_else_is_not_found(store: Arc<dyn Store>) -> Outcome {
    let job = added(&*store).await?;
    let theirs = store.cancel(&other(), job.id).await;
    refused(theirs, &StoreError::NotFound, "cancel")?;
    reads(&*store, &job, Standing::added(&job)).await
}
