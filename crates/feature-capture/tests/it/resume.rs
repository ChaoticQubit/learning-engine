use std::sync::atomic::Ordering;

use contract::{Mark, MarkKind, PageIndex, PageState, Timestamp, VideoPage};
use feature_capture::Ran;
use gateway_store::{JobState, JobStore};
use testkit_film::drawn_text;

use crate::fuse::{Fuse, Then};
use crate::world::World;

fn words_of(mark: &Mark) -> Vec<&str> {
    mark.found.words.as_str().split(' ').collect()
}

fn drawn(page: u32, line: usize, from: usize, to: usize) -> Vec<String> {
    let text = drawn_text(page);
    let line = text.split('\n').nth(line).expect("the line");
    let words = line.split(' ').skip(from).take(to - from + 1);
    words.map(str::to_owned).collect()
}

fn states(pages: &[VideoPage]) -> Vec<(u32, Option<u32>, PageState)> {
    pages
        .iter()
        .map(|p| (p.number, p.page.map(PageIndex::get), p.state))
        .collect()
}

/// What an undisturbed run of the drawn video gives, and how often it writes.
async fn undisturbed(world: World) -> (Vec<VideoPage>, Vec<Mark>, usize) {
    let fuse = Fuse::new(&world, usize::MAX, Then::Die);
    assert_eq!(fuse.capture().run_next().await, Ok(Ran::Done));
    let (pages, marks) = world.found().await;
    (pages, marks, fuse.writes.load(Ordering::SeqCst))
}

#[tokio::test]
async fn a_video_gives_the_marks_and_what_became_of_each_page() {
    let (pages, marks, _) = undisturbed(World::new().await).await;
    use PageState::{MarksFound, NoMarks, NotReadable, TooFewFrames};
    let states = states(&pages);
    let read: Vec<_> = states.iter().map(|&(_, page, _)| page).collect();
    assert_eq!(read, [Some(2), Some(0), None, None, Some(4)]);
    assert!(matches!(states[0].2, MarksFound | TooFewFrames));
    assert_eq!(states[2].2, NotReadable);
    assert_eq!(states[3].2, NotReadable);
    assert!(matches!(states[4].2, NoMarks | TooFewFrames));
    let found: Vec<_> = marks
        .iter()
        .map(|m| (m.page.get(), m.found.kind, words_of(m)))
        .collect();
    let under = |page, line, from, to| {
        let words = drawn(page, line, from, to);
        (page, MarkKind::Underline, words)
    };
    let want = [under(0, 2, 2, 4), under(2, 1, 1, 3), under(2, 5, 0, 2)];
    assert_eq!(found.len(), want.len(), "{found:?}");
    for (have, want) in found.iter().zip(&want) {
        assert_eq!((have.0, have.1), (want.0, want.1));
        assert_eq!(have.2, want.2);
    }
}

#[tokio::test]
async fn a_program_that_ends_after_any_write_gives_the_same_marks() {
    let (pages, marks, writes) = undisturbed(World::short().await).await;
    assert!(writes > 10, "{writes}");
    assert!(!marks.is_empty());
    for at in 0..writes {
        let world = World::short().await;
        let cut = Fuse::new(&world, at, Then::Die).capture().run_next().await;
        assert!(cut.is_err(), "write {at}: {cut:?}");
        world.wait();
        assert_eq!(world.run().await, Ran::Done, "write {at}");
        assert_eq!(
            world.found().await,
            (pages.clone(), marks.clone()),
            "write {at}"
        );
    }
}

#[tokio::test]
async fn a_lost_claim_ends_the_work_without_another_write() {
    let (.., writes) = undisturbed(World::short().await).await;
    for at in 0..writes {
        let world = World::short().await;
        let fuse = Fuse::new(&world, at, Then::Steal);
        let ran = fuse.capture().run_next().await;
        assert_eq!(ran, Ok(Ran::Lost), "write {at}");
        let tried = fuse.writes.load(Ordering::SeqCst);
        let after = if tried > at + 1 { tried - at - 1 } else { 0 };
        assert!(
            after <= 1,
            "write {at}: {after} writes after the claim was lost"
        );
        assert_eq!(world.job().await.state, JobState::Running);
    }
}

#[tokio::test]
async fn a_stopped_video_keeps_the_pages_that_are_done() {
    let (pages, _, writes) = undisturbed(World::short().await).await;
    for at in 0..writes - 1 {
        let world = World::short().await;
        let ran = Fuse::new(&world, at, Then::Stop).capture().run_next().await;
        assert_eq!(ran, Ok(Ran::Stopped), "write {at}");
        assert_eq!(world.job().await.state, JobState::Done);
        assert!(world.stopped().await);
        let (kept, _) = world.found().await;
        assert_eq!(kept[..], pages[..kept.len()], "write {at}");
        assert_eq!(world.run().await, Ran::Nothing);
    }
}

#[tokio::test]
async fn no_copy_of_the_video_is_left_after_a_run() {
    let world = World::new().await;
    assert_eq!(world.run().await, Ran::Done);
    assert_eq!(world.files_left(), 0);
}

#[tokio::test]
async fn a_job_saved_before_pages_were_counted_is_read_from_its_first_page() {
    let world = World::short().await;
    let claim = world.take().await.expect("a job");
    let old = r#"{"moments":null}"#;
    let until = Timestamp::from_millis(0);
    let saved = world.store.save_progress(claim, old, until).await;
    saved.expect("the progress is saved");
    world.wait();

    assert_eq!(world.run().await, Ran::Done);
    assert_eq!(world.found().await.0.len(), 3);
}
