use std::fs;

use contract::{BookId, CaptureId, JobId, VideoCard};
use feature_capture::{AddError, Capture, Ran};
use gateway_store::{JobStore, StoreError};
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
    assert_eq!(files_in(&world), 1);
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
