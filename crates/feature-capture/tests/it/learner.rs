use std::fs;

use contract::{MarkState, VideoProgress, VideoState, VideoStep};
use feature_capture::{Capture, Ran};
use gateway_store::{JobStore, Wanted};

use crate::fuse::{Fuse, Then, halted, stopped_at};
use crate::world::{World, book_id, id, scope, video_id};

async fn undisturbed() -> World {
    let world = World::short().await;
    assert_eq!(world.run().await, Ran::Done);
    world
}

async fn progress(capture: &Capture) -> VideoProgress {
    let told = capture.progress(&scope(), video_id()).await;
    told.expect("the video is there")
}

/// Has the video read on, by a job of this number.
async fn take_up(capture: &Capture, job: u128) {
    let taken = capture.take_up(&scope(), video_id(), id(job)).await;
    assert_eq!(taken, Ok(()));
}

async fn a_done_video_is_left(world: &World) {
    take_up(&world.capture(), 7).await;
    assert_eq!(world.run().await, Ran::Nothing);
}

/// Runs the one job that is left.
async fn read_to_its_end(world: &World) {
    assert_eq!(world.run().await, Ran::Done);
    assert_eq!(world.run().await, Ran::Nothing);
}

#[tokio::test]
async fn progress_tells_what_was_done_from_waiting_to_done() {
    let world = World::short().await;
    let capture = world.capture();
    let waiting = progress(&capture).await;
    assert_eq!(waiting.state, VideoState::Waiting);
    assert_eq!(waiting.step, Some(VideoStep::FindingStillPages));
    assert_eq!(world.run().await, Ran::Done);
    let done = progress(&capture).await;
    assert_eq!((done.state, done.step), (VideoState::Done, None));
    assert_eq!((done.pages_found, done.pages_done), (3, 3));
    assert_eq!(done.stills, done.stills_read);
    let marks = world.found().await.1.len();
    assert_eq!(done.marks as usize, marks);
}

#[tokio::test]
async fn a_stopped_video_that_is_taken_up_ends_with_the_same_marks() {
    let whole = undisturbed().await.found().await;
    for at in [1, 3, 6, 9] {
        let world = stopped_at(at).await;
        let capture = world.capture();
        let stopped = progress(&capture).await;
        assert_eq!(stopped.state, VideoState::Stopped, "write {at}");
        let taken = capture.take_up(&scope(), video_id(), id(6)).await;
        assert_eq!(taken, Ok(()), "write {at}");
        let again = progress(&capture).await;
        assert_eq!(again.state, VideoState::Waiting, "write {at}");
        assert_eq!(again.stills_read, stopped.stills_read, "write {at}");
        assert_eq!(world.run().await, Ran::Done, "write {at}");
        assert_eq!(world.found().await, whole, "write {at}");
    }
}

#[tokio::test]
async fn a_video_taken_up_while_its_run_ends_is_read_to_its_end() {
    let whole = undisturbed().await.found().await;
    let world = halted(3, Then::StopThenTakeUp).await;
    read_to_its_end(&world).await;
    assert_eq!(world.found().await, whole);
}

#[tokio::test]
async fn a_video_whose_run_ends_while_it_is_taken_up_is_read_to_its_end() {
    let world = World::short().await;
    let claim = world.take().await.expect("the job");
    let stopped = world.capture().stop(&scope(), video_id()).await;
    assert_eq!(stopped, Ok(()));
    let capture = Fuse::new(&world, 0, Then::End(claim)).capture();
    take_up(&capture, 6).await;
    read_to_its_end(&world).await;
}

#[tokio::test]
async fn the_last_job_is_told_from_an_earlier_one_of_the_same_moment() {
    let world = stopped_at(1).await;
    let capture = world.capture();
    take_up(&capture, 9).await;
    let ran = Fuse::new(&world, 0, Then::Stop).capture().run_next().await;
    assert_eq!(ran, Ok(Ran::Stopped));
    take_up(&capture, 1).await;
    assert_eq!(world.run().await, Ran::Done);
    let done = progress(&capture).await;
    assert_eq!(done.state, VideoState::Done);
    a_done_video_is_left(&world).await;
}

#[tokio::test]
async fn a_failed_video_is_taken_up_and_a_done_one_is_left() {
    let world = World::short().await;
    fs::write(&world.folder, b"in the way").expect("a file");
    for _ in 0..3 {
        assert!(matches!(world.run().await, Ran::Failed(_)));
        world.wait();
    }
    let capture = world.capture();
    let failed = progress(&capture).await;
    assert_eq!(failed.state, VideoState::Failed);
    assert!(failed.failure.is_some());
    fs::remove_file(&world.folder).expect("the file goes");
    take_up(&capture, 6).await;
    assert_eq!(world.run().await, Ran::Done);
    a_done_video_is_left(&world).await;
}

#[tokio::test]
async fn a_program_that_starts_again_reads_on_without_waiting() {
    let world = World::short().await;
    let now = (world.parts(world.store.clone(), world.store.clone()).now)();
    let wanted = Wanted {
        events: false,
        kinds: vec![feature_capture::kind()],
    };
    let later = contract::Timestamp::from_millis(now.as_millis() + 300_000);
    let taken = world.store.take(&wanted, now, later).await;
    assert!(taken.expect("the store").is_some());
    fs::create_dir_all(&world.folder).expect("the folder");
    for left in ["upload-1", "video-2.part"] {
        fs::write(world.folder.join(left), b"half").expect("a file");
    }
    assert_eq!(world.run().await, Ran::Nothing);
    world.capture().take_over().await.expect("taken over");
    let files = fs::read_dir(&world.folder).map(Iterator::count);
    assert_eq!(files.expect("the folder"), 0);
    assert_eq!(world.run().await, Ran::Done);
}

#[tokio::test]
async fn marks_are_kept_or_removed_one_by_one_or_all_that_wait() {
    let world = undisturbed().await;
    let capture = world.capture();
    let marks = capture.marks(&scope(), book_id()).await.expect("them");
    assert!(marks.len() > 1);
    let first = marks[0].found.id;
    let removed = capture.set_mark(&scope(), first, MarkState::Removed).await;
    assert_eq!(removed, Ok(()));
    let kept = capture
        .set_waiting_marks(&scope(), book_id(), MarkState::Kept)
        .await;
    assert_eq!(kept, Ok(()));
    let marks = capture.marks(&scope(), book_id()).await.expect("them");
    let state = |mark: &contract::Mark| (mark.found.id == first, mark.state);
    let states: Vec<_> = marks.iter().map(state).collect();
    assert!(states.contains(&(true, MarkState::Removed)));
    let others = states.iter().filter(|(removed, _)| !removed);
    assert!(others.clone().count() > 0);
    assert!(others.clone().all(|&(_, state)| state == MarkState::Kept));
}
