use contract::{Cell, Filter, Period, RowCount, Top};
use gateway_analytics::{Analytics, CardRefused, Fact};
use testkit::run;

use crate::{
    about, answered, card, dated, day, fact, hand_made, holding, label, local, mine, number, rows,
    spring, topic,
};

fn row<const N: usize>(split: Cell, numbers: [i64; N]) -> Vec<Cell> {
    std::iter::once(split).chain(numbers.map(number)).collect()
}

/// Answers to one question, a minute apart, with these results.
fn one_question(results: &[&str]) -> Vec<Fact> {
    let answer = |(minute, result): (usize, &&str)| {
        let number = minute as u128 + 1;
        let when = local(0, 9, minute as i64, 0);
        fact(
            number,
            when,
            vec![topic("question", 1)],
            &format!("result={result}"),
        )
    };
    results.iter().enumerate().map(answer).collect()
}

/// The one number of a card over `period`, or nothing if no row came.
fn figure(facts: &[Fact], measure: &str, period: Period, filters: &[Filter]) -> Option<Cell> {
    let got = answered(&holding(facts), &[card(measure, &[], period, filters)]);
    let rows = got[0].clone().expect("answered");
    rows.first().map(|row| row[0].clone())
}

fn up_to(month: u8, of_month: u8) -> Period {
    Period::new(day(3, 1), day(month, of_month)).expect("a fair period")
}

#[test]
fn share_right_gives_the_right_and_all_answers_beside_it() {
    let engine = holding(&hand_made());
    assert_eq!(
        rows(&engine, "share", &[]),
        [[number(2857), number(2), number(7)]]
    );
    assert_eq!(
        rows(&engine, "share", &["book"]),
        [
            row(about("book", 1), [4000, 2, 5]),
            row(about("book", 2), [0, 0, 2])
        ]
    );
}

#[test]
fn share_right_is_rounded_to_the_nearest() {
    let facts = one_question(&["right", "right", "partly"]);
    let share = figure(&facts, "share", spring(), &[]);
    assert_eq!(share, Some(number(6667)));
}

#[test]
fn share_right_over_time_goes_by_week_and_book() {
    let engine = holding(&hand_made());
    let week = |of_month: (u8, u8), book, numbers: [i64; 3]| {
        let mut cells = vec![dated(of_month.0, of_month.1), about("book", book)];
        cells.extend(numbers.map(number));
        cells
    };
    assert_eq!(
        rows(&engine, "share", &["week", "book"]),
        [
            week((3, 4), 1, [5000, 1, 2]),
            week((3, 4), 2, [0, 0, 2]),
            week((3, 11), 1, [0, 0, 1]),
            week((4, 1), 1, [5000, 1, 2]),
        ]
    );
}

#[test]
fn pace_is_the_mean_time_of_the_questions_that_have_one() {
    let engine = holding(&hand_made());
    assert_eq!(rows(&engine, "pace", &[]), [[number(30_833), number(6)]]);
    assert_eq!(
        rows(&engine, "pace", &["question"]),
        [
            row(about("question", 1), [31_250, 4]),
            row(about("question", 2), [20_000, 1]),
            row(about("question", 3), [40_000, 1]),
        ]
    );
}

#[test]
fn a_question_is_forgotten_when_it_was_right_and_then_is_not() {
    let engine = holding(&hand_made());
    assert_eq!(
        rows(&engine, "lapses", &["question"]),
        [row(about("question", 1), [2])]
    );
    for (results, lapses) in [
        (["right", "wrong", "wrong"], Some(1)),
        (["right", "guess", "unknown"], Some(1)),
        (["guess", "wrong", "partly"], None),
        (["wrong", "right", "guess"], None),
    ] {
        let got = figure(&one_question(&results), "lapses", spring(), &[]);
        assert_eq!(got, lapses.map(number), "{results:?}");
    }
}

#[test]
fn what_a_question_was_known_by_may_lie_before_the_period() {
    let later = Period::new(day(3, 10), day(4, 30)).expect("a fair period");
    let got = figure(&hand_made(), "lapses", later, &[]);
    assert_eq!(got, Some(number(2)));
}

#[test]
fn days_in_a_row_end_on_the_last_day_or_the_one_before() {
    let facts = hand_made();
    let run = |period| figure(&facts, "days-in-a-row", period, &[]);
    assert_eq!(run(up_to(3, 6)), Some(number(3)));
    assert_eq!(run(up_to(4, 2)), Some(number(2)));
    assert_eq!(run(up_to(4, 3)), Some(number(2)));
    assert_eq!(run(up_to(4, 4)), Some(number(0)));
    assert_eq!(
        run(Period::new(day(3, 5), day(3, 6)).expect("fair")),
        Some(number(3))
    );
    let picked = Filter::new(label("practice"), Cell::Label(label("picked")));
    let got = figure(&facts, "days-in-a-row", up_to(3, 6), &[picked]);
    assert_eq!(got, Some(number(2)));
}

#[test]
fn days_in_a_row_are_the_learners_over_a_change_of_clocks() {
    let answer = |number, when| fact(number, when, Vec::new(), "");
    let facts = [
        answer(1, local(26, 23, 30, 60)),
        answer(2, local(27, 23, 30, 120)),
        answer(3, local(28, 0, 30, 120)),
    ];
    let got = figure(&facts, "days-in-a-row", up_to(4, 1), &[]);
    assert_eq!(got, Some(number(3)));
}

#[test]
fn days_in_a_row_cannot_be_split() {
    let asked = card("days-in-a-row", &["book"], spring(), &[]);
    let got = answered(&holding(&hand_made()), &[asked]);
    assert_eq!(got, [Err(CardRefused::UnknownSplit)]);
}

#[test]
fn a_table_past_the_most_rows_is_refused_and_the_rest_answered() {
    let facts: Vec<_> = (1..=1201)
        .map(|id| {
            let about = vec![topic("question", id)];
            fact(id, local(0, 9, 0, 0), about, "active-ms=1000")
        })
        .collect();
    let cards = [["question"].as_slice(), &[]].map(|by| card("pace", by, spring(), &[]));
    let got = answered(&holding(&facts), &cards);
    let whole = vec![vec![number(1000), number(1201)]];
    assert_eq!(got, [Err(CardRefused::TooManyRows), Ok(whole)]);
}

#[test]
fn the_slowest_questions_and_the_past_rounds_are_top_rows() {
    let engine = holding(&hand_made());
    let few = RowCount::new(1).expect("a fair count");
    let slowest = card("pace", &["question"], spring(), &[]).with_top(Top::Most(few));
    let last = card("questions", &["day"], spring(), &[]).with_top(Top::Last(few));
    let tables = run(engine.ask(&mine(), &[slowest, last])).expect("asked");
    let got: Vec<_> = tables
        .iter()
        .map(|table| table.as_ref().expect("answered"))
        .map(|table| {
            (
                table.rows()[0][0].clone(),
                table.rows().len(),
                table.found(),
            )
        })
        .collect();
    assert_eq!(got, [(about("question", 3), 1, 3), (dated(4, 2), 1, 6)]);
}
