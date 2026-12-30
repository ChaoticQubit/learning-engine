use std::sync::Arc;

use contract::BookId;
use gateway_store::{Store, StoreError, Video};

use super::case::{Case, Outcome, cases, equal, mine, other, refused};
use crate::samples;

pub(super) fn cases() -> Vec<Case> {
    cases![
        a_video_is_saved_once_with_its_jobs,
        videos_are_listed_by_added_then_id,
        an_id_or_a_file_used_twice_is_refused,
        another_learners_video_is_unknown,
        a_video_of_an_unknown_book_is_refused,
        a_video_is_stopped_and_taken_up_with_its_job,
        a_video_that_is_unknown_is_not_stopped,
    ]
}

/// Gives my learner the book of `number`.
async fn shelved(store: &dyn Store, number: u64) -> Result<BookId, StoreError> {
    let book = samples::book(number);
    store.add_book(&mine(), &book, &[], &[]).await?;
    Ok(book.id)
}

async fn a_video_is_saved_once_with_its_jobs(store: Arc<dyn Store>) -> Outcome {
    let video = samples::video(1, shelved(&*store, 1).await?);
    let jobs = [samples::job(1)];
    store.add_video(&mine(), &video, &jobs).await?;
    store.add_video(&mine(), &video, &[samples::job(2)]).await?;
    equal(store.video(&mine(), video.id).await?, Some(video), "it")?;
    let saved = store.jobs(&mine()).await?;
    let saved: Vec<_> = saved.iter().map(|job| job.id).collect();
    equal(saved, vec![jobs[0].id], "the jobs")
}

async fn videos_are_listed_by_added_then_id(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store, 1).await?;
    let late = samples::video(3, book);
    let early = samples::video(1, book);
    let same_time = Video {
        added: early.added,
        ..samples::video(2, book)
    };
    for video in [late, same_time, early] {
        store.add_video(&mine(), &video, &[]).await?;
    }
    let elsewhere = samples::video(4, shelved(&*store, 2).await?);
    store.add_video(&mine(), &elsewhere, &[]).await?;
    let listed = store.videos(&mine(), book).await?;
    equal(
        listed,
        vec![early, same_time, late],
        "the videos of the book",
    )
}

async fn an_id_or_a_file_used_twice_is_refused(store: Arc<dyn Store>) -> Outcome {
    let book = shelved(&*store, 1).await?;
    let video = samples::video(1, book);
    store.add_video(&mine(), &video, &[]).await?;
    let jobs = [samples::job(1)];
    let same_id = Video {
        added: samples::video(9, book).added,
        ..video
    };
    let taken = store.add_video(&mine(), &same_id, &jobs).await;
    refused(taken, &StoreError::Duplicate, "the id with other content")?;
    let same_file = Video {
        hash: video.hash,
        ..samples::video(2, book)
    };
    let taken = store.add_video(&mine(), &same_file, &jobs).await;
    refused(taken, &StoreError::Duplicate, "the file for the same book")?;
    let other_book = Video {
        book: shelved(&*store, 2).await?,
        ..same_file
    };
    store.add_video(&mine(), &other_book, &[]).await?;
    equal(
        store.jobs(&mine()).await?,
        Vec::new(),
        "no jobs of a refusal",
    )
}

/// A first video of a first book, without a job.
async fn added(store: &dyn Store) -> Result<Video, StoreError> {
    let video = samples::video(1, shelved(store, 1).await?);
    store.add_video(&mine(), &video, &[]).await?;
    Ok(video)
}

async fn another_learners_video_is_unknown(store: Arc<dyn Store>) -> Outcome {
    let video = added(&*store).await?;
    equal(store.video(&other(), video.id).await?, None, "my video")?;
    let listed = store.videos(&other(), video.book).await;
    refused(listed, &StoreError::NotFound, "the videos of my book")?;
    let added = store
        .add_video(&other(), &samples::video(2, video.book), &[])
        .await;
    refused(added, &StoreError::NotFound, "a video of my book")?;
    let theirs = samples::book(2);
    store.add_book(&other(), &theirs, &[], &[]).await?;
    let same_id = samples::video(1, theirs.id);
    let added = store.add_video(&other(), &same_id, &[]).await;
    refused(added, &StoreError::Duplicate, "my id")?;
    equal(store.video(&mine(), video.id).await?, Some(video), "mine")
}

async fn a_video_of_an_unknown_book_is_refused(store: Arc<dyn Store>) -> Outcome {
    let video = samples::video(1, samples::id(5));
    let added = store.add_video(&mine(), &video, &[samples::job(1)]).await;
    refused(added, &StoreError::NotFound, "adding it")?;
    equal(store.video(&mine(), video.id).await?, None, "nothing saved")?;
    equal(store.jobs(&mine()).await?, Vec::new(), "no job")
}

async fn a_video_is_stopped_and_taken_up_with_its_job(store: Arc<dyn Store>) -> Outcome {
    let video = added(&*store).await?;
    store
        .set_video_stopped(&mine(), video.id, true, &[])
        .await?;
    let stopped = Video {
        stopped: true,
        ..video
    };
    equal(store.video(&mine(), video.id).await?, Some(stopped), "it")?;
    let listed = store.videos(&mine(), video.book).await?;
    equal(listed, vec![stopped], "the list")?;
    store.add_video(&mine(), &video, &[]).await?;
    equal(
        store.video(&mine(), video.id).await?,
        Some(stopped),
        "added again",
    )?;
    let job = [samples::job(1)];
    store
        .set_video_stopped(&mine(), video.id, false, &job)
        .await?;
    equal(
        store.video(&mine(), video.id).await?,
        Some(video),
        "taken up",
    )?;
    let saved = store.jobs(&mine()).await?.len();
    equal(saved, 1, "the jobs")
}

async fn a_video_that_is_unknown_is_not_stopped(store: Arc<dyn Store>) -> Outcome {
    let video = samples::video(1, shelved(&*store, 1).await?);
    store.add_video(&mine(), &video, &[]).await?;
    let job = [samples::job(1)];
    let theirs = store
        .set_video_stopped(&other(), video.id, true, &job)
        .await;
    refused(theirs, &StoreError::NotFound, "another learner")?;
    equal(store.jobs(&other()).await?.len(), 0, "their jobs")?;
    equal(store.video(&mine(), video.id).await?, Some(video), "mine")
}
