use contract::{
    Mark, MarkQuestions, MarkQuestionsState as Writing, MarkState, VideoState, VideosState,
};
use ui::{Way, way, way_of};

use crate::fake::{Fake, run};
use crate::marks::{book, mark, writing};
use crate::told::progress;

fn done() -> [contract::VideoProgress; 1] {
    [progress(VideoState::Done, None)]
}

fn written(state: Writing, questions: u32, left: u32) -> Way {
    let asked = MarkQuestions {
        questions,
        ..writing(state)
    };
    Way::Written { asked, left }
}

#[test]
fn a_video_that_is_read_or_waits_comes_before_all_else() {
    for state in [VideoState::Reading, VideoState::Waiting] {
        let videos = [progress(state, None), progress(VideoState::Done, None)];
        let found = way_of(&videos, &[mark(1)], &writing(Writing::Done));
        assert_eq!(found, Way::Reading(videos[0].clone()));
    }
}

#[test]
fn marks_that_wait_are_to_be_looked_over() {
    let marks = [mark(1), mark(2)];
    let found = way_of(&done(), &marks, &writing(Writing::Idle));
    assert_eq!(found, Way::Look { halted: None });
}

#[test]
fn kept_marks_that_never_got_their_run_are_still_looked_over() {
    let mut kept = mark(1);
    kept.state = MarkState::Kept;
    let found = way_of(&done(), &[kept.clone()], &writing(Writing::Idle));
    assert_eq!(found, Way::Look { halted: None });
    kept.questions = 1;
    let found = way_of(&done(), &[kept], &writing(Writing::Idle));
    assert_eq!(found, written(Writing::Idle, 1, 0));
}

#[test]
fn a_video_without_a_mark_still_shows_what_became_of_it() {
    let found = way_of(&done(), &[], &writing(Writing::Idle));
    assert_eq!(found, Way::Look { halted: None });
}

#[test]
fn questions_that_are_being_written_or_stopped_are_shown() {
    for state in [
        Writing::Waiting,
        Writing::Writing,
        Writing::Stopped,
        Writing::Failed,
    ] {
        let asked = writing(state);
        let found = way_of(&done(), &[mark(1)], &asked);
        assert_eq!(found, Way::Writing(asked));
    }
}

#[test]
fn after_the_questions_only_new_sure_marks_ask_to_be_looked_over() {
    let mut unsure = mark(1);
    unsure.found.sure = 0.2.try_into().expect("sure");
    let asked = writing(Writing::Done);
    let found = way_of(&done(), &[unsure.clone()], &asked);
    assert_eq!(found, written(Writing::Done, 0, 0));
    let found = way_of(&done(), &[unsure, mark(2)], &asked);
    assert_eq!(found, Way::Look { halted: None });
}

#[test]
fn after_a_run_the_kept_marks_without_a_question_are_left_to_try_again() {
    let marked = |id, state, questions| Mark {
        state,
        questions,
        ..mark(id)
    };
    let marks = [
        marked(1, MarkState::Kept, 2),
        marked(2, MarkState::Kept, 0),
        marked(3, MarkState::Kept, 0),
        marked(4, MarkState::Removed, 0),
        marked(5, MarkState::Removed, 1),
    ];
    let found = way_of(&done(), &marks, &writing(Writing::Done));
    assert_eq!(found, written(Writing::Done, 2, 2));
}

#[test]
fn a_video_that_was_stopped_offers_to_go_on() {
    for state in [VideoState::Stopped, VideoState::Failed] {
        let videos = [progress(state, None)];
        let alone = way_of(&videos, &[], &writing(Writing::Idle));
        assert_eq!(alone, Way::Halted(videos[0].clone()));
        let found = way_of(&videos, &[mark(1)], &writing(Writing::Idle));
        let halted = Some(videos[0].clone());
        assert_eq!(found, Way::Look { halted });
    }
}

#[test]
fn nothing_is_offered_that_cannot_work_and_nothing_else_is_asked() {
    let fake = Fake::default();
    let why = Some("ffmpeg and ffprobe are not installed".to_owned());
    fake.videos.borrow_mut().state = Some(VideosState { ready: false, why });
    let found = run(way(&fake, book())).expect("a way");
    let said = "ffmpeg and ffprobe are not installed".to_owned();
    assert_eq!(found, Way::Off(said));
    assert_eq!(fake.videos.borrow().log, ["state"]);
}

#[test]
fn a_book_without_a_video_offers_one_and_asks_nothing_about_marks() {
    let fake = Fake::default();
    let found = run(way(&fake, book())).expect("a way");
    assert_eq!(found, Way::Add);
    assert_eq!(fake.videos.borrow().log, ["state", "videos"]);
}

#[test]
fn the_way_leads_back_to_the_same_step_from_what_the_program_holds() {
    let fake = Fake::default();
    fake.videos.borrow_mut().videos = done().to_vec();
    fake.videos.borrow_mut().marks = vec![mark(1)];
    let found = run(way(&fake, book())).expect("a way");
    assert_eq!(found, Way::Look { halted: None });
}
