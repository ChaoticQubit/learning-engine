use contract::{Cell, Filter, Period};

use crate::{
    about, answered, card, dated, day, fact, hand_made, holding, label, local, named, number, rows,
    spring, topic,
};

fn counted(split: &str) -> Vec<Vec<Cell>> {
    rows(&holding(&hand_made()), "questions", &[split])
}

fn pairs<const N: usize>(pairs: [(Cell, i64); N]) -> Vec<Vec<Cell>> {
    pairs
        .into_iter()
        .map(|(cell, count)| vec![cell, number(count)])
        .collect()
}

#[test]
fn every_split_is_listed() {
    let engine = holding(&[]);
    let measures = gateway_analytics::Analytics::catalogue(&engine);
    let names: Vec<_> = measures[0]
        .splits
        .iter()
        .map(|split| split.as_str())
        .collect();
    let all = [
        "day", "week", "month", "weekday", "hour", "book", "chapter", "section", "question",
        "round", "practice", "type", "result", "change", "length",
    ];
    assert_eq!(names, all);
}

#[test]
fn a_week_starts_on_monday_and_a_month_on_its_first_day() {
    assert_eq!(
        counted("week"),
        pairs([(dated(3, 4), 4), (dated(3, 11), 1), (dated(4, 1), 2)])
    );
    assert_eq!(
        counted("month"),
        pairs([(dated(3, 1), 5), (dated(4, 1), 2)])
    );
}

#[test]
fn weekdays_and_hours_are_those_of_the_learners_clock() {
    let by = |first, second, count| vec![number(first), number(second), number(count)];
    assert_eq!(
        rows(&holding(&hand_made()), "questions", &["weekday", "hour"]),
        [
            by(0, 8, 2),
            by(0, 10, 2),
            by(1, 8, 1),
            by(1, 23, 1),
            by(2, 0, 1),
        ]
    );
}

#[test]
fn a_fact_without_the_topic_of_a_split_is_in_a_row_of_nothing() {
    let book = |id| about("book", id);
    assert_eq!(counted("book"), pairs([(book(1), 5), (book(2), 2)]));
    let chapter = about("chapter", 1);
    assert_eq!(
        counted("chapter"),
        pairs([(Cell::Nothing, 2), (chapter, 5)])
    );
    let section = |id| about("section", id);
    assert_eq!(
        counted("section"),
        pairs([(Cell::Nothing, 2), (section(1), 4), (section(2), 1)])
    );
    let question = |id| about("question", id);
    assert_eq!(
        counted("question"),
        pairs([(question(1), 4), (question(2), 1), (question(3), 2)])
    );
    let round = |id| about("round", id);
    assert_eq!(
        counted("round"),
        pairs([
            (round(1), 2),
            (round(2), 2),
            (round(3), 1),
            (round(4), 1),
            (round(5), 1)
        ])
    );
}

#[test]
fn a_filter_by_topic_keeps_the_row_of_that_topic() {
    let nested = vec![topic("section", 1), topic("section", 2)];
    let engine = holding(&[fact(1, local(0, 8, 0, 0), nested, "result=right")]);
    let section = |id| about("section", id);
    let row = pairs([(section(1), 1)]);
    assert_eq!(rows(&engine, "questions", &["section"]), row);
    let within = |id| Filter::new(label("section"), section(id));
    let cards = [vec![within(1)], vec![within(2)], vec![within(1), within(2)]]
        .map(|filters| card("questions", &["section"], spring(), &filters));
    assert_eq!(answered(&engine, &cards), [Ok(row), Ok(vec![]), Ok(vec![])]);
}

#[test]
fn types_and_results_are_the_labels_of_the_facts() {
    let types = pairs([(named("choice"), 6), (named("typed"), 1)]);
    assert_eq!(counted("type"), types);
    assert_eq!(
        counted("result"),
        pairs([
            (named("guess"), 1),
            (named("partly"), 1),
            (named("right"), 2),
            (named("unknown"), 1),
            (named("wrong"), 2)
        ])
    );
}

#[test]
fn only_a_changed_answer_is_in_the_split_of_changes() {
    assert_eq!(
        counted("change"),
        pairs([(named("right-to-wrong"), 1), (named("wrong-to-right"), 1)])
    );
}

#[test]
fn a_length_is_the_lower_end_of_its_step_in_seconds() {
    let steps = [(0, 1), (15, 2), (30, 2), (60, 1)];
    assert_eq!(
        counted("length"),
        pairs(steps.map(|(from, count)| (number(from), count)))
    );
}

#[test]
fn a_week_or_month_that_the_period_cuts_is_named_by_its_first_day_held() {
    let engine = holding(&hand_made());
    let period = Period::new(day(3, 6), day(3, 31)).expect("a fair period");
    let cards = ["week", "month"].map(|split| card("questions", &[split], period, &[]));
    let got = answered(&engine, &cards);
    assert_eq!(got[0], Ok(pairs([(dated(3, 6), 1), (dated(3, 11), 1)])));
    assert_eq!(got[1], Ok(pairs([(dated(3, 6), 2)])));
}
