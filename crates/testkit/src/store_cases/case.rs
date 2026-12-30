use std::fmt;
use std::sync::Arc;

use contract::{Memory, Scope, Timestamp};
use gateway_store::{Job, JobState, NewJob, Store, StoreError};
use testkit_shared::{FailedCases, check_each};
pub(super) use testkit_shared::{Outcome, Why, cases, equal, mine};

use super::bystander::beside_a_bystander;
use super::{
    answers, attempts, claims, files, jobs, labels, library, marks, places, removal, rounds,
    sections, sources, stale, study, videos,
};
use crate::samples;

pub(super) type Running = testkit_shared::Running;

/// One behaviour every store must have, named for what must hold.
pub(super) type Case = testkit_shared::Case<Arc<dyn Store>>;

fn all() -> Vec<Case> {
    [
        library::cases,
        labels::cases,
        study::cases,
        places::cases,
        rounds::cases,
        sections::cases,
        sources::cases,
        videos::cases,
        marks::cases,
        removal::cases,
        answers::cases,
        jobs::cases,
        attempts::cases,
        claims::cases,
        stale::cases,
        files::cases,
    ]
    .into_iter()
    .flat_map(|cases| cases())
    .collect()
}

/// Runs every case on a fresh store from `open`, next to a bystander whose
/// data must stay as it was. Says which cases failed and why, all of them.
pub async fn check_store(open: impl AsyncFnMut() -> Arc<dyn Store>) -> Result<(), FailedCases> {
    let start = |run, store| Box::pin(beside_a_bystander(run, store));
    check_each(all(), open, start).await
}

pub(super) fn other() -> Scope {
    samples::scope(2)
}

pub(super) const fn at(millis: i64) -> Timestamp {
    Timestamp::from_millis(millis)
}

/// A memory whose question is due at `due`.
pub(super) fn memory(due: i64) -> Result<Memory, Why> {
    Ok(Memory::new(1.5, 5.0, at(due))?)
}

pub(super) fn refused<T: fmt::Debug>(
    got: Result<T, StoreError>,
    want: &StoreError,
    what: &str,
) -> Outcome {
    match got {
        Err(error) if error == *want => Ok(()),
        got => Err(Why(format!("{what}: expected {want:?}, got {got:?}"))),
    }
}

/// What a store keeps about a job, beside what its caller gave.
#[derive(Debug, PartialEq)]
pub(super) struct Standing {
    pub(super) ready: Timestamp,
    pub(super) state: JobState,
    pub(super) attempts: u32,
    pub(super) progress: Option<String>,
    pub(super) error: Option<String>,
}

impl Standing {
    /// How a job stands right after it was added.
    pub(super) fn added(new: &NewJob) -> Self {
        Self {
            ready: new.ready,
            state: JobState::Queued,
            attempts: 0,
            progress: None,
            error: None,
        }
    }
}

/// Checks every field of a job: whose it is, what was given, how it stands.
pub(super) fn stands(job: Job, scope: Scope, new: &NewJob, want: Standing) -> Outcome {
    let Job {
        id,
        scope: owner,
        key,
        work,
        ready,
        state,
        attempts,
        progress,
        error,
    } = job;
    let given = (new.id, scope, new.key.clone(), new.work.clone());
    equal((id, owner, key, work), given, "the job")?;
    let got = Standing {
        ready,
        state,
        attempts,
        progress,
        error,
    };
    equal(got, want, "how the job stands")
}
