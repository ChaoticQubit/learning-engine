use std::sync::Arc;

use contract::JobId;
use gateway_store::{Claim, JobState, NewJob, OUT_OF_TIME, Store, StoreError, Taken, Wanted, Work};

use super::case::{Case, Outcome, Standing, Why, at, cases, equal, mine, other, refused, stands};
use super::jobs::{add, added, job_of, keyed, ready_at, same_jobs};
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        take_marks_the_job_running_and_counts_the_attempt,
        take_picks_from_all_learners_by_ready_then_id,
        a_job_is_ready_at_the_exact_moment,
        take_gives_only_wanted_work,
        a_running_job_is_not_taken_again,
        a_job_whose_time_is_up_is_taken_again,
        every_take_applies_expired_times_whatever_it_wants,
        until_a_take_an_expired_job_reads_running_and_can_finish,
        the_third_expired_time_fails_the_job,
        a_later_success_clears_the_error,
        retry_queues_a_failed_job_with_no_attempts,
        retry_leaves_a_job_that_has_not_failed_alone,
        retry_leaves_a_job_whose_key_is_in_use_again,
        retry_of_an_unknown_job_is_not_found,
    ]
}

pub(super) fn events() -> Wanted {
    Wanted {
        events: true,
        kinds: Vec::new(),
    }
}

/// Takes an event job, which must be there.
pub(super) async fn taken(store: &dyn Store, now: i64, until: i64) -> Result<Taken, Why> {
    let taken = store.take(&events(), at(now), at(until)).await?;
    taken.ok_or_else(|| Why(format!("no job to take at {now}")))
}

/// Adds job 1 and takes it until 100.
pub(super) async fn started(store: &dyn Store) -> Result<Claim, Why> {
    added(store).await?;
    Ok(taken(store, 0, 100).await?.claim)
}

/// Checks the whole of my job that was added as `new`.
pub(super) async fn reads(store: &dyn Store, new: &NewJob, want: Standing) -> Outcome {
    stands(job_of(store, new.id).await?, mine(), new, want)
}

/// How `new` stands, ready again at `ready`, once an attempt failed as "broken".
pub(super) fn broken(new: &NewJob, ready: i64) -> Standing {
    Standing {
        ready: at(ready),
        error: Some("broken".to_owned()),
        ..Standing::added(new)
    }
}

async fn nothing(store: &dyn Store, wanted: &Wanted, now: i64) -> Outcome {
    let taken = store.take(wanted, at(now), at(now + 100)).await?;
    equal(taken.map(|taken| taken.job), None, "take")
}

/// Takes the first ready job three times, and fails it each time until `retry_at`.
pub(super) async fn fail_three_times(store: &dyn Store, retry_at: i64) -> Outcome {
    for _ in 0..3 {
        let claim = taken(store, 3, 100).await?.claim;
        store.fail(claim, "broken", at(retry_at)).await?;
    }
    Ok(())
}

async fn take_marks_the_job_running_and_counts_the_attempt(store: Arc<dyn Store>) -> Outcome {
    let new = added(&*store).await?;
    let taken = taken(&*store, 0, 100).await?;
    let running = || Standing {
        state: JobState::Running,
        attempts: 1,
        ..Standing::added(&new)
    };
    equal(taken.claim.job, new.id, "claim")?;
    stands(taken.job, mine(), &new, running())?;
    reads(&*store, &new, running()).await
}

async fn take_picks_from_all_learners_by_ready_then_id(store: Arc<dyn Store>) -> Outcome {
    add(&*store, &[ready_at(3, 2), ready_at(1, 5)]).await?;
    store
        .add_jobs(&other(), &[ready_at(4, 1), ready_at(2, 2)])
        .await?;
    let mut order = Vec::new();
    for _ in 0..4 {
        let job = taken(&*store, 5, 100).await?.job;
        order.push((job.id, job.scope));
    }
    let want = [(4, other()), (2, other()), (3, mine()), (1, mine())];
    let want = want.map(|(number, scope)| (samples::id(number), scope));
    equal(order, want.to_vec(), "order")?;
    nothing(&*store, &events(), 5).await
}

async fn a_job_is_ready_at_the_exact_moment(store: Arc<dyn Store>) -> Outcome {
    let new = ready_at(1, 50);
    add(&*store, std::slice::from_ref(&new)).await?;
    nothing(&*store, &events(), 49).await?;
    let job = taken(&*store, 50, 100).await?.job;
    equal(job.id, new.id, "job")
}

fn task(number: u128, kind: &str) -> Result<NewJob, Why> {
    let work = Work::Task {
        kind: kind.parse()?,
        input: "{}".to_owned(),
    };
    Ok(NewJob {
        work,
        ..samples::job(number)
    })
}

async fn take_gives_only_wanted_work(store: Arc<dyn Store>) -> Outcome {
    let batch = [samples::job(1), task(2, "off")?, task(3, "on")?];
    add(&*store, &batch).await?;
    let mut wanted = Wanted {
        events: false,
        kinds: vec!["on".parse()?],
    };
    let first = store.take(&wanted, at(0), at(100)).await?;
    let first = first.map(|taken| taken.job.id);
    equal(first, Some(batch[2].id), "the wanted kind")?;
    nothing(&*store, &wanted, 0).await?;
    wanted.kinds.clear();
    nothing(&*store, &wanted, 0).await?;
    let event = taken(&*store, 0, 100).await?.job;
    equal(event.id, batch[0].id, "the event")?;
    nothing(&*store, &events(), 0).await
}

async fn a_running_job_is_not_taken_again(store: Arc<dyn Store>) -> Outcome {
    started(&*store).await?;
    nothing(&*store, &events(), 99).await
}

async fn a_job_whose_time_is_up_is_taken_again(store: Arc<dyn Store>) -> Outcome {
    added(&*store).await?;
    let first = taken(&*store, 0, 100).await?;
    let second = taken(&*store, 100, 200).await?;
    equal(second.job.id, first.job.id, "job")?;
    equal(second.job.attempts, 2, "attempts")?;
    equal(second.claim.turn > first.claim.turn, true, "the turn rose")
}

async fn every_take_applies_expired_times_whatever_it_wants(store: Arc<dyn Store>) -> Outcome {
    let new = added(&*store).await?;
    taken(&*store, 0, 100).await?;
    let idle = Wanted {
        events: false,
        kinds: Vec::new(),
    };
    nothing(&*store, &idle, 100).await?;
    let job = job_of(&*store, new.id).await?;
    equal((job.state, job.attempts), (JobState::Queued, 1), "job")
}

async fn until_a_take_an_expired_job_reads_running_and_can_finish(
    store: Arc<dyn Store>,
) -> Outcome {
    let new = added(&*store).await?;
    let claim = taken(&*store, 0, 1).await?.claim;
    add(&*store, &[keyed(2, 1)]).await?;
    let job = job_of(&*store, new.id).await?;
    equal(job.state, JobState::Running, "state")?;
    store.save_progress(claim, r#""late""#, at(2)).await?;
    store.finish(claim, &[]).await?;
    let job = job_of(&*store, new.id).await?;
    equal(job.state, JobState::Done, "state")
}

/// Lets the time of the first job run out three times.
async fn run_out(store: &dyn Store) -> Outcome {
    for now in [0, 100, 200] {
        taken(store, now, now + 100).await?;
    }
    nothing(store, &events(), 300).await
}

async fn the_third_expired_time_fails_the_job(store: Arc<dyn Store>) -> Outcome {
    let new = added(&*store).await?;
    run_out(&*store).await?;
    let want = Standing {
        state: JobState::Failed,
        attempts: 3,
        error: Some(OUT_OF_TIME.to_owned()),
        ..Standing::added(&new)
    };
    reads(&*store, &new, want).await
}

async fn a_later_success_clears_the_error(store: Arc<dyn Store>) -> Outcome {
    let new = added(&*store).await?;
    run_out(&*store).await?;
    store.retry(&mine(), new.id).await?;
    let claim = taken(&*store, 300, 400).await?.claim;
    store.finish(claim, &[]).await?;
    let job = job_of(&*store, new.id).await?;
    equal((job.state, job.error), (JobState::Done, None), "job")
}

async fn retry_queues_a_failed_job_with_no_attempts(store: Arc<dyn Store>) -> Outcome {
    let new = added(&*store).await?;
    let claim = taken(&*store, 0, 100).await?.claim;
    store.save_progress(claim, r#""half""#, at(100)).await?;
    for _ in 0..2 {
        let claim = taken(&*store, 100, 200).await?.claim;
        store.fail(claim, "broken", at(7)).await?;
    }
    store.retry(&mine(), new.id).await?;
    let want = Standing {
        progress: Some(r#""half""#.to_owned()),
        ..broken(&new, 7)
    };
    reads(&*store, &new, want).await
}

async fn retry_changes_nothing(store: &dyn Store, id: JobId) -> Outcome {
    same_jobs(store, async { Ok(store.retry(&mine(), id).await?) }).await
}

async fn retry_leaves_a_job_that_has_not_failed_alone(store: Arc<dyn Store>) -> Outcome {
    let new = added(&*store).await?;
    retry_changes_nothing(&*store, new.id).await?;
    let claim = taken(&*store, 0, 100).await?.claim;
    retry_changes_nothing(&*store, new.id).await?;
    store.finish(claim, &[]).await?;
    retry_changes_nothing(&*store, new.id).await
}

async fn retry_leaves_a_job_whose_key_is_in_use_again(store: Arc<dyn Store>) -> Outcome {
    let failed = added(&*store).await?;
    fail_three_times(&*store, 3).await?;
    add(&*store, &[keyed(2, 1)]).await?;
    retry_changes_nothing(&*store, failed.id).await?;
    taken(&*store, 0, 100).await?;
    retry_changes_nothing(&*store, failed.id).await
}

async fn retry_of_an_unknown_job_is_not_found(store: Arc<dyn Store>) -> Outcome {
    let new = samples::job(1);
    let retried = store.retry(&mine(), new.id).await;
    refused(retried, &StoreError::NotFound, "no job")?;
    add(&*store, std::slice::from_ref(&new)).await?;
    fail_three_times(&*store, 3).await?;
    same_jobs(&*store, async {
        let retried = store.retry(&other(), new.id).await;
        refused(retried, &StoreError::NotFound, "their job")
    })
    .await
}
