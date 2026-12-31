use std::fmt;
use std::str::FromStr;

use async_trait::async_trait;
use contract::{EventKind, JobId, Scope, Timestamp};
use registry::{InvalidName, checked_name};
use serde::{Deserialize, Serialize};

use crate::StoreError;

/// The `error` of a job whose third attempt ran out of time. Every database
/// writes these words.
pub const OUT_OF_TIME: &str = "ran out of time three times";

/// The name of a kind of task, for example `write-questions`.
/// [`registry::checked_name`] says what it may hold.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct TaskKind(String);

impl TaskKind {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for TaskKind {
    type Err = InvalidName;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        checked_name(text).map(Self)
    }
}

impl TryFrom<String> for TaskKind {
    type Error = InvalidName;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<TaskKind> for String {
    fn from(kind: TaskKind) -> Self {
        kind.0
    }
}

impl fmt::Display for TaskKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What a job is to do. `input` is JSON text that a store never looks inside.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Work {
    Event(EventKind),
    Task { kind: TaskKind, input: String },
}

/// A job to add. `key` names the thing it works on, for one learner. Its content
/// is `key` and `work`, not `ready`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewJob {
    pub id: JobId,
    pub key: String,
    pub work: Work,
    pub ready: Timestamp,
}

impl NewJob {
    /// A job that does a task of one kind for one thing. Its key names both.
    pub fn task(
        id: JobId,
        kind: TaskKind,
        of: impl std::fmt::Display,
        input: String,
        ready: Timestamp,
    ) -> Self {
        let key = format!("{}:{of}", kind.as_str());
        let work = Work::Task { kind, input };
        Self {
            id,
            key,
            work,
            ready,
        }
    }
}

/// Where a job stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JobState {
    Queued,
    Running,
    Done,
    Failed,
}

/// A saved job. `progress` is JSON text that a store never looks inside, and
/// `error` says why the job last failed, until it succeeds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub id: JobId,
    pub scope: Scope,
    pub key: String,
    pub work: Work,
    pub ready: Timestamp,
    pub state: JobState,
    pub attempts: u32,
    pub progress: Option<String>,
    pub error: Option<String>,
}

/// What one runner can do. Other jobs wait and block nobody.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub events: bool,
    pub kinds: Vec<TaskKind>,
}

/// Proof of one `take`. It is lost once a later `take` applied the end of its
/// time, and when no such job exists. `turn` rises with every take of the job
/// and never goes back, not even after `retry`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Claim {
    pub job: JobId,
    pub turn: u32,
}

/// A job that was taken, and the claim on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    pub job: Job,
    pub claim: Claim,
}

/// `done` once `ending` a claim worked, and `lost` when the claim was no
/// longer held.
pub fn unless_lost<T>(ending: Result<(), StoreError>, done: T, lost: T) -> Result<T, StoreError> {
    match ending {
        Ok(()) => Ok(done),
        Err(StoreError::ClaimLost) => Ok(lost),
        Err(why) => Err(why),
    }
}

/// Work that survives a crash, safe to write again. A key is unique for one
/// learner, an id for everyone: another learner's id is `Duplicate` when a call
/// would create it, and unknown to any other call. Only `take` applies expired
/// times; until one does, such a job reads `Running` and its holder can finish.
#[async_trait]
pub trait JobStore: Send + Sync {
    /// All or nothing; returns each added id once, as given. The id counts
    /// first: a known one with this key and work is left alone, with others it
    /// is `Duplicate`, also within one call. Then a queued or running key is
    /// skipped, and the first of two jobs in the call wins. `announce` and
    /// `follow_ups` jobs are added by the same rules.
    async fn add_jobs(&self, scope: &Scope, jobs: &[NewJob]) -> Result<Vec<JobId>, StoreError>;

    /// First applies all expired times, whatever is `wanted`: a job whose `until`
    /// is `now` or before is `Queued` with its `error` kept, or after its third
    /// attempt `Failed` with [`OUT_OF_TIME`]. Then runs until `until` the first
    /// wanted job of anyone by `ready`, then id, ready at `now` or before; returns
    /// it as now saved, `Running` with this attempt counted.
    async fn take(
        &self,
        wanted: &Wanted,
        now: Timestamp,
        until: Timestamp,
    ) -> Result<Option<Taken>, StoreError>;

    /// Ends every claim as `take` ends one whose time ran out. Only a program
    /// that knows no other one works on this database may call it.
    async fn release_claims(&self) -> Result<(), StoreError>;

    /// Saves `progress` and moves the end of the job's time to `until`. A
    /// `progress` that differs from the saved one sets `attempts` back to 1, so
    /// that the three attempts of a job are three at one step.
    /// `ClaimLost` once the claim is lost, or `finish` or `fail` has ended it.
    async fn save_progress(
        &self,
        claim: Claim,
        progress: &str,
        until: Timestamp,
    ) -> Result<(), StoreError>;

    /// Ends the job, clears `error`, then adds `follow_ups` for its learner, in
    /// one step; its own key is free by then. `finish` again on this claim, with
    /// any arguments, changes nothing. `ClaimLost` after `fail` on it, and
    /// always once the claim is lost.
    async fn finish(&self, claim: Claim, follow_ups: &[NewJob]) -> Result<(), StoreError>;

    /// Always saves `message` as `error` and `retry_at` as `ready`. Queues the
    /// job, or after the third attempt makes it `Failed`. `fail` again on this claim,
    /// with any arguments, changes nothing. `ClaimLost` after `finish` on it,
    /// and always once the claim is lost.
    async fn fail(
        &self,
        claim: Claim,
        message: &str,
        retry_at: Timestamp,
    ) -> Result<(), StoreError>;

    /// Queues a `Failed` job with no attempts, keeping its `ready` and
    /// `progress`. A job in another state, or whose key is queued or running
    /// again, is left alone. `NotFound` for an id the learner does not have.
    async fn retry(&self, scope: &Scope, id: JobId) -> Result<(), StoreError>;

    /// Makes a queued or running job `Done`, so that its key is free and a claim
    /// on it is lost. An ended job is left alone. `NotFound` for an id the
    /// learner does not have.
    async fn cancel(&self, scope: &Scope, id: JobId) -> Result<(), StoreError>;

    /// Every job of the learner in any state, by `ready`, then id.
    async fn jobs(&self, scope: &Scope) -> Result<Vec<Job>, StoreError>;
}
