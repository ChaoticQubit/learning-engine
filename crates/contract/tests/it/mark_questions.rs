use contract::{MarkQuestions, MarkQuestionsState};
use pinned::pinned;

#[test]
fn how_far_the_questions_for_the_marks_are_is_pinned() {
    let writing = MarkQuestions {
        state: MarkQuestionsState::Writing,
        marks: 39,
        marks_done: 7,
        questions: 6,
        without: 1,
        failure: None,
    };
    pinned(
        writing,
        r#"{"state":"writing","marks":39,"marks_done":7,"questions":6,"without":1,"failure":null}"#,
    );
    for (state, json) in [
        (MarkQuestionsState::Idle, r#""idle""#),
        (MarkQuestionsState::Waiting, r#""waiting""#),
        (MarkQuestionsState::Stopped, r#""stopped""#),
        (MarkQuestionsState::Done, r#""done""#),
        (MarkQuestionsState::Failed, r#""failed""#),
    ] {
        pinned(state, json);
    }
}
