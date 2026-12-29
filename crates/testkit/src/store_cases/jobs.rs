use std::sync::Arc;

use contract::{JobId, Scope};
use gateway_store::{Job, JobState, NewJob, Store, StoreError, Work};

use super::attempts::{fail_three_times, started, taken};
use super::case::{Case, Outcome, Standing, Why, at, cases, equal, mine, other, refused, stands};
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        an_added_job_reads_as_queued,
        adding_a_known_job_again_changes_nothing,
        a_job_id_with_other_content_is_a_duplicate,
        add_jobs_saves_all_or_nothing,
        two_contents_for_one_id_in_one_call_are_a_duplicate,
        a_queued_or_running_key_is_skipped,
        a_done_or_failed_key_is_free,
        the_first_of_two_jobs_in_one_call_wins,
        the_id_counts_before_the_key,
        added_ids_come_back_as_given,
        announced_jobs_follow_the_job_rules,
        keys_are_unique_for_one_learner_only,
        another_learners_job_id_cannot_be_used,
        jobs_lists_every_state_by_ready_then_id,
    ]
}

/// Adds job 1 for my learner.
pub(super) async fn added(store: &dyn Store) -> Result<NewJob, StoreError> {
    let new = samples::job(1);
    add(store, std::slice::from_ref(&new)).await?;
    Ok(new)
}

/// Job `number`, ready at `ready`.
pub(super) fn ready_at(number: u128, ready: i64) -> NewJob {
    NewJob {
        ready: at(ready),
        ..samples::job(number)
    }
}

/// Checks that the learner has these jobs and no other, in this order.
pub(super) async fn lists(
    store: &dyn Store,
    scope: Scope,
    want: Vec<(&NewJob, Standing)>,
) -> Outcome {
    let jobs = store.jobs(&scope).await?;
    equal(jobs.len(), want.len(), "the number of jobs")?;
    for (job, (new, standing)) in jobs.into_iter().zip(want) {
        stands(job, scope, new, standing)?;
    }
    Ok(())
}

/// Checks that my only job is this one, as it was added.
async fn only_queued(store: &dyn Store, new: &NewJob) -> Outcome {
    lists(store, mine(), vec![(new, Standing::added(new))]).await
}

/// Checks that my jobs read the same after `call` as before it.
pub(super) async fn same_jobs(
    store: &dyn Store,
    call: impl Future<Output = Outcome> + Send,
) -> Outcome {
    let before = store.jobs(&mine()).await?;
    call.await?;
    equal(store.jobs(&mine()).await?, before, "jobs")
}

pub(super) async fn job_of(store: &dyn Store, id: JobId) -> Result<Job, Why> {
    let jobs = store.jobs(&mine()).await?;
    jobs.into_iter()
        .find(|job| job.id == id)
        .ok_or_else(|| Why("the job is not listed".to_owned()))
}

pub(super) async fn add(store: &dyn Store, jobs: &[NewJob]) -> Result<Vec<JobId>, StoreError> {
    store.add_jobs(&mine(), jobs).await
}

pub(super) fn keyed(number: u128, key: u128) -> NewJob {
    NewJob {
        key: samples::job(key).key,
        ..samples::job(number)
    }
}

async fn listed(store: &dyn Store, scope: &Scope) -> Result<Vec<JobId>, StoreError> {
    let jobs = store.jobs(scope).await?;
    Ok(jobs.into_iter().map(|job| job.id).collect())
}

async fn an_added_job_reads_as_queued(store: Arc<dyn Store>) -> Outcome {
    let new = NewJob {
        work: Work::Task {
            kind: "sample".parse()?,
            input: "{\"a\":1}".to_owned(),
        },
        ready: at(5),
        ..samples::job(1)
    };
    let ids = add(&*store, std::slice::from_ref(&new)).await?;
    equal(ids, vec![new.id], "added")?;
    only_queued(&*store, &new).await
}

async fn adding_a_known_job_again_changes_nothing(store: Arc<dyn Store>) -> Outcome {
    let first = added(&*store).await?;
    let later = NewJob {
        ready: at(50),
        ..first.clone()
    };
    equal(add(&*store, &[later]).await?, Vec::new(), "added")?;
    only_queued(&*store, &first).await
}

pub(super) fn other_contents(job: &NewJob) -> [NewJob; 2] {
    let rekeyed = NewJob {
        key: "other".to_owned(),
        ..job.clone()
    };
    let reworked = NewJob {
        work: samples::job(9).work,
        ..job.clone()
    };
    [rekeyed, reworked]
}

async fn a_job_id_with_other_content_is_a_duplicate(store: Arc<dyn Store>) -> Outcome {
    let first = added(&*store).await?;
    for changed in other_contents(&first) {
        let added = add(&*store, &[changed]).await;
        refused(added, &StoreError::Duplicate, "other content")?;
        only_queued(&*store, &first).await?;
    }
    Ok(())
}

async fn add_jobs_saves_all_or_nothing(store: Arc<dyn Store>) -> Outcome {
    let first = added(&*store).await?;
    let [changed, _] = other_contents(&first);
    let added = add(&*store, &[samples::job(2), changed]).await;
    refused(added, &StoreError::Duplicate, "the last one")?;
    equal(listed(&*store, &mine()).await?, vec![first.id], "jobs")
}

async fn two_contents_for_one_id_in_one_call_are_a_duplicate(store: Arc<dyn Store>) -> Outcome {
    let [changed, _] = other_contents(&samples::job(1));
    let added = add(&*store, &[samples::job(1), changed]).await;
    refused(added, &StoreError::Duplicate, "two contents")?;
    equal(listed(&*store, &mine()).await?, Vec::new(), "jobs")?;
    let holder = keyed(9, 2);
    add(&*store, std::slice::from_ref(&holder)).await?;
    let [changed, _] = other_contents(&samples::job(2));
    let added = add(&*store, &[samples::job(2), changed]).await;
    refused(added, &StoreError::Duplicate, "the first was skipped")?;
    equal(listed(&*store, &mine()).await?, vec![holder.id], "jobs")
}

async fn a_queued_or_running_key_is_skipped(store: Arc<dyn Store>) -> Outcome {
    let first = added(&*store).await?;
    equal(add(&*store, &[keyed(2, 1)]).await?, Vec::new(), "queued")?;
    taken(&*store, 0, 100).await?;
    equal(add(&*store, &[keyed(3, 1)]).await?, Vec::new(), "running")?;
    equal(listed(&*store, &mine()).await?, vec![first.id], "jobs")
}

async fn a_done_or_failed_key_is_free(store: Arc<dyn Store>) -> Outcome {
    let claim = started(&*store).await?;
    store.finish(claim, &[]).await?;
    let second = keyed(2, 1);
    let added = add(&*store, std::slice::from_ref(&second)).await?;
    equal(added, vec![second.id], "after done")?;
    fail_three_times(&*store, 3).await?;
    let third = keyed(3, 1);
    let added = add(&*store, std::slice::from_ref(&third)).await?;
    equal(added, vec![third.id], "after failed")
}

async fn the_first_of_two_jobs_in_one_call_wins(store: Arc<dyn Store>) -> Outcome {
    let first = samples::job(1);
    let again = NewJob {
        ready: at(50),
        ..first.clone()
    };
    let batch = [first.clone(), again, keyed(2, 1)];
    equal(add(&*store, &batch).await?, vec![first.id], "added")?;
    only_queued(&*store, &first).await
}

async fn the_id_counts_before_the_key(store: Arc<dyn Store>) -> Outcome {
    let first = added(&*store).await?;
    let [_, reworked] = other_contents(&first);
    let added = add(&*store, &[reworked]).await;
    refused(added, &StoreError::Duplicate, "a busy key")?;
    let claim = taken(&*store, 0, 100).await?.claim;
    store.finish(claim, &[]).await?;
    equal(add(&*store, &[first]).await?, Vec::new(), "a free key")?;
    let jobs = store.jobs(&mine()).await?;
    equal(jobs.len(), 1, "jobs")?;
    equal(jobs[0].state, JobState::Done, "state")
}

async fn added_ids_come_back_as_given(store: Arc<dyn Store>) -> Outcome {
    let batch = [samples::job(3), samples::job(1), samples::job(2)];
    let want = batch.iter().map(|job| job.id).collect();
    equal(add(&*store, &batch).await?, want, "added")
}

async fn announced_jobs_follow_the_job_rules(store: Arc<dyn Store>) -> Outcome {
    let first = added(&*store).await?;
    let announce = [first.clone(), keyed(2, 1), samples::job(3), keyed(4, 3)];
    let questions = [samples::question(1)];
    store.add_questions(&mine(), &questions, &announce).await?;
    let want = vec![first.id, samples::job(3).id];
    equal(listed(&*store, &mine()).await?, want, "jobs")
}

async fn keys_are_unique_for_one_learner_only(store: Arc<dyn Store>) -> Outcome {
    add(&*store, &[samples::job(1)]).await?;
    let theirs = keyed(2, 1);
    let batch = std::slice::from_ref(&theirs);
    let added = store.add_jobs(&other(), batch).await?;
    equal(added, vec![theirs.id], "their job")?;
    let want = vec![(&theirs, Standing::added(&theirs))];
    lists(&*store, other(), want).await?;
    let mine_only = vec![samples::job(1).id];
    equal(listed(&*store, &mine()).await?, mine_only, "my jobs")
}

async fn another_learners_job_id_cannot_be_used(store: Arc<dyn Store>) -> Outcome {
    let first = added(&*store).await?;
    let batch = [samples::job(2), first.clone()];
    let added = store.add_jobs(&other(), &batch).await;
    refused(added, &StoreError::Duplicate, "add_jobs")?;
    let book = samples::book(5);
    let added = store.add_book(&other(), &book, &[], &batch).await;
    refused(added, &StoreError::Duplicate, "announce")?;
    equal(store.book(&other(), book.id).await?, None, "their book")?;
    equal(listed(&*store, &other()).await?, Vec::new(), "their jobs")?;
    store.add_jobs(&other(), &[samples::job(3)]).await?;
    let claim = taken(&*store, 0, 100).await?.claim;
    equal(claim.job, first.id, "my job comes first")?;
    let finished = store.finish(claim, &[samples::job(3)]).await;
    refused(finished, &StoreError::Duplicate, "follow_ups")?;
    store.finish(claim, &[]).await?;
    let jobs = store.jobs(&mine()).await?;
    equal(jobs.len(), 1, "my jobs")
}

async fn jobs_lists_every_state_by_ready_then_id(store: Arc<dyn Store>) -> Outcome {
    let batch = [
        ready_at(4, 3),
        ready_at(3, 2),
        ready_at(2, 2),
        ready_at(1, 1),
    ];
    add(&*store, &batch).await?;
    let done = taken(&*store, 3, 100).await?.claim;
    store.finish(done, &[]).await?;
    fail_three_times(&*store, 2).await?;
    taken(&*store, 3, 100).await?;
    let jobs = store.jobs(&mine()).await?;
    let states: Vec<_> = jobs.iter().map(|job| (job.id, job.state)).collect();
    let want = vec![
        (batch[3].id, JobState::Done),
        (batch[2].id, JobState::Failed),
        (batch[1].id, JobState::Running),
        (batch[0].id, JobState::Queued),
    ];
    equal(states, want, "jobs")
}
