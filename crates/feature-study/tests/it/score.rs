use contract::{BookScore, QuestionState, Scope};
use gateway_store::{Question, StudyStore};
use testkit::run;
use testkit::samples::{id, scope};

use crate::{Desk, RIGHT, UNCLEAR, WRONG, in_format, judgement, key, reply, source, typed};

const MONTH: i64 = 30 * 24 * 60;

/// One question of two answered right, the other never.
const HALF: BookScore = BookScore {
    points: Some(41),
    coverage: Some(50),
    questions: 2,
    answered: 1,
    due: 1,
    unreadable: 0,
};

impl Desk {
    fn score(&self, minute: i64) -> BookScore {
        let found = self.study.score(&self.scope, crate::at(minute), source().0);
        run(found).expect("a score")
    }

    fn says(&self, number: u128, question: u128, text: &str) {
        self.answer(0, &reply(number, question, text))
            .expect("a verdict");
    }
}

fn two() -> Desk {
    Desk::with(&[typed(1), typed(2)])
}

fn numbered(count: u128) -> Vec<Question> {
    (1..=count).map(typed).collect()
}

#[test]
fn a_book_without_questions_has_no_score() {
    let desk = Desk::with(&[]);
    assert_eq!(desk.score(0), BookScore::default());
}

/// A month after one answer the chance is 0.8128 for a right one and 0.3891
/// for a wrong one. Points: (0.8128 + 0.3891) / 2 = 0.6009, shown as 60.
#[test]
fn two_answers_give_the_mean_of_their_chances() {
    let desk = two();
    desk.says(10, 1, RIGHT);
    desk.says(11, 2, WRONG);
    let expected = BookScore {
        points: Some(60),
        coverage: Some(100),
        questions: 2,
        answered: 2,
        due: 0,
        unreadable: 0,
    };
    assert_eq!(desk.score(0), expected);
}

/// The right answer alone: 0.8128 / 2 = 0.4064, shown as 41.
#[test]
fn a_question_never_answered_counts_as_no_chance_and_is_due() {
    let desk = two();
    desk.says(10, 1, RIGHT);
    assert_eq!(desk.score(0), HALF);
}

#[test]
fn a_question_answered_only_with_unsure_is_not_covered() {
    let desk = Desk::with(&[typed(1)]);
    desk.says(10, 1, UNCLEAR);
    let found = desk.score(0);
    assert_eq!((found.points, found.coverage), (Some(0), Some(0)));
    assert_eq!((found.questions, found.answered, found.due), (1, 0, 1));
}

#[test]
fn a_judgement_counts_as_it_does_in_a_session() {
    let plain = two();
    plain.says(10, 1, RIGHT);
    let judged = two();
    judged.says(10, 1, UNCLEAR);
    let said = judged.judge(0, &judgement(11, 1, true));
    said.expect("a verdict");
    assert_eq!(judged.score(0), plain.score(0));
    let overruled = two();
    overruled.says(10, 1, WRONG);
    let said = overruled.judge(0, &judgement(11, 1, true));
    said.expect("a verdict");
    assert_eq!(overruled.score(0), plain.score(0));
}

#[test]
fn a_suspended_question_counts_but_is_never_due() {
    let desk = two();
    desk.says(10, 1, RIGHT);
    let before = desk.score(MONTH);
    assert_eq!(before.due, 2);
    desk.set_state(1, QuestionState::Suspended);
    desk.set_state(2, QuestionState::Suspended);
    assert_eq!(desk.score(MONTH), BookScore { due: 0, ..before });
}

#[test]
fn draft_and_rejected_questions_do_not_count() {
    let desk = Desk::with(&[typed(1), typed(2), typed(3)]);
    desk.says(10, 1, RIGHT);
    desk.set_state(2, QuestionState::Draft);
    desk.set_state(3, QuestionState::Rejected);
    let found = desk.score(0);
    assert_eq!((found.points, found.coverage), (Some(81), Some(100)));
    assert_eq!((found.questions, found.answered, found.due), (1, 1, 0));
}

#[test]
fn questions_of_others_and_of_other_books_do_not_count() {
    let desk = Desk::with(&[typed(1)]);
    let alone = desk.score(0);
    let elsewhere = Question {
        book: Some(id(71)),
        ..typed(2)
    };
    let other_tenant = Scope {
        tenant: id(2),
        ..desk.scope
    };
    let added = [
        (desk.scope, elsewhere),
        (scope(2), typed(3)),
        (other_tenant, typed(4)),
    ];
    for (whose, question) in added {
        run(desk.store.add_questions(&whose, &[question], &[])).expect("saved");
    }
    assert_eq!(desk.score(0), alone);
    assert_eq!(alone.questions, 1);
}

#[test]
fn a_question_that_cannot_be_read_is_told_apart() {
    let unreadable = Question {
        id: key(2),
        ..in_format("essay", "{}")
    };
    let desk = Desk::with(&[typed(1), unreadable]);
    desk.says(10, 1, RIGHT);
    let found = desk.score(0);
    assert_eq!((found.points, found.coverage), (Some(41), Some(50)));
    assert_eq!(
        (found.questions, found.answered, found.unreadable),
        (2, 1, 1)
    );
    assert_eq!(found.due, 0);
}

#[test]
fn points_fall_as_time_goes_on_and_a_repeat_changes_nothing() {
    let desk = two();
    desk.says(10, 1, RIGHT);
    let first = desk.score(0);
    assert_eq!(desk.score(0), first);
    let later = desk.score(12 * MONTH);
    assert!(later.points < first.points, "{later:?} {first:?}");
    assert_eq!(later.coverage, first.coverage);
}

#[test]
fn zero_and_a_hundred_are_shown_only_when_exact() {
    let desk = Desk::with(&numbered(201));
    desk.says(1000, 1, RIGHT);
    let one = desk.score(0);
    assert_eq!((one.points, one.coverage), (Some(1), Some(1)));
    for number in 2..=200 {
        desk.says(1000 + number, number, RIGHT);
    }
    assert_eq!(desk.score(0).coverage, Some(99));
}
