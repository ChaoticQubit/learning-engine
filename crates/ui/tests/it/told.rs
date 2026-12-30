use contract::{CaptureId, VideoProgress, VideoState, VideoStep};
use ui::{found_words, share, step_words};
use uuid::Uuid;

pub(crate) fn progress(state: VideoState, step: Option<VideoStep>) -> VideoProgress {
    VideoProgress {
        id: CaptureId::from_uuid(Uuid::from_u128(3)),
        state,
        step,
        stills: 30,
        stills_read: 14,
        pages_found: 12,
        pages_done: 0,
        marks: 8,
        failure: None,
    }
}

#[test]
fn the_steps_of_the_program_are_said_for_a_learner() {
    let said = |step| step_words(&progress(VideoState::Reading, Some(step)));
    let looking = said(VideoStep::FindingStillPages);
    assert_eq!(looking, "Looking through your video");
    assert_eq!(said(VideoStep::ReadingStills), "Reading page 12");
    assert_eq!(said(VideoStep::FindingMarks), "Looking for your marks");
}

#[test]
fn the_first_page_is_page_one() {
    let mut early = progress(VideoState::Reading, Some(VideoStep::ReadingStills));
    early.pages_found = 0;
    assert_eq!(step_words(&early), "Reading page 1");
}

#[test]
fn what_does_not_go_on_says_so() {
    let said = |state| step_words(&progress(state, None));
    assert_eq!(said(VideoState::Waiting), "Waiting for its turn");
    assert_eq!(said(VideoState::Stopped), "Stopped");
    assert_eq!(said(VideoState::Failed), "This video could not be read");
    assert_eq!(said(VideoState::Done), "Your video is read");
}

#[test]
fn what_was_found_is_counted_and_nothing_is_said_of_none() {
    let mut found = progress(VideoState::Reading, None);
    assert_eq!(
        found_words(&found),
        Some("12 pages, 8 marks found".to_owned())
    );
    (found.pages_found, found.marks) = (1, 1);
    assert_eq!(found_words(&found), Some("1 page, 1 mark found".to_owned()));
    (found.pages_found, found.marks) = (4, 0);
    assert_eq!(found_words(&found), Some("4 pages found".to_owned()));
    found.pages_found = 0;
    assert_eq!(found_words(&found), None);
}

#[test]
fn the_bar_shows_a_true_share_once_the_count_is_known() {
    let mut video = progress(VideoState::Reading, Some(VideoStep::ReadingStills));
    assert_eq!(share(&video), Some((14, 30)));
    video.step = Some(VideoStep::FindingMarks);
    video.pages_done = 5;
    assert_eq!(share(&video), Some((5, 12)));
}

#[test]
fn the_bar_is_endless_while_nothing_can_be_counted() {
    let looking = progress(VideoState::Reading, Some(VideoStep::FindingStillPages));
    assert_eq!(share(&looking), None);
    let waiting = progress(VideoState::Waiting, Some(VideoStep::ReadingStills));
    assert_eq!(share(&waiting), None);
    let mut empty = progress(VideoState::Reading, Some(VideoStep::ReadingStills));
    empty.stills = 0;
    assert_eq!(share(&empty), None);
}
