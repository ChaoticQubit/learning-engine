use std::time::{Duration, Instant};

use analytics_local::LocalAnalytics;
use contract::{Card, Cell, Day, Filter, Period, RowCount, Top, Topic};
use gateway_analytics::{Analytics, CardRefused, Fact};
use testkit::run;
use testkit_analytics::resident_kib;

use crate::{answered, card, fact, label, local, number, topic};

const DAYS: i64 = 366;
const A_DAY: i64 = 60;
const QUESTIONS: i64 = 1_100;
const ASKS: usize = 50;
/// Days from 2024-03-04 back to 2024-01-01.
const NEW_YEAR: i64 = -63;

/// The answer at `place` of a day, in rounds of twenty over three books.
fn answer(day: i64, place: i64) -> Fact {
    let number = day * A_DAY + place;
    let round = day * 3 + place / 20;
    let question = (number * 7) % QUESTIONS;
    let id = |number: i64| number as u128;
    let about: Vec<Topic> = vec![
        topic("book", id(question % 3)),
        topic("chapter", id(question % 30)),
        topic("section", id(question % 90)),
        topic("question", id(question)),
        topic("round", id(round)),
    ];
    let results = [
        "right", "right", "right", "guess", "partly", "wrong", "unknown",
    ];
    let types = ["choice", "blank", "typed"];
    let practices = ["due", "picked", "marks", "test"];
    let words = format!(
        "{} type={} result={} active-ms={}",
        practices[(round % 4) as usize],
        types[(question % 3) as usize],
        results[(number % 11 % 7) as usize],
        3_000 + number % 90_000,
    );
    let when = local(NEW_YEAR + day, 7 + place % 3 * 5, place, 60);
    fact(id(number), when, about, &words)
}

fn a_year() -> LocalAnalytics {
    let engine = LocalAnalytics::default();
    for day in 0..DAYS {
        let facts: Vec<_> = (0..A_DAY).map(|place| answer(day, place)).collect();
        run(engine.take(&facts)).expect("taken");
    }
    engine
}

fn year(year: u16) -> Period {
    let day = |month, of_month| Day::new(year, month, of_month).expect("a real day");
    Period::new(day(1, 1), day(12, 31)).expect("a fair period")
}

/// Every card of the dashboard over a year, with the figures of the year
/// before.
fn dashboard() -> Vec<Card> {
    let figures = ["time", "questions", "share", "days-in-a-row"];
    let mut cards: Vec<_> = [2024, 2023]
        .into_iter()
        .flat_map(|of| figures.map(|measure| card(measure, &[], year(of), &[])))
        .collect();
    let graphs: [(&str, &[&str]); 18] = [
        ("time", &["week", "practice"]),
        ("time", &["week", "book"]),
        ("questions", &["result"]),
        ("share", &["week", "book"]),
        ("time", &["day"]),
        ("time", &["weekday", "hour"]),
        ("time", &["round"]),
        ("time", &["round", "practice"]),
        ("time", &["book"]),
        ("share", &["book"]),
        ("share", &["chapter"]),
        ("share", &["section"]),
        ("share", &["type"]),
        ("share", &["practice"]),
        ("questions", &["change"]),
        ("questions", &["length"]),
        ("pace", &["question"]),
        ("lapses", &["question"]),
    ];
    cards.extend(graphs.map(|(measure, splits)| few(card(measure, splits, year(2024), &[]))));
    cards
}

/// The card with only the rows its place on the dashboard shows: the past
/// sessions, the slowest questions and those forgotten most.
fn few(card: Card) -> Card {
    let count = |rows| RowCount::new(rows).expect("a fair count");
    let splits: Vec<_> = card.splits().iter().map(|split| split.as_str()).collect();
    let top = match (card.measure().as_str(), &splits[..]) {
        ("time", ["round", "practice"]) => Top::Last(count(20)),
        ("pace", ["question"]) => Top::Most(count(4)),
        ("lapses", ["question"]) => Top::Most(count(5)),
        _ => return card,
    };
    card.with_top(top)
}

/// The dashboard after a press on one part of the ring of results.
fn narrowed() -> Vec<Card> {
    let pressed = Filter::new(label("result"), Cell::Label(label("wrong")));
    remade(None, std::slice::from_ref(&pressed))
}

/// The dashboard over the last month, so that almost every fact lies before
/// the period.
fn december(filters: &[Filter]) -> Vec<Card> {
    let day = |of_month| Day::new(2024, 12, of_month).expect("a real day");
    let month = Period::new(day(1), day(31)).expect("a fair period");
    remade(Some(month), filters)
}

/// The cards of the dashboard with these filters, over `period` if one is
/// given.
fn remade(period: Option<Period>, filters: &[Filter]) -> Vec<Card> {
    let again = |plain: Card| {
        let splits = plain.splits().to_vec();
        let over = period.unwrap_or_else(|| plain.period());
        let asked = Card::new(plain.measure().clone(), splits, over, filters.to_vec());
        let asked = asked.expect("a fair card");
        plain.top().map_or(asked.clone(), |top| asked.with_top(top))
    };
    dashboard().into_iter().map(again).collect()
}

#[test]
#[ignore = "a measurement, run alone and in release"]
fn a_year_of_practice_fills_the_dashboard() {
    let empty = resident_kib();
    let started = Instant::now();
    let engine = a_year();
    let taking = started.elapsed();
    let held = resident_kib() - empty;

    let cards = dashboard();
    let all = vec![vec![number(DAYS * A_DAY)]];
    let asked = asking(&engine, &cards, |got| {
        assert_eq!(got[1], Ok(all.clone()), "a fact was not counted");
    });
    let pressed = asking(&engine, &narrowed(), |_| {});
    let month = asking(&engine, &december(&[]), |_| {});
    let filters = [Filter::new(label("practice"), Cell::Label(label("test")))];
    let pressed_month = asking(&engine, &december(&filters), |_| {});

    println!(
        "facts {} cards {} taking {taking:?} held {held} KiB ask {asked} narrowed {pressed} december {month} narrowed {pressed_month}",
        DAYS * A_DAY,
        cards.len(),
    );
}

/// The best, middle and worst time of [`ASKS`] asks of the cards.
fn asking(
    engine: &LocalAnalytics,
    cards: &[Card],
    check: impl Fn(&[Result<Vec<Vec<Cell>>, CardRefused>]),
) -> String {
    let mut asks: Vec<Duration> = (0..ASKS)
        .map(|_| {
            let started = Instant::now();
            let got = answered(engine, cards);
            let took = started.elapsed();
            assert!(got.iter().all(Result::is_ok), "a card was refused");
            check(&got);
            took
        })
        .collect();
    asks.sort_unstable();
    format!(
        "best {:?} median {:?} worst {:?}",
        asks[0],
        asks[ASKS / 2],
        asks[ASKS - 1]
    )
}
