use gateway_store::{Question, QuestionState, StudyStore};
use testkit::samples::{self, id, scope};

use crate::engine;
use crate::marked_book::{Marked, with_marks};

#[tokio::test]
async fn a_mark_says_how_many_questions_name_it_in_any_state() {
    let (dir, engine, _clock) = engine();
    let engine = with_marks(engine, dir.path());
    let marks: [&[(u32, u32)]; 2] = [&[(0, 5)], &[(6, 11)]];
    let made = Marked::new(&engine, dir.path(), "Habit keeps us.", &marks).await;
    let named = |number: u128, state| Question {
        id: id(number),
        book: Some(made.book),
        mark: Some(made.marks[0]),
        state,
        ..samples::question(number)
    };
    let saved = [
        named(1, QuestionState::Active),
        named(2, QuestionState::Active),
        named(3, QuestionState::Rejected),
    ];
    let kept = made.store.add_questions(&scope(1), &saved, &[]).await;
    kept.expect("saved");
    let videos = engine.videos().expect("switched on");
    let listed = videos.marks(&scope(1), made.book).await.expect("the marks");
    let counts: Vec<u32> = listed.iter().map(|mark| mark.questions).collect();
    assert_eq!(counts, [3, 0]);
}
