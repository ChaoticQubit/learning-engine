use std::error::Error;
use std::fmt;
use std::future::{Future, poll_fn};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::Pin;
use std::sync::Arc;
use std::task::Poll;

use contract::{Memory, Scope, Timestamp};
use gateway_store::{Answer, Book, Job, JobState, NewJob, Question, Store, StoreError};

use super::{
    answers, attempts, claims, files, jobs, labels, library, places, rounds, sections, study,
};
use crate::samples;

/// One case that a store did not pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedCase {
    pub name: &'static str,
    pub why: String,
}

/// Every case that a store did not pass.
#[derive(Clone, PartialEq, Eq)]
pub struct FailedCases(pub Vec<FailedCase>);

impl fmt::Display for FailedCases {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{} store cases failed", self.0.len())?;
        self.0
            .iter()
            .try_for_each(|case| writeln!(f, "{}: {}", case.name, case.why))
    }
}

impl fmt::Debug for FailedCases {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Error for FailedCases {}

/// Why one case failed.
pub(super) struct Why(pub(super) String);

impl<E: Error> From<E> for Why {
    fn from(error: E) -> Self {
        Self(format!("unexpected error: {error}"))
    }
}

pub(super) type Outcome = Result<(), Why>;

type Running = Pin<Box<dyn Future<Output = Outcome> + Send>>;

/// One behaviour every store must have, named for what must hold.
pub(super) struct Case {
    name: &'static str,
    run: fn(Arc<dyn Store>) -> Running,
}

impl Case {
    pub(super) fn new(name: &'static str, run: fn(Arc<dyn Store>) -> Running) -> Self {
        Self { name, run }
    }
}

macro_rules! cases {
    ($($case:ident),+ $(,)?) => {
        vec![$($crate::store_cases::case::Case::new(
            stringify!($case),
            |store| Box::pin($case(store)),
        )),+]
    };
}
pub(super) use cases;

fn all() -> Vec<Case> {
    [
        library::cases(),
        labels::cases(),
        study::cases(),
        places::cases(),
        rounds::cases(),
        sections::cases(),
        answers::cases(),
        jobs::cases(),
        attempts::cases(),
        claims::cases(),
        files::cases(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Runs every case on a fresh store from `open`, next to a bystander whose
/// data must stay as it was. Says which cases failed and why, all of them.
pub async fn check_store(mut open: impl AsyncFnMut() -> Arc<dyn Store>) -> Result<(), FailedCases> {
    let mut failed = Vec::new();
    for case in all() {
        let store = open().await;
        let run = Box::pin(beside_a_bystander(case.run, store));
        if let Err(Why(why)) = caught(run).await {
            failed.push(FailedCase {
                name: case.name,
                why,
            });
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(FailedCases(failed))
    }
}

/// Turns a panic of the store into a failure of this one case.
async fn caught(mut run: Pin<Box<impl Future<Output = Outcome>>>) -> Outcome {
    poll_fn(|context| {
        catch_unwind(AssertUnwindSafe(|| run.as_mut().poll(context)))
            .unwrap_or_else(|_| Poll::Ready(Err(Why("the store panicked".to_owned()))))
    })
    .await
}

async fn beside_a_bystander(run: fn(Arc<dyn Store>) -> Running, store: Arc<dyn Store>) -> Outcome {
    settle(store.as_ref()).await?;
    let before = Belongings::read(store.as_ref()).await?;
    run(Arc::clone(&store)).await?;
    let after = Belongings::read(store.as_ref()).await?;
    equal(after, before, "the data of a learner who did nothing")
}

fn bystander() -> Scope {
    samples::scope(900)
}

/// Gives the bystander a record of each kind, with the hash of book 1 for its
/// book and file and the job key of job 1, which no other learner may be blocked by.
async fn settle(store: &dyn Store) -> Outcome {
    let scope = bystander();
    let book = Book {
        hash: samples::book(1).hash,
        ..samples::book(901)
    };
    let pages = [samples::page(0, "theirs")];
    store.add_book(&scope, &book, &pages, &[]).await?;
    let theirs = Arc::from(*b"theirs");
    store.put_file(&scope, &book.hash, theirs).await?;
    let question = samples::question(902);
    let answer = samples::answer(903, question.id);
    store.add_questions(&scope, &[question], &[]).await?;
    store
        .record_answer(&scope, &answer, Some(memory(0)?))
        .await?;
    let job = NewJob {
        key: samples::job(1).key,
        ready: at(i64::MAX),
        ..samples::job(904)
    };
    store.add_jobs(&scope, &[job]).await?;
    Ok(())
}

#[derive(Debug, PartialEq)]
struct Belongings {
    books: Vec<Book>,
    due: Vec<Question>,
    memory: Option<Memory>,
    answers: Vec<Answer>,
    jobs: Vec<Job>,
    file: Arc<[u8]>,
}

impl Belongings {
    async fn read(store: &dyn Store) -> Result<Self, StoreError> {
        let scope = bystander();
        let question = samples::question(902).id;
        Ok(Self {
            books: store.books(&scope).await?,
            due: store.due(&scope, at(0), 10).await?,
            memory: store.memory(&scope, question).await?,
            answers: store.answers(&scope, question).await?,
            jobs: store.jobs(&scope).await?,
            file: store.file(&scope, &samples::book(1).hash).await?,
        })
    }
}

pub(super) fn mine() -> Scope {
    samples::scope(1)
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

pub(super) fn equal<T: PartialEq + fmt::Debug>(got: T, want: T, what: &str) -> Outcome {
    if got == want {
        return Ok(());
    }
    Err(Why(format!("{what}: expected {want:?}, got {got:?}")))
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
