use contract::{BookScore, Code, ErrorBody};
use ui::{BackendError, ScoreShown, ScoreWords, score_shown};

fn scored(points: u8, answered: u32, questions: u32, due: u32) -> BookScore {
    BookScore {
        points: Some(points),
        questions,
        answered,
        due,
        ..BookScore::default()
    }
}

fn said(score: BookScore) -> ScoreShown {
    score_shown(Some(&Ok(score)))
}

fn words(points: &str, answered: &str, due: &str) -> ScoreWords {
    let share = points.split(' ').next().unwrap_or_default();
    ScoreWords {
        points: points.to_owned(),
        lasts: format!("{share}% will last a month"),
        answered: answered.to_owned(),
        due: due.to_owned(),
        unreadable: None,
    }
}

#[test]
fn a_book_with_questions_says_points_answered_and_due() {
    let expected = words("62 out of 100", "3 of 8 questions answered", "2 due now");
    assert_eq!(said(scored(62, 3, 8, 2)), ScoreShown::Known(expected));
}

#[test]
fn one_question_that_was_never_answered() {
    let expected = words("0 out of 100", "0 of 1 question answered", "1 due now");
    assert_eq!(said(scored(0, 0, 1, 1)), ScoreShown::Known(expected));
}

#[test]
fn nothing_due_is_said_in_words() {
    let expected = words(
        "100 out of 100",
        "2 of 2 questions answered",
        "Nothing due now",
    );
    assert_eq!(said(scored(100, 2, 2, 0)), ScoreShown::Known(expected));
}

#[test]
fn a_question_that_cannot_be_read_is_named() {
    let score = BookScore {
        unreadable: 1,
        ..scored(40, 1, 2, 0)
    };
    let expected = ScoreWords {
        unreadable: Some("1 cannot be read".to_owned()),
        ..words(
            "40 out of 100",
            "1 of 2 questions answered",
            "Nothing due now",
        )
    };
    assert_eq!(said(score), ScoreShown::Known(expected));
}

#[test]
fn a_book_without_questions_shows_no_number() {
    assert_eq!(said(BookScore::default()), ScoreShown::NoQuestions);
}

#[test]
fn until_the_program_answers_the_score_is_awaited() {
    assert_eq!(score_shown(None), ScoreShown::Waiting);
}

#[test]
fn a_score_that_cannot_be_read_says_why() {
    let stopped = score_shown(Some(&Err(BackendError::NotThere)));
    let why = "The score cannot be read. The program is not running. Start it, then try again.";
    assert_eq!(stopped, ScoreShown::Failed(why.to_owned()));

    let refused = BackendError::Answered(ErrorBody {
        code: Code::Refused,
        message: "no".to_owned(),
    });
    let why = "The score cannot be read. No.";
    assert_eq!(
        score_shown(Some(&Err(refused))),
        ScoreShown::Failed(why.to_owned())
    );
}
