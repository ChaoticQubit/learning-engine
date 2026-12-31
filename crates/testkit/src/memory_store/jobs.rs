use async_trait::async_trait;
use contract::{JobId, Scope, Timestamp};
use gateway_store::{
    Claim, Job, JobState, JobStore, NewJob, OUT_OF_TIME, StoreError, Taken, Wanted, Work,
};

use super::MemoryStore;
use super::store::{State, find, known, owned};

const ATTEMPTS: u32 = 3;

/// A saved job, and what a store keeps about the latest take of it.
#[derive(Clone, Debug)]
pub(super) struct Held {
    job: Job,
    turn: u32,
    until: Timestamp,
    ended: Option<Ending>,
}

/// How the latest claim ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ending {
    Finished,
    Failed,
    OutOfTime,
}

#[async_trait]
impl JobStore for MemoryStore {
    async fn add_jobs(&self, scope: &Scope, jobs: &[NewJob]) -> Result<Vec<JobId>, StoreError> {
        self.step(|state| add_jobs(state, scope, jobs))
    }

    async fn take(
        &self,
        wanted: &Wanted,
        now: Timestamp,
        until: Timestamp,
    ) -> Result<Option<Taken>, StoreError> {
        self.step(|state| {
            expire(state, now);
            Ok(take(state, wanted, now, until))
        })
    }

    async fn release_claims(&self) -> Result<(), StoreError> {
        self.step(|state| {
            expire(state, Timestamp::from_millis(i64::MAX));
            Ok(())
        })
    }

    async fn save_progress(
        &self,
        claim: Claim,
        progress: &str,
        until: Timestamp,
    ) -> Result<(), StoreError> {
        self.step(|state| {
            let held = claimed(state, claim)?;
            if held.ended.is_some() {
                return Err(StoreError::ClaimLost);
            }
            if held.job.progress.as_deref() != Some(progress) {
                held.job.attempts = 1;
            }
            held.job.progress = Some(progress.to_owned());
            held.until = until;
            Ok(())
        })
    }

    async fn finish(&self, claim: Claim, follow_ups: &[NewJob]) -> Result<(), StoreError> {
        self.step(|state| finish(state, claim, follow_ups))
    }

    async fn fail(
        &self,
        claim: Claim,
        message: &str,
        retry_at: Timestamp,
    ) -> Result<(), StoreError> {
        self.step(|state| {
            let held = claimed(state, claim)?;
            if held.ends(Ending::Failed)? {
                held.job.error = Some(message.to_owned());
                held.job.ready = retry_at;
                held.job.state = after_failure(held.job.attempts);
            }
            Ok(())
        })
    }

    async fn retry(&self, scope: &Scope, id: JobId) -> Result<(), StoreError> {
        self.step(|state| retry(state, scope, id))
    }

    async fn cancel(&self, scope: &Scope, id: JobId) -> Result<(), StoreError> {
        self.step(|state| cancel(state, scope, id))
    }

    async fn jobs(&self, scope: &Scope) -> Result<Vec<Job>, StoreError> {
        self.step(|state| {
            let mut jobs: Vec<Job> = owned(&state.jobs, scope)
                .map(|held| held.job.clone())
                .collect();
            jobs.sort_by_key(|job| (job.ready, job.id));
            Ok(jobs)
        })
    }
}

impl Held {
    fn new(scope: Scope, new: &NewJob) -> Self {
        let job = Job {
            id: new.id,
            scope,
            key: new.key.clone(),
            work: new.work.clone(),
            ready: new.ready,
            state: JobState::Queued,
            attempts: 0,
            progress: None,
            error: None,
        };
        Self {
            job,
            turn: 0,
            until: new.ready,
            ended: None,
        }
    }

    /// Ends the claim in this way. `false` when it already ended so, and
    /// `ClaimLost` when it ended the other way.
    fn ends(&mut self, ending: Ending) -> Result<bool, StoreError> {
        match self.ended {
            None => {
                self.ended = Some(ending);
                Ok(true)
            }
            Some(earlier) if earlier == ending => Ok(false),
            Some(_) => Err(StoreError::ClaimLost),
        }
    }
}

/// The one way a job is added, also for `announce` and `follow_ups`.
pub(super) fn add_jobs(
    state: &mut State,
    scope: &Scope,
    jobs: &[NewJob],
) -> Result<Vec<JobId>, StoreError> {
    refuse_two_contents(jobs)?;
    let mut added = Vec::new();
    for new in jobs {
        let same = |held: &Held| held.job.key == new.key && held.job.work == new.work;
        if known(&state.jobs, scope, &new.id, same)? || busy(state, scope, &new.key) {
            continue;
        }
        state.jobs.insert(new.id, (*scope, Held::new(*scope, new)));
        added.push(new.id);
    }
    Ok(added)
}

fn refuse_two_contents(jobs: &[NewJob]) -> Result<(), StoreError> {
    let differs = |(index, new): (usize, &NewJob)| {
        jobs.iter()
            .take(index)
            .any(|old| old.id == new.id && (&old.key, &old.work) != (&new.key, &new.work))
    };
    if jobs.iter().enumerate().any(differs) {
        return Err(StoreError::Duplicate);
    }
    Ok(())
}

fn busy(state: &State, scope: &Scope, key: &str) -> bool {
    owned(&state.jobs, scope).any(|held| {
        held.job.key == key && matches!(held.job.state, JobState::Queued | JobState::Running)
    })
}

fn after_failure(attempts: u32) -> JobState {
    if attempts < ATTEMPTS {
        JobState::Queued
    } else {
        JobState::Failed
    }
}

fn expire(state: &mut State, now: Timestamp) {
    let expired = state
        .jobs
        .values_mut()
        .map(|(_, held)| held)
        .filter(|held| held.job.state == JobState::Running && held.until <= now);
    for held in expired {
        held.ended = Some(Ending::OutOfTime);
        held.job.state = after_failure(held.job.attempts);
        if held.job.state == JobState::Failed {
            held.job.error = Some(OUT_OF_TIME.to_owned());
        }
    }
}

fn take(state: &mut State, wanted: &Wanted, now: Timestamp, until: Timestamp) -> Option<Taken> {
    let held = state
        .jobs
        .values_mut()
        .map(|(_, held)| held)
        .filter(|held| held.job.state == JobState::Queued && held.job.ready <= now)
        .filter(|held| wants(wanted, &held.job.work))
        .min_by_key(|held| (held.job.ready, held.job.id))?;
    held.job.state = JobState::Running;
    held.job.attempts += 1;
    held.turn += 1;
    held.until = until;
    held.ended = None;
    let claim = Claim {
        job: held.job.id,
        turn: held.turn,
    };
    Some(Taken {
        job: held.job.clone(),
        claim,
    })
}

fn wants(wanted: &Wanted, work: &Work) -> bool {
    match work {
        Work::Event(_) => wanted.events,
        Work::Task { kind, .. } => wanted.kinds.contains(kind),
    }
}

/// The job of the latest claim on it. An older claim is lost.
fn claimed(state: &mut State, claim: Claim) -> Result<&mut Held, StoreError> {
    state
        .jobs
        .get_mut(&claim.job)
        .map(|(_, held)| held)
        .filter(|held| held.turn == claim.turn)
        .ok_or(StoreError::ClaimLost)
}

fn finish(state: &mut State, claim: Claim, follow_ups: &[NewJob]) -> Result<(), StoreError> {
    let held = claimed(state, claim)?;
    if !held.ends(Ending::Finished)? {
        return Ok(());
    }
    held.job.state = JobState::Done;
    held.job.error = None;
    let scope = held.job.scope;
    add_jobs(state, &scope, follow_ups).map(drop)
}

fn retry(state: &mut State, scope: &Scope, id: JobId) -> Result<(), StoreError> {
    let held = find(&state.jobs, scope, &id).ok_or(StoreError::NotFound)?;
    if held.job.state != JobState::Failed || busy(state, scope, &held.job.key) {
        return Ok(());
    }
    if let Some((_, held)) = state.jobs.get_mut(&id) {
        held.job.state = JobState::Queued;
        held.job.attempts = 0;
    }
    Ok(())
}

fn cancel(state: &mut State, scope: &Scope, id: JobId) -> Result<(), StoreError> {
    find(&state.jobs, scope, &id).ok_or(StoreError::NotFound)?;
    let open = [JobState::Queued, JobState::Running];
    if let Some((_, held)) = state.jobs.get_mut(&id)
        && open.contains(&held.job.state)
    {
        held.job.state = JobState::Done;
        held.turn += 1;
        held.ended = None;
    }
    Ok(())
}
