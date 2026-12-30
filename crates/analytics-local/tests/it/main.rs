mod measures;
mod speed;
mod splits;

use std::collections::BTreeMap;
use std::sync::Arc;

use analytics_local::LocalAnalytics;
use contract::{Card, Cell, Day, Filter, Period, Timestamp, Topic, UtcOffset};
use gateway_analytics::{Analytics, CardRefused, Fact, NewFact};
use testkit::run;
use testkit_analytics::check_engine;
use testkit_shared::id;
pub(crate) use testkit_shared::{label, mine, topic};

const MINUTE: i64 = 60_000;
/// Midnight UTC of Monday 2024-03-04.
const MONDAY: i64 = 1_709_510_400_000;

type Rows = Vec<Vec<Cell>>;

/// The moment a clock that is `offset` minutes ahead of UTC shows `hour` and
/// `minute`, `days` after 2024-03-04.
fn local(days: i64, hour: i64, minute: i64, offset: i16) -> (Timestamp, UtcOffset) {
    let shown = MONDAY + ((days * 24 + hour) * 60 + minute) * MINUTE;
    let at = shown - i64::from(offset) * MINUTE;
    let offset = UtcOffset::new(offset).expect("a fair offset");
    (Timestamp::from_millis(at), offset)
}

/// A fact written as words: `name=text` is a label, `name=number` a number,
/// `what=text` what was done, and a word alone the kind of practice.
fn fact(number: u128, when: (Timestamp, UtcOffset), about: Vec<Topic>, words: &str) -> Fact {
    let mut parts = NewFact {
        id: id(number),
        scope: mine(),
        at: when.0,
        offset: when.1,
        what: label("answered"),
        practice: label("due"),
        about,
        labels: BTreeMap::new(),
        numbers: BTreeMap::new(),
    };
    for word in words.split_whitespace() {
        say(&mut parts, word);
    }
    Fact::new(parts).expect("a fair fact")
}

fn say(parts: &mut NewFact, word: &str) {
    let Some((name, value)) = word.split_once('=') else {
        parts.practice = label(word);
        return;
    };
    if name == "what" {
        parts.what = label(value);
    } else if let Ok(value) = value.parse() {
        parts.numbers.insert(label(name), value);
    } else {
        parts.labels.insert(label(name), label(value));
    }
}

fn in_section(section: u128, question: u128, round: u128) -> Vec<Topic> {
    vec![
        topic("book", 1),
        topic("chapter", 1),
        topic("section", section),
        topic("question", question),
        topic("round", round),
    ]
}

fn in_book_two() -> Vec<Topic> {
    vec![topic("book", 2), topic("question", 3), topic("round", 2)]
}

/// Seven answers and one page read. Their sums are worked out by hand in the
/// tests that use them.
fn hand_made() -> Vec<Fact> {
    let mut facts = first_week();
    facts.extend(later());
    facts
}

fn first_week() -> Vec<Fact> {
    let [first, second] = [in_section(1, 1, 1), in_section(2, 2, 1)];
    vec![
        fact(
            1,
            local(0, 10, 0, 120),
            first,
            "type=choice result=right active-ms=10000",
        ),
        fact(
            2,
            local(0, 10, 1, 120),
            second,
            "type=typed result=wrong active-ms=20000 solution-ms=5000",
        ),
        fact(
            3,
            local(1, 23, 30, 120),
            in_book_two(),
            "picked type=choice result=guess active-ms=40000",
        ),
        fact(
            4,
            local(2, 0, 30, 120),
            in_book_two(),
            "picked type=choice result=wrong change=right-to-wrong active-ms=0",
        ),
        fact(
            7,
            local(0, 10, 5, 120),
            vec![topic("book", 1)],
            "what=read active-ms=60000",
        ),
    ]
}

fn later() -> Vec<Fact> {
    let again = |round| in_section(1, 1, round);
    vec![
        fact(
            5,
            local(7, 8, 0, 120),
            again(3),
            "type=choice result=partly active-ms=70000",
        ),
        fact(
            6,
            local(28, 8, 0, 180),
            again(4),
            "test type=choice result=right change=wrong-to-right active-ms=15000",
        ),
        fact(
            8,
            local(29, 8, 0, 180),
            again(5),
            "test type=choice result=unknown active-ms=30000",
        ),
    ]
}

fn holding(facts: &[Fact]) -> LocalAnalytics {
    let engine = LocalAnalytics::default();
    run(engine.take(facts)).expect("taken");
    engine
}

fn day(month: u8, of_month: u8) -> Day {
    Day::new(2024, month, of_month).expect("a real day")
}

fn spring() -> Period {
    Period::new(day(3, 1), day(4, 30)).expect("a fair period")
}

fn card(measure: &str, splits: &[&str], period: Period, filters: &[Filter]) -> Card {
    let splits = splits.iter().map(|split| label(split)).collect();
    Card::new(label(measure), splits, period, filters.to_vec()).expect("a fair card")
}

fn answered(engine: &LocalAnalytics, cards: &[Card]) -> Vec<Result<Rows, CardRefused>> {
    let got = run(engine.ask(&mine(), cards)).expect("asked");
    let rows = |table: contract::Table| table.rows().to_vec();
    got.into_iter().map(|got| got.map(rows)).collect()
}

/// The rows of one card over the spring of 2024.
fn rows(engine: &LocalAnalytics, measure: &str, splits: &[&str]) -> Rows {
    let got = answered(engine, &[card(measure, splits, spring(), &[])]);
    got[0].clone().expect("answered")
}

/// The cell of a split by a topic.
fn about(kind: &str, id: u128) -> Cell {
    let Topic { kind, id } = topic(kind, id);
    Cell::Topic(Topic { kind, id })
}

fn number(value: i64) -> Cell {
    Cell::Number(value)
}

fn dated(month: u8, of_month: u8) -> Cell {
    Cell::Day(day(month, of_month))
}

fn named(name: &str) -> Cell {
    Cell::Label(label(name))
}

#[test]
fn the_engine_passes_the_shared_set() {
    assert_eq!(
        run(check_engine(|| Arc::new(LocalAnalytics::default()))),
        Ok(())
    );
}

#[test]
fn time_is_the_time_on_questions_solutions_and_pages() {
    let engine = holding(&hand_made());
    assert_eq!(rows(&engine, "time", &[]), [[number(250_000)]]);
    assert_eq!(
        rows(&engine, "time", &["day"]),
        [
            [dated(3, 4), number(95_000)],
            [dated(3, 5), number(40_000)],
            [dated(3, 11), number(70_000)],
            [dated(4, 1), number(15_000)],
            [dated(4, 2), number(30_000)],
        ]
    );
    assert_eq!(
        rows(&engine, "time", &["practice"]),
        [
            [named("due"), number(165_000)],
            [named("picked"), number(40_000)],
            [named("test"), number(45_000)],
        ]
    );
}

#[test]
fn a_question_counts_on_the_learners_day_with_or_without_a_time() {
    let engine = holding(&hand_made());
    assert_eq!(rows(&engine, "questions", &[]), [[number(7)]]);
    assert_eq!(
        rows(&engine, "questions", &["day", "practice"]),
        [
            [dated(3, 4), named("due"), number(2)],
            [dated(3, 5), named("picked"), number(1)],
            [dated(3, 6), named("picked"), number(1)],
            [dated(3, 11), named("due"), number(1)],
            [dated(4, 1), named("test"), number(1)],
            [dated(4, 2), named("test"), number(1)],
        ]
    );
}

#[test]
fn a_filter_the_engine_cannot_read_is_refused_and_the_rest_answered() {
    let engine = holding(&hand_made());
    let by = |name: &str, value: &str| Filter::new(label(name), named(value));
    let asked = |filter| card("questions", &[], spring(), &[filter]);
    let got = answered(
        &engine,
        &[asked(by("hour", "noon")), asked(by("type", "typed"))],
    );
    assert_eq!(
        got,
        [Err(CardRefused::UnfitFilter), Ok(vec![vec![number(1)]])]
    );
}

#[test]
fn a_filter_takes_the_value_of_any_split() {
    let engine = holding(&hand_made());
    let cases = [
        ("weekday", Cell::Number(0), 4),
        ("hour", Cell::Number(8), 3),
        ("length", Cell::Number(15), 2),
        ("week", dated(3, 6), 4),
        ("month", dated(4, 30), 2),
        ("chapter", Cell::Nothing, 2),
    ];
    for (split, value, questions) in cases {
        let filter = Filter::new(label(split), value);
        let got = answered(&engine, &[card("questions", &[], spring(), &[filter])]);
        assert_eq!(got, [Ok(vec![vec![number(questions)]])], "{split}");
    }
}
