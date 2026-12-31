use std::fs;

use align::{BookText, Found};
use capture::PageSpan;
use contract::{MarkKind, PageState};
use feature_capture::Ran;
use gateway_store::JobState;
use testkit_film::Shot;

use crate::fuse::{Fuse, Then};
use crate::world::{World, book_id, scope, video_id};

#[tokio::test]
async fn a_broken_video_fails_the_job_after_three_tries() {
    let world = World::with_file(b"not a video".to_vec()).await;
    for _ in 0..3 {
        let Ran::Failed(why) = world.run().await else {
            panic!("a failed run");
        };
        assert_eq!(
            why,
            "the video file is damaged or of a kind that is not read"
        );
        world.wait();
    }
    assert_eq!(world.job().await.state, JobState::Failed);
    assert_eq!(world.run().await, Ran::Nothing);
}

#[tokio::test]
async fn a_folder_that_takes_no_file_fails_the_job_with_no_word_of_the_video() {
    let world = World::new().await;
    fs::write(&world.folder, b"in the way").expect("a file");
    let Ran::Failed(why) = world.run().await else {
        panic!("a failed run");
    };
    assert!(why.starts_with("the video cannot be copied"), "{why}");
    assert_eq!(world.job().await.state, JobState::Queued);
}

#[tokio::test]
async fn pages_with_no_text_are_told_as_not_readable() {
    let blank = Shot {
        blank: true,
        tenths: 20,
        ..Shot::default()
    };
    let (pages, marks) = World::read(&[blank]).await;
    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].state, PageState::NotReadable);
    assert!(marks.is_empty());
}

#[tokio::test]
async fn a_page_seen_briefly_gives_an_unsure_margin_line() {
    let shot = Shot {
        page: 1,
        tenths: 3,
        underlines: vec![[6, 1, 4]],
        margin: Some([1, 3]),
        ..Shot::default()
    };
    let (pages, marks) = World::read(&[shot]).await;
    assert_eq!(pages[0].state, PageState::TooFewFrames);
    let sure = |kind| {
        let mark = marks.iter().find(|mark| mark.found.kind == kind);
        mark.expect("the mark").found.sure.get()
    };
    assert!(sure(MarkKind::MarginLine) <= 0.2);
    assert!(sure(MarkKind::Underline) > 0.5);
}

#[tokio::test]
async fn a_book_removed_on_the_way_ends_the_job_quietly() {
    for at in 1..6 {
        let world = World::new().await;
        let fuse = Fuse::new(&world, at, Then::RemoveBook);
        let ran = fuse.capture().run_next().await;
        assert_eq!(ran, Ok(Ran::Done), "write {at}");
        assert_eq!(world.job().await.state, JobState::Done);
        let marks = gateway_store::MarkStore::marks(&*world.store, &scope(), book_id()).await;
        assert!(marks.is_err());
    }
}

/// A read word of many page words joined by dashes gets a span that `capture`
/// takes, or none from `align`.
#[test]
fn align_gives_no_more_words_to_a_read_word_than_capture_takes() {
    let words: Vec<String> = (0..40u8)
        .map(|at| {
            format!(
                "w{}ord{}",
                char::from(b'a' + at % 26),
                char::from(b'z' - at % 26)
            )
        })
        .collect();
    let book = BookText::new(vec![words.join(" ")]);
    for joined in 1..=14 {
        let read = words[10..10 + joined].join("-");
        let mut reading: Vec<&str> = words[..10].iter().map(String::as_str).collect();
        reading.push(&read);
        let Found::One(found) = book.page_of(&reading) else {
            panic!("the page is found");
        };
        let span = found.words_of(10).expect("the joined word has words");
        assert!(PageSpan::of(span.clone()).is_some(), "{joined}: {span:?}");
    }
}

#[tokio::test]
async fn what_the_database_said_is_not_kept_as_the_reason() {
    let world = World::short().await;
    let ran = Fuse::new(&world, 1, Then::Break).capture().run_next().await;
    let why = match ran {
        Ok(Ran::Failed(why)) => why,
        other => panic!("{other:?}"),
    };
    assert!(!why.contains("words of a page"), "{why}");
    let progress = world.capture().progress(&scope(), video_id()).await;
    assert_eq!(progress.expect("it").failure, Some(why));
}
