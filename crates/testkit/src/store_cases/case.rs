use std::fmt;
use std::sync::Arc;

use contract::{BookId, Mark, Memory, PageIndex, Scope, Timestamp};
use gateway_store::{
    Answer, Book, FilmedPage, Job, JobState, NewJob, PageReading, Question, Store, StoreError,
    Video,
};
use testkit_shared::{FailedCases, check_each};
pub(super) use testkit_shared::{Outcome, Why, cases, equal, mine};

use super::{
    answers, attempts, claims, files, jobs, labels, library, marks, places, removal, rounds,
    sections, study, videos,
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
        videos::cases,
        marks::cases,
        removal::cases,
        answers::cases,
        jobs::cases,
        attempts::cases,
        claims::cases,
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
    settle_marks(store, &scope, book.id).await?;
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

async fn settle_marks(store: &dyn Store, scope: &Scope, book: BookId) -> Outcome {
    let video = samples::video(905, book);
    store.add_video(scope, &video, &[]).await?;
    let reading = PageReading::Read {
        page: PageIndex::new(0),
        marks: samples::mark(906, &[(0, 6)]).into_iter().collect(),
        few_frames: false,
    };
    let page = FilmedPage::new(0, reading)?;
    store.keep_page(scope, video.id, &page).await?;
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
    videos: Vec<Video>,
    marks: Vec<Mark>,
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
            videos: store.videos(&scope, samples::book(901).id).await?,
            marks: store.marks(&scope, samples::book(901).id).await?,
        })
    }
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
