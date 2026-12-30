use std::sync::Arc;

use contract::{BookId, Mark, Memory, PageIndex, Scope};
use gateway_store::{
    Answer, Book, FilmedPage, Job, NewJob, PageReading, Question, Store, StoreError, Video,
};

use super::case::{Outcome, Running, at, equal, memory};
use crate::samples;

pub(super) async fn beside_a_bystander(
    run: fn(Arc<dyn Store>) -> Running,
    store: Arc<dyn Store>,
) -> Outcome {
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
