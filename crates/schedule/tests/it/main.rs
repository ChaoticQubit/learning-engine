mod score;

use std::error::Error;

use contract::{Grade, Timestamp};
use schedule::{Recall, Review, Schedule, ScheduleError};

const AGAIN: Grade = Grade::Again;
const GOOD: Grade = Grade::Good;
const UNSURE: Grade = Grade::Unsure;

const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;
const LAST_MINUTE: i64 = i64::MAX - i64::MAX % MINUTE;

type Steps<'a> = &'a [(Grade, i64)];

fn history(steps: Steps) -> Vec<Review> {
    let review = |&(grade, millis)| Review {
        grade,
        at: Timestamp::from_millis(millis),
    };
    steps.iter().map(review).collect()
}

fn daily(grades: &[Grade]) -> Vec<(Grade, i64)> {
    grades
        .iter()
        .copied()
        .zip((0..).map(|day| day * DAY))
        .collect()
}

fn outcome(steps: Steps) -> Result<Option<Recall>, ScheduleError> {
    Schedule::new().recall(&history(steps))
}

fn recalled(steps: Steps) -> Recall {
    outcome(steps)
        .expect("the history is accepted")
        .expect("a review counts")
}

fn due(recall: &Recall) -> i64 {
    recall.memory().due().as_millis()
}

fn chance(recall: &Recall, millis: i64) -> f64 {
    Schedule::new().chance(recall, Timestamp::from_millis(millis))
}

#[test]
fn the_same_reviews_give_the_same_result() {
    let steps = [(GOOD, 0), (AGAIN, 5 * DAY), (GOOD, 5 * DAY + 10 * MINUTE)];
    let (first, second) = (recalled(&steps), recalled(&steps));
    assert_eq!(first, second);
    assert_eq!(chance(&first, 9 * DAY), chance(&second, 9 * DAY));
}

#[test]
fn an_unsure_answer_changes_nothing() {
    let plain = [(GOOD, 0), (AGAIN, 5 * DAY), (GOOD, 9 * DAY)];
    let added = [(0, -3 * DAY), (1, 2 * DAY), (2, 7 * DAY), (3, 40 * DAY)];
    for (index, millis) in added {
        let mut steps = plain.to_vec();
        steps.insert(index, (UNSURE, millis));
        assert_eq!(outcome(&steps), outcome(&plain), "unsure at {index}");
    }
}

#[test]
fn a_history_with_no_counted_review_has_no_recall() {
    for steps in [&[][..], &[(UNSURE, 0)], &[(UNSURE, 0), (UNSURE, DAY)]] {
        assert_eq!(outcome(steps), Ok(None));
    }
}

#[test]
fn the_wait_follows_the_answers() {
    let five = [0, 5, 25, 85, 235].map(|day| (GOOD, day * DAY));
    let again = [(GOOD, 0), (AGAIN, 5 * DAY), (GOOD, 5 * DAY + 10 * MINUTE)];
    let cases: [(Steps, f64, f64); 4] = [
        (&[(AGAIN, 0)], 10.0 / 1440.0, 0.0),
        (&[(GOOD, 0)], 4.7777, 2.0 / 1440.0),
        (&five, 365.0, 0.0),
        (&again, 0.1415, 2.0 / 1440.0),
    ];
    for (steps, days, tolerance) in cases {
        let last = steps[steps.len() - 1].1;
        let wait = (due(&recalled(steps)) - last) as f64 / DAY as f64;
        assert!((wait - days).abs() <= tolerance, "{wait} for {steps:?}");
    }
}

#[test]
fn the_due_date_is_rounded_up_to_a_whole_minute() {
    assert_eq!(due(&recalled(&[(AGAIN, 1)])), 11 * MINUTE);
    assert_eq!(due(&recalled(&[(AGAIN, -1)])), 10 * MINUTE);
    assert_eq!(due(&recalled(&[(GOOD, 1)])) % MINUTE, 0);
}

#[test]
fn rounding_never_passes_the_longest_wait() {
    let five = [0, 5, 25, 85, 235].map(|day| (GOOD, day * DAY + 1));
    assert_eq!(due(&recalled(&five)), (235 + 365) * DAY);
}

#[test]
fn the_chance_is_nine_in_ten_on_the_due_date_and_falls() {
    let recall = recalled(&[(GOOD, 0)]);
    let on_due = chance(&recall, due(&recall));
    assert!(on_due > 0.89 && on_due < 0.91, "{on_due}");
    let falling = [0, DAY, due(&recall), 100 * DAY].map(|at| chance(&recall, at));
    assert!(
        falling.windows(2).all(|pair| pair[0] > pair[1]),
        "{falling:?}"
    );
}

#[test]
fn the_chance_is_a_chance_at_every_moment() {
    let recall = recalled(&[(GOOD, 0)]);
    assert_eq!(chance(&recall, i64::MIN), chance(&recall, 0));
    for at in [i64::MIN, 0, i64::MAX] {
        let value = chance(&recall, at);
        assert!((0.0..=1.0).contains(&value), "{value} at {at}");
    }
}

#[test]
fn a_lapse_is_an_again_after_a_good() {
    let cases: [(&[Grade], u32); 3] = [
        (&[AGAIN, AGAIN], 0),
        (&[GOOD, AGAIN, AGAIN], 1),
        (&[GOOD, AGAIN, UNSURE, GOOD, AGAIN], 2),
    ];
    for (grades, lapses) in cases {
        assert_eq!(recalled(&daily(grades)).lapses(), lapses, "{grades:?}");
    }
}

#[test]
fn the_eighth_lapse_asks_for_a_rewrite() {
    for (lapses, rewrite) in [(7, false), (8, true), (9, true)] {
        let recall = recalled(&daily(&[GOOD, AGAIN].repeat(lapses)));
        assert_eq!(recall.lapses() as usize, lapses);
        assert_eq!(recall.needs_rewrite(), rewrite, "{lapses} lapses");
    }
}

#[test]
fn a_review_back_in_time_is_refused_with_its_position() {
    let cases: [(Steps, usize); 4] = [
        (&[(GOOD, 5), (GOOD, 4)], 1),
        (&[(GOOD, 0), (GOOD, 5), (UNSURE, 4)], 2),
        (&[(UNSURE, 5), (UNSURE, 4)], 1),
        (&[(GOOD, 0), (UNSURE, 9), (GOOD, 5), (GOOD, 1)], 2),
    ];
    for (steps, position) in cases {
        let error = ScheduleError::BackInTime { position };
        assert_eq!(outcome(steps), Err(error), "{steps:?}");
        let shown: &dyn Error = &error;
        assert!(shown.to_string().contains(&position.to_string()));
    }
}

#[test]
fn reviews_at_the_same_moment_are_accepted() {
    assert_eq!(recalled(&[(GOOD, DAY), (AGAIN, DAY)]).lapses(), 1);
}

#[test]
fn the_longest_possible_gap_is_planned() {
    let recall = recalled(&[(GOOD, i64::MIN), (GOOD, 0)]);
    assert!(due(&recall) > 0);
    assert!(recall.memory().stability().is_finite());
}

#[test]
fn a_due_date_past_the_last_moment_is_refused() {
    let latest = LAST_MINUTE - 10 * MINUTE;
    assert_eq!(due(&recalled(&[(AGAIN, latest)])), LAST_MINUTE);
    let cases: [Steps; 3] = [
        &[(AGAIN, latest + 1)],
        &[(GOOD, i64::MAX)],
        &[(GOOD, i64::MIN), (GOOD, i64::MAX)],
    ];
    for steps in cases {
        assert_eq!(outcome(steps), Err(ScheduleError::DueOutOfRange));
    }
}

#[test]
fn ten_thousand_reviews_of_one_question_are_planned() {
    let grades = [GOOD, GOOD, AGAIN, UNSURE].repeat(2_500);
    let recall = recalled(&daily(&grades));
    let memory = recall.memory();
    assert!(memory.stability().is_finite() && memory.difficulty().is_finite());
    assert!(chance(&recall, 20_000 * DAY).is_finite());
    assert_eq!(recall.lapses(), 2_500);
}
