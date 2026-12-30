use std::fs;
use std::sync::Arc;

use async_trait::async_trait;
use contract::{BookId, CaptureId, JobId, Scope, VideoCard};
use feature_capture::{AddError, Capture, Ran, Upload};
use gateway_store::{ContentHash, FileStore, JobStore, MarkStore, StoreError};
use testkit_film::film;

use crate::world::{World, book_id, id, scope, shots};

/// Sends a file to a book in pieces and adds it as the video of this number.
async fn send(
    capture: &Capture,
    book: BookId,
    number: u128,
    file: &[u8],
) -> Result<VideoCard, AddError> {
    let (video, job): (CaptureId, JobId) = (id(number), id(number + 100));
    let mut upload = capture.upload(video)?;
    for piece in file.chunks(5) {
        upload.write(piece)?;
    }
    capture.add(&scope(), book, upload, job).await
}

/// Keeps a file after the same one was added as video 7.
struct SecondToKeep(World, Vec<u8>);

#[async_trait]
impl FileStore for SecondToKeep {
    async fn put_file(
        &self,
        scope: &Scope,
        hash: &ContentHash,
        bytes: Arc<[u8]>,
    ) -> Result<(), StoreError> {
        let first = send(&self.0.capture(), book_id(), 7, &self.1).await;
        assert!(first.is_ok(), "{first:?}");
        self.0.store.put_file(scope, hash, bytes).await
    }

    async fn file(&self, scope: &Scope, hash: &ContentHash) -> Result<Arc<[u8]>, StoreError> {
        self.0.store.file(scope, hash).await
    }
}

fn files_in(world: &World) -> usize {
    fs::read_dir(&world.folder).map_or(0, Iterator::count)
}

#[tokio::test]
async fn a_video_that_arrived_is_added_once_and_read() {
    let world = World::empty().await;
    let capture = world.capture();
    let file = film(&shots());
    let card = send(&capture, book_id(), 7, &file).await.expect("added");
    let again = send(&capture, book_id(), 8, &file).await.expect("added");
    assert_eq!(again, card);
    let jobs = world.store.jobs(&scope()).await.expect("the jobs");
    assert_eq!(jobs.len(), 1);
    let listed = capture.videos(&scope(), book_id()).await;
    assert_eq!(listed, Ok(vec![card.clone()]));
    assert_eq!(files_in(&world), 0);
    assert_eq!(world.run().await, Ran::Done);
    assert!(!world.found_in(card.id).await.1.is_empty());
    assert_eq!(files_in(&world), 0);
}

#[tokio::test]
async fn a_file_that_is_no_video_or_too_large_leaves_nothing() {
    let world = World::empty().await;
    let capture = world.capture().taking_videos_up_to(20);
    let text = send(&capture, book_id(), 7, b"a text, not a video").await;
    assert_eq!(text, Err(AddError::NotAVideo));
    let short = send(&capture, book_id(), 7, b"1234ftyp").await;
    assert_eq!(short, Err(AddError::NotAVideo));
    let large = send(&capture, book_id(), 7, &film(&shots())).await;
    assert_eq!(large, Err(AddError::TooLarge));
    let unknown = send(&capture, id(99), 7, b"1234ftypisom").await;
    assert_eq!(unknown, Err(AddError::Store(StoreError::NotFound)));
    assert_eq!(files_in(&world), 0);
}

#[tokio::test]
async fn two_files_that_arrive_at_once_under_one_id_are_not_mixed() {
    let world = World::empty().await;
    let capture = world.capture();
    let (one, other) = (film(&shots()), film(&shots()[..3]));
    let begin = || capture.upload(id(7)).expect("a place for the file");
    let (mut first, mut second) = (begin(), begin());
    let write = |upload: &mut Upload, part: &[u8]| upload.write(part).expect("written");
    let (head, rest) = one.split_at(one.len() / 2);
    write(&mut first, head);
    write(&mut second, &other);
    write(&mut first, rest);

    let added = capture.add(&scope(), book_id(), first, id(107)).await;
    let refused = capture.add(&scope(), book_id(), second, id(108)).await;
    assert_eq!(refused, Err(AddError::Store(StoreError::Duplicate)));
    let saved = world.store.video(&scope(), added.expect("added").id).await;
    let video = saved.expect("the store").expect("the video");
    let kept = world.store.file(&scope(), &video.hash).await;
    assert!(*kept.expect("the file") == *one, "the bytes of the first");
    assert_eq!(files_in(&world), 0);
}

#[tokio::test]
async fn a_file_that_another_upload_adds_meanwhile_gives_that_video() {
    let world = World::empty().await;
    let file = film(&shots());
    let mut parts = world.parts(world.store.clone(), world.store.clone());
    parts.files = Arc::new(SecondToKeep(world.clone(), file.clone()));
    let card = send(&Capture::new(parts), book_id(), 8, &file).await;
    assert_eq!(card.map(|card| card.id), Ok(id(7)));
    let jobs = world.store.jobs(&scope()).await.expect("the jobs");
    assert_eq!(jobs.len(), 1);
    assert_eq!(files_in(&world), 0);
}
