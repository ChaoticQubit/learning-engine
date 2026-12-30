use std::collections::BTreeMap;

use async_trait::async_trait;
use contract::{JobId, Scope, Timestamp};
use gateway_store::{
    Claim, Job, JobState, JobStore, NewJob, OUT_OF_TIME, StoreError, Taken, Wanted, Work,
};
use rusqlite::{Connection, Row, params};

use crate::SqliteStore;
use crate::open::{READ, WRITE};
use crate::record::{
    all, blob, column, damaged, exists, id, json, known, name, named, of_learner, one, owner,
    parsed, require, run,
};

const ATTEMPTS: u32 = 3;
const FINISHED: &str = "finished";
const FAILED: &str = "failed";

/// Applies the end of the time of every running job.
pub const EXPIRE: &str = "UPDATE jobs SET
    ended = 'out-of-time',
    state = CASE WHEN attempts < ?2 THEN 'queued' ELSE 'failed' END,
    error = CASE WHEN attempts < ?2 THEN error ELSE ?3 END
    WHERE state = 'running' AND until <= ?1";

/// The first ready job whose kind is wanted, where an event has no kind.
pub const TAKE_NEXT: &str = "SELECT id FROM jobs
    WHERE state = 'queued' AND ready <= ?1
    AND kind IN (SELECT value FROM json_each(?2))
    ORDER BY ready, id LIMIT 1";

/// Whether a key of a learner is queued or running.
pub const KEY_BUSY: &str = "SELECT 1 FROM jobs
    WHERE tenant = ?1 AND learner = ?2 AND key = ?3
    AND state IN ('queued', 'running')";

#[async_trait]
impl JobStore for SqliteStore {
    async fn add_jobs(&self, scope: &Scope, jobs: &[NewJob]) -> Result<Vec<JobId>, StoreError> {
        self.step(WRITE, |connection| add_jobs(connection, scope, jobs))
    }

    async fn take(
        &self,
        wanted: &Wanted,
        now: Timestamp,
        until: Timestamp,
    ) -> Result<Option<Taken>, StoreError> {
        self.step(WRITE, |connection| {
            expire(connection, now.as_millis())?;
            take(connection, wanted, now, until)
        })
    }

    async fn release_claims(&self) -> Result<(), StoreError> {
        self.step(WRITE, |connection| expire(connection, i64::MAX))
    }

    async fn save_progress(
        &self,
        claim: Claim,
        progress: &str,
        until: Timestamp,
    ) -> Result<(), StoreError> {
        let sql = "UPDATE jobs SET progress = ?3, until = ?4
                   WHERE id = ?1 AND turn = ?2 AND ended IS NULL";
        let values = params![blob(claim.job), claim.turn, progress, until.as_millis()];
        let changed = self.step(WRITE, |connection| run(connection, sql, values))?;
        require(changed > 0, StoreError::ClaimLost)
    }

    async fn finish(&self, claim: Claim, follow_ups: &[NewJob]) -> Result<(), StoreError> {
        self.step(WRITE, |connection| {
            if !ends(connection, claim, FINISHED)? {
                return Ok(());
            }
            let scope = close(connection, claim)?;
            add_jobs(connection, &scope, follow_ups).map(drop)
        })
    }

    async fn fail(
        &self,
        claim: Claim,
        message: &str,
        retry_at: Timestamp,
    ) -> Result<(), StoreError> {
        let sql = "UPDATE jobs SET ended = ?3, error = ?4, ready = ?5,
                   state = CASE WHEN attempts < ?6 THEN 'queued' ELSE 'failed' END
                   WHERE id = ?1 AND turn = ?2";
        let retry_at = retry_at.as_millis();
        let values = params![
            blob(claim.job),
            claim.turn,
            FAILED,
            message,
            retry_at,
            ATTEMPTS
        ];
        self.step(WRITE, |connection| {
            if ends(connection, claim, FAILED)? {
                run(connection, sql, values)?;
            }
            Ok(())
        })
    }

    async fn retry(&self, scope: &Scope, id: JobId) -> Result<(), StoreError> {
        self.step(WRITE, |connection| retry(connection, scope, id))
    }

    async fn jobs(&self, scope: &Scope) -> Result<Vec<Job>, StoreError> {
        let sql = "SELECT * FROM jobs WHERE tenant = ?1 AND learner = ?2 ORDER BY ready, id";
        self.step(READ, |connection| {
            all(connection, sql, owner(scope), job_from)
        })
    }
}

/// Applies the end of every claim that lasts until `now` or less.
fn expire(connection: &Connection, now: i64) -> Result<(), StoreError> {
    let values = params![now, ATTEMPTS, OUT_OF_TIME];
    run(connection, EXPIRE, values).map(drop)
}

/// The one way a job is added, also for `announce` and `follow_ups`.
pub(crate) fn add_jobs(
    connection: &Connection,
    scope: &Scope,
    jobs: &[NewJob],
) -> Result<Vec<JobId>, StoreError> {
    one_content_for_each_id(jobs)?;
    let mut added = Vec::new();
    for new in jobs {
        let (tenant, learner) = owner(scope);
        if already_added(connection, scope, new)?
            || exists(connection, KEY_BUSY, params![tenant, learner, new.key])?
        {
            continue;
        }
        insert(connection, scope, new)?;
        added.push(new.id);
    }
    Ok(added)
}

fn one_content_for_each_id(jobs: &[NewJob]) -> Result<(), StoreError> {
    let mut contents = BTreeMap::new();
    let agree = jobs.iter().all(|new| {
        let content = (&new.key, &new.work);
        *contents.entry(new.id).or_insert(content) == content
    });
    require(agree, StoreError::Duplicate)
}

fn already_added(connection: &Connection, scope: &Scope, new: &NewJob) -> Result<bool, StoreError> {
    let taken = "SELECT 1 FROM jobs WHERE id = ?1";
    known(connection, taken, blob(new.id), || {
        let old = find(connection, scope, new.id)?;
        Ok(old.is_some_and(|old| old.key == new.key && old.work == new.work))
    })
}

fn insert(connection: &Connection, scope: &Scope, new: &NewJob) -> Result<(), StoreError> {
    let sql = "INSERT INTO jobs
               (id, tenant, learner, key, kind, work, ready, state, attempts, turn, until)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, 0, ?7)";
    let (tenant, learner) = owner(scope);
    let kind = match &new.work {
        Work::Event(_) => "",
        Work::Task { kind, .. } => kind.as_str(),
    };
    let values = params![
        blob(new.id),
        tenant,
        learner,
        new.key,
        kind,
        json(&new.work)?,
        new.ready.as_millis(),
        name(&JobState::Queued)?,
    ];
    run(connection, sql, values).map(drop)
}

fn find(connection: &Connection, scope: &Scope, job: JobId) -> Result<Option<Job>, StoreError> {
    let sql = "SELECT * FROM jobs WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
    of_learner(connection, sql, scope, blob(job), job_from)
}

fn take(
    connection: &Connection,
    wanted: &Wanted,
    now: Timestamp,
    until: Timestamp,
) -> Result<Option<Taken>, StoreError> {
    let events = wanted.events.then_some("");
    let tasks = wanted.kinds.iter().map(|kind| kind.as_str());
    let kinds = json(&events.into_iter().chain(tasks).collect::<Vec<_>>())?;
    let next = || {
        let values = params![now.as_millis(), kinds];
        one(connection, TAKE_NEXT, values, |row| {
            column::<Vec<u8>>(row, "id")
        })
    };
    while let Some(job) = next()? {
        match start(connection, &job, until) {
            Err(StoreError::Corrupt(why)) => set_aside(connection, &job, &why)?,
            taken => return taken,
        }
    }
    Ok(None)
}

/// Makes a job that does not parse `Failed`, so it cannot stop the others.
fn set_aside(connection: &Connection, job: &[u8], why: &str) -> Result<(), StoreError> {
    let sql = "UPDATE jobs SET state = 'failed', ended = 'damaged', error = ?2
               WHERE id = ?1";
    let changed = run(connection, sql, params![job, why])?;
    require(changed > 0, damaged("the queue of jobs"))
}

fn start(
    connection: &Connection,
    job: &[u8],
    until: Timestamp,
) -> Result<Option<Taken>, StoreError> {
    let sql = "UPDATE jobs SET state = 'running', attempts = attempts + 1,
               turn = turn + 1, until = ?2, ended = NULL WHERE id = ?1
               RETURNING *";
    one(connection, sql, params![job, until.as_millis()], taken_from)
}

/// Whether this call is the first to end the claim so. `false` when it already
/// ended so, and `ClaimLost` when it is old or ended otherwise.
fn ends(connection: &Connection, claim: Claim, ending: &str) -> Result<bool, StoreError> {
    let sql = "SELECT ended FROM jobs WHERE id = ?1 AND turn = ?2";
    let values = params![blob(claim.job), claim.turn];
    let ended: Option<Option<String>> = one(connection, sql, values, |row| column(row, "ended"))?;
    match ended {
        Some(None) => Ok(true),
        Some(Some(earlier)) if earlier == ending => Ok(false),
        _ => Err(StoreError::ClaimLost),
    }
}

/// Makes the job of a claim done and says whose it is.
fn close(connection: &Connection, claim: Claim) -> Result<Scope, StoreError> {
    let sql = "UPDATE jobs SET state = 'done', error = NULL, ended = ?3
               WHERE id = ?1 AND turn = ?2 RETURNING tenant, learner";
    let values = params![blob(claim.job), claim.turn, FINISHED];
    let scope = one(connection, sql, values, |row| {
        Ok(Scope {
            tenant: id(row, "tenant")?,
            learner: id(row, "learner")?,
        })
    })?;
    scope.ok_or(StoreError::ClaimLost)
}

fn retry(connection: &Connection, scope: &Scope, job: JobId) -> Result<(), StoreError> {
    let old = find(connection, scope, job)?.ok_or(StoreError::NotFound)?;
    let (tenant, learner) = owner(scope);
    if old.state != JobState::Failed
        || exists(connection, KEY_BUSY, params![tenant, learner, old.key])?
    {
        return Ok(());
    }
    let sql = "UPDATE jobs SET state = 'queued', attempts = 0
               WHERE tenant = ?1 AND learner = ?2 AND id = ?3";
    run(connection, sql, params![tenant, learner, blob(job)]).map(drop)
}

fn job_from(row: &Row<'_>) -> Result<Job, StoreError> {
    Ok(Job {
        id: id(row, "id")?,
        scope: Scope {
            tenant: id(row, "tenant")?,
            learner: id(row, "learner")?,
        },
        key: column(row, "key")?,
        work: parsed(row, "work")?,
        ready: Timestamp::from_millis(column(row, "ready")?),
        state: named(row, "state")?,
        attempts: column(row, "attempts")?,
        progress: column(row, "progress")?,
        error: column(row, "error")?,
    })
}

fn taken_from(row: &Row<'_>) -> Result<Taken, StoreError> {
    let job = job_from(row)?;
    let claim = Claim {
        job: job.id,
        turn: column(row, "turn")?,
    };
    Ok(Taken { job, claim })
}
