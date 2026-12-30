use contract::{Card, Cell, Filter, Period, Timestamp, UtcOffset};
use gateway_analytics::{CardRefused, Fact};

use testkit_shared::{cases, equal};

use crate::asking::{
    Answers, DAY, HOUR, NOON, ask, card, days, every_card, hold, label, made, mine, no_rows,
    sample, some_rows, tables, take, topic, whole,
};
use crate::run::{Case, Engine, Outcome};

pub(crate) fn cases() -> Vec<Case> {
    cases![
        the_days_of_a_period_are_the_learners_and_both_ends_count,
        a_filter_by_topic_keeps_what_is_about_it,
        a_filter_by_label_keeps_what_carries_it,
        every_filter_of_a_card_narrows,
        a_filter_by_the_value_of_a_row_gives_that_row,
        a_filter_the_engine_cannot_read_is_refused,
    ]
}

/// A fact at `at`, on a clock that stands `hours` from UTC.
fn clocked(number: u128, at: i64, hours: i16) -> Fact {
    made(number, |parts| {
        parts.at = Timestamp::from_millis(at);
        parts.offset = UtcOffset::new(hours * 60).expect("a fair offset");
    })
}

/// The first fact is half an hour into 29 February of the learner, the second
/// half an hour before the end of 1 March; in UTC they are a day further out.
async fn the_days_of_a_period_are_the_learners_and_both_ends_count(
    [engine, _]: [Engine; 2],
) -> Outcome {
    let midnight = NOON - 12 * HOUR;
    let first = clocked(1, midnight + HOUR / 2 - 2 * HOUR, 2);
    let last = clocked(2, midnight + 2 * DAY - HOUR / 2 + 2 * HOUR, -2);
    take(&engine, &[first, last]).await?;
    for (from, to) in [((2, 29), (3, 1)), ((2, 29), (2, 29)), ((3, 1), (3, 1))] {
        let got = tables(&engine, mine(), days(from, to), &[]).await?;
        some_rows(&got, &format!("from {from:?} to {to:?}"))?;
        dated_within(&engine, days(from, to), &got)?;
    }
    for outside in [(2, 28), (3, 2)] {
        let got = tables(&engine, mine(), days(outside, outside), &[]).await?;
        let counted = without_the_run(&engine, days(outside, outside), got)?;
        no_rows(&counted, &format!("on {outside:?}"))?;
    }
    Ok(())
}

/// The answers to [`every_card`] but for the run of days, which the days
/// before a period reach.
fn without_the_run(engine: &Engine, period: Period, got: Answers) -> Result<Answers, String> {
    let cards = every_card(engine, period, &[])?;
    let counted = |(card, _): &(Card, _)| card.measure().as_str() != "days-in-a-row";
    Ok(cards
        .into_iter()
        .zip(got)
        .filter(counted)
        .map(|(_, got)| got)
        .collect())
}

/// Holds when every day that a split names is a day of the period.
fn dated_within(engine: &Engine, period: Period, got: &Answers) -> Outcome {
    let cards = every_card(engine, period, &[])?;
    let held = period.first()..=period.last();
    let strayed = cards.iter().zip(got).any(|(card, got)| {
        let rows = got.iter().flat_map(|table| table.rows());
        let mut split_cells = rows.flat_map(|row| row.iter().take(card.splits().len()));
        split_cells.any(|cell| matches!(cell, Cell::Day(day) if !held.contains(day)))
    });
    hold(!strayed, &format!("a day outside {period:?} is named"))
}

/// Holds when the cards with `filters` over all facts answer as the cards with
/// none over the facts that `keeps` picks.
async fn narrows(
    [all, only]: &[Engine; 2],
    filters: &[Filter],
    keeps: impl Fn(&Fact) -> bool,
) -> Outcome {
    let facts = sample();
    let kept: Vec<_> = facts.iter().filter(|fact| keeps(fact)).cloned().collect();
    take(all, &facts).await?;
    take(only, &kept).await?;
    let narrowed = tables(all, mine(), whole(), filters).await?;
    let plain = tables(only, mine(), whole(), &[]).await?;
    some_rows(&narrowed, &format!("for {filters:?}"))?;
    let accepted = narrowed.iter().zip(plain);
    let (got, want): (Answers, Answers) = accepted
        .filter(|(narrowed, _)| narrowed.is_ok())
        .map(|(narrowed, plain)| (narrowed.clone(), plain))
        .unzip();
    Ok(equal(&got, &want, &format!("narrowed by {filters:?}"))?)
}

fn by(split: &str, value: Cell) -> Filter {
    Filter::new(label(split), value)
}

fn about(number: u128) -> Filter {
    by("book", Cell::Topic(topic("book", number)))
}

fn named(split: &str, value: &str) -> Filter {
    by(split, Cell::Label(label(value)))
}

async fn a_filter_by_topic_keeps_what_is_about_it(engines: [Engine; 2]) -> Outcome {
    let book = topic("book", 1);
    narrows(&engines, &[about(1)], |fact| fact.about().contains(&book)).await?;
    let none = tables(&engines[0], mine(), whole(), &[about(9)]).await?;
    no_rows(&none, "about a book that no fact is about")
}

async fn a_filter_by_label_keeps_what_carries_it(engines: [Engine; 2]) -> Outcome {
    let (kind, cloze) = (label("type"), label("cloze"));
    let carried = |fact: &Fact| fact.label(&kind) == Some(&cloze);
    narrows(&engines, &[named("type", "cloze")], carried).await?;
    let none = tables(&engines[0], mine(), whole(), &[named("type", "typed")]).await?;
    no_rows(&none, "of a type that no fact has")?;
    let practised = named("practice", "picked");
    let picked = tables(&engines[0], mine(), whole(), &[practised]).await?;
    some_rows(&picked, "of the practice of two facts")
}

async fn every_filter_of_a_card_narrows(engines: [Engine; 2]) -> Outcome {
    let (book, practice) = (topic("book", 1), label("picked"));
    let filters = [about(1), named("practice", "picked")];
    narrows(&engines, &filters, |fact| {
        fact.about().contains(&book) && *fact.practice() == practice
    })
    .await
}

/// The period starts on a Thursday, so that a split by week or month has a row
/// named by its first day.
async fn a_filter_by_the_value_of_a_row_gives_that_row([engine, _]: [Engine; 2]) -> Outcome {
    take(&engine, &sample()).await?;
    let period = days((2, 29), (3, 31));
    for measure in engine.catalogue() {
        for split in &measure.splits {
            let split_by = card(&measure, std::slice::from_ref(split), period, &[])?;
            let rows = ask(&engine, mine(), &[split_by]).await?;
            let rows = rows.iter().flatten().flat_map(|table| table.rows());
            for row in rows.filter_map(|row| row.split_first()) {
                let pressed = Filter::new(split.clone(), row.0.clone());
                let narrowed = card(&measure, &[], period, std::slice::from_ref(&pressed))?;
                let got = ask(&engine, mine(), &[narrowed]).await?;
                let got: Vec<_> = got
                    .iter()
                    .flatten()
                    .flat_map(|table| table.rows())
                    .collect();
                let same_row = got.len() == 1 && got[0] == row.1;
                hold(same_row, &format!("{pressed:?} of {row:?} gave {got:?}"))?;
            }
        }
    }
    Ok(())
}

async fn a_filter_the_engine_cannot_read_is_refused([engine, _]: [Engine; 2]) -> Outcome {
    take(&engine, &sample()).await?;
    let measures = engine.catalogue();
    for measure in &measures {
        let mut filters = vec![by("no-such-split", Cell::Nothing)];
        let splits = measure.splits.iter();
        filters.extend(splits.map(|split| Filter::new(split.clone(), Cell::Number(-1))));
        for filter in filters {
            let narrowed = card(measure, &[], whole(), std::slice::from_ref(&filter))?;
            let got = ask(&engine, mine(), &[narrowed]).await?;
            let refused = got.first() == Some(&Err(CardRefused::UnfitFilter));
            hold(refused, &format!("{filter:?} gave {got:?}"))?;
        }
    }
    Ok(())
}
