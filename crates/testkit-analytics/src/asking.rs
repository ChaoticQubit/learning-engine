use std::collections::BTreeMap;

use contract::{
    Card, Cell, Day, Filter, Label, Measure, Period, Scope, Table, Timestamp, UtcOffset,
};
use gateway_analytics::{CardRefused, Fact, MOST_CARDS, NewFact};
use testkit_shared::id;
pub(crate) use testkit_shared::{label, mine, scope, topic};

use crate::run::{Engine, Outcome};

pub(crate) const HOUR: i64 = 3_600_000;
pub(crate) const DAY: i64 = 24 * HOUR;
/// Noon UTC of 2024-02-29.
pub(crate) const NOON: i64 = 1_709_208_000_000;

pub(crate) type Answers = Vec<Result<Table, CardRefused>>;

/// An answer of mine at noon of 2024-02-29, right, due today, about book 1,
/// changed by `change`.
pub(crate) fn made(number: u128, change: impl FnOnce(&mut NewFact)) -> Fact {
    let mut parts = NewFact {
        id: id(number),
        scope: mine(),
        at: Timestamp::from_millis(NOON),
        offset: UtcOffset::new(0).expect("no offset"),
        what: label("answered"),
        practice: label("due"),
        about: vec![topic("book", 1), topic("question", number)],
        labels: BTreeMap::from([
            (label("type"), label("choice")),
            (label("result"), label("right")),
        ]),
        numbers: BTreeMap::from([(label("active-ms"), 1000), (label("changes"), 1)]),
    };
    change(&mut parts);
    Fact::new(parts).expect("a fair fact")
}

/// Three answers of three days, two books, two practices and two types.
pub(crate) fn sample() -> Vec<Fact> {
    let second = made(2, |parts| {
        parts.at = Timestamp::from_millis(NOON + DAY);
        parts.practice = label("picked");
        parts.about = vec![topic("book", 2), topic("question", 2)];
        parts.labels.insert(label("type"), label("cloze"));
        parts.labels.insert(label("result"), label("wrong"));
        parts.numbers.insert(label("active-ms"), 20_000);
    });
    let third = made(3, |parts| {
        parts.at = Timestamp::from_millis(NOON + 2 * DAY);
        parts.practice = label("picked");
        parts.numbers.insert(label("active-ms"), 300_000);
    });
    vec![made(1, |_| {}), second, third]
}

pub(crate) fn days(first: (u8, u8), last: (u8, u8)) -> Period {
    let day = |(month, of_month)| Day::new(2024, month, of_month).expect("a real day");
    Period::new(day(first), day(last)).expect("a fair period")
}

/// February and March of 2024, which hold every fact of these cases.
pub(crate) fn whole() -> Period {
    days((2, 1), (3, 31))
}

pub(crate) async fn take(engine: &Engine, facts: &[Fact]) -> Outcome {
    engine.take(facts).await.map_err(|error| error.to_string())
}

pub(crate) async fn forget(engine: &Engine, scope: Scope) -> Outcome {
    let forgot = engine.forget(&scope).await;
    forgot.map_err(|error| error.to_string())
}

/// One answer for each card, however many cards there are in one call.
pub(crate) async fn ask(engine: &Engine, scope: Scope, cards: &[Card]) -> Result<Answers, String> {
    let got = engine.ask(&scope, cards).await;
    let got = got.map_err(|error| error.to_string())?;
    if got.len() != cards.len() {
        return Err(format!("{} answers for {} cards", got.len(), cards.len()));
    }
    Ok(got)
}

pub(crate) fn card(
    measure: &Measure,
    splits: &[Label],
    period: Period,
    filters: &[Filter],
) -> Result<Card, String> {
    let made = Card::new(
        measure.id.clone(),
        splits.to_vec(),
        period,
        filters.to_vec(),
    );
    made.map_err(|error| error.to_string())
}

/// Every measure of the engine, whole and by each of its splits.
pub(crate) fn every_card(
    engine: &Engine,
    period: Period,
    filters: &[Filter],
) -> Result<Vec<Card>, String> {
    let mut cards = Vec::new();
    for measure in engine.catalogue() {
        cards.push(card(&measure, &[], period, filters)?);
        for split in &measure.splits {
            cards.push(card(
                &measure,
                std::slice::from_ref(split),
                period,
                filters,
            )?);
        }
    }
    Ok(cards)
}

/// The answers to [`every_card`]. Only a card with a filter may be refused,
/// and only as one that the measure cannot be narrowed by.
pub(crate) async fn tables(
    engine: &Engine,
    scope: Scope,
    period: Period,
    filters: &[Filter],
) -> Result<Answers, String> {
    let cards = every_card(engine, period, filters)?;
    let mut answers = Vec::new();
    for some in cards.chunks(MOST_CARDS) {
        answers.extend(ask(engine, scope, some).await?);
    }
    let unfit = |why| why == CardRefused::UnfitFilter && !filters.is_empty();
    let refused = answers.iter().filter_map(|answer| answer.as_ref().err());
    match refused.copied().find(|&why| !unfit(why)) {
        Some(why) => Err(format!("a card of the catalogue was refused: {why}")),
        None => Ok(answers),
    }
}

fn has_rows(answer: &Result<Table, CardRefused>) -> bool {
    answer.as_ref().is_ok_and(|table| !table.rows().is_empty())
}

pub(crate) fn hold(holds: bool, what: &str) -> Outcome {
    if holds {
        return Ok(());
    }
    Err(what.to_owned())
}

pub(crate) fn some_rows(answers: &Answers, what: &str) -> Outcome {
    hold(answers.iter().any(has_rows), &format!("no row {what}"))
}

pub(crate) fn no_rows(answers: &Answers, what: &str) -> Outcome {
    hold(!answers.iter().any(has_rows), &format!("a row {what}"))
}

pub(crate) fn measure(engine: &Engine, id: &str) -> Result<Measure, String> {
    let found = engine
        .catalogue()
        .into_iter()
        .find(|measure| measure.id == label(id));
    found.ok_or_else(|| format!("no measure {id}"))
}

pub(crate) fn number(cell: Option<&Cell>) -> Option<i64> {
    match cell {
        Some(Cell::Number(number)) => Some(*number),
        _ => None,
    }
}
