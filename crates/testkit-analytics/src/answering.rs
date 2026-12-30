use std::collections::BTreeSet;

use contract::{Card, Cell, Filter, Label, Measure, Shape, Table, Unit};
use gateway_analytics::{CardRefused, MOST_CARDS};

use testkit_shared::{cases, equal};

use crate::asking::{
    ask, card, days, every_card, hold, label, mine, no_rows, sample, tables, take, topic, whole,
};
use crate::run::{Case, Engine, Outcome};

pub(crate) fn cases() -> Vec<Case> {
    cases![
        a_refused_card_leaves_the_others_answered,
        cards_past_the_most_are_refused,
        every_measure_fits_each_of_its_splits,
        no_facts_give_tables_with_no_rows,
        each_card_of_one_call_answers_as_it_does_alone,
        a_card_of_two_splits_has_a_column_for_each,
    ]
}

fn first_measure(engine: &Engine) -> Result<Measure, String> {
    let first = engine.catalogue().into_iter().next();
    first.ok_or_else(|| "the catalogue is empty".to_owned())
}

async fn a_refused_card_leaves_the_others_answered([engine, _]: [Engine; 2]) -> Outcome {
    take(&engine, &sample()).await?;
    let measure = first_measure(&engine)?;
    let unknown = Measure {
        id: label("no-such-measure"),
        ..measure.clone()
    };
    let good = card(&measure, &[], whole(), &[])?;
    let mut cards = vec![good.clone(), card(&unknown, &[], whole(), &[])?];
    let mut refusals = vec![CardRefused::UnknownMeasure];
    cards.push(card(&measure, &[label("no-such-split")], whole(), &[])?);
    refusals.push(CardRefused::UnknownSplit);
    if let Some(split) = measure.splits.first() {
        let twice = [split.clone(), split.clone()];
        cards.push(card(&measure, &twice, whole(), &[])?);
        refusals.push(CardRefused::RepeatedSplit);
    }
    cards.push(good);

    let got = ask(&engine, mine(), &cards).await?;
    let refused: Vec<_> = got.iter().map(|got| got.as_ref().err().copied()).collect();
    let mut want = vec![None];
    want.extend(refusals.into_iter().map(Some));
    want.push(None);
    hold(
        refused == want,
        &format!("expected {want:?}, got {refused:?}"),
    )
}

async fn cards_past_the_most_are_refused([engine, _]: [Engine; 2]) -> Outcome {
    let one = card(&first_measure(&engine)?, &[], whole(), &[])?;
    let got = ask(&engine, mine(), &vec![one; MOST_CARDS + 2]).await?;
    let (answered, past) = got.split_at(MOST_CARDS);
    hold(answered.iter().all(Result::is_ok), "a card was refused")?;
    hold(
        past.iter()
            .all(|got| *got == Err(CardRefused::TooManyCards)),
        "a card past the most was not refused as one too many",
    )
}

/// Whether the columns and cells are those the card and its measure ask for.
fn fits(card: &Card, measure: &Measure, table: &Table) -> bool {
    let splits = card.splits();
    let named = |(at, split): (usize, &Label)| {
        table
            .columns()
            .get(at)
            .is_some_and(|column| column.name == *split)
    };
    let valued = table
        .columns()
        .get(splits.len())
        .is_some_and(|column| column.name == measure.id && column.unit == Some(measure.unit));
    if !valued || !splits.iter().enumerate().all(named) {
        return false;
    }
    let number =
        |row: &Vec<Cell>| matches!(row.get(splits.len()), Some(Cell::Number(_) | Cell::Nothing));
    let dated = |row: &Vec<Cell>| {
        let mut split_cells = splits.iter().zip(row);
        split_cells.all(|(split, cell)| split.as_str() != "day" || matches!(cell, Cell::Day(_)))
    };
    let mut keys = Vec::new();
    table.rows().iter().all(|row| {
        let key = row.get(..splits.len());
        let new = !keys.contains(&key);
        keys.push(key);
        new && number(row) && dated(row)
    })
}

fn drawable(measure: &Measure) -> bool {
    let shaped = !measure.shapes.is_empty() && !measure.shapes.contains(&Shape::Unknown);
    measure.unit != Unit::Unknown && shaped
}

async fn every_measure_fits_each_of_its_splits([engine, _]: [Engine; 2]) -> Outcome {
    let catalogue = engine.catalogue();
    let ids: BTreeSet<_> = catalogue.iter().map(|measure| &measure.id).collect();
    hold(!catalogue.is_empty(), "the catalogue is empty")?;
    hold(ids.len() == catalogue.len(), "two measures share an id")?;
    hold(
        catalogue.iter().all(drawable),
        "a measure has no shape or an unknown unit",
    )?;
    take(&engine, &sample()).await?;
    let cards = every_card(&engine, whole(), &[])?;
    let got = tables(&engine, mine(), whole(), &[]).await?;
    for (card, got) in cards.iter().zip(&got) {
        let measure = catalogue
            .iter()
            .find(|measure| measure.id == *card.measure());
        let fitting = measure
            .zip(got.as_ref().ok())
            .is_some_and(|(measure, table)| fits(card, measure, table));
        hold(fitting, &format!("{card:?} gave {got:?}"))?;
    }
    let rows = got.iter().flatten().any(|table| !table.rows().is_empty());
    hold(rows, "three facts changed no table")
}

async fn no_facts_give_tables_with_no_rows([empty, full]: [Engine; 2]) -> Outcome {
    let got = tables(&empty, mine(), whole(), &[]).await?;
    no_rows(&got, "with no facts")?;
    take(&full, &sample()).await?;
    let quiet = tables(&full, mine(), days((3, 20), (3, 25)), &[]).await?;
    no_rows(&quiet, "in days with no facts")?;
    let none = ask(&full, mine(), &[]).await?;
    hold(none.is_empty(), "an answer to no card")
}

/// Cards over other days and other topics, among the cards of the catalogue.
fn unlike(engine: &Engine) -> Result<Vec<Card>, String> {
    let measure = first_measure(engine)?;
    let book = Filter::new(label("book"), Cell::Topic(topic("book", 2)));
    let mut cards = vec![
        card(&measure, &[], days((2, 29), (2, 29)), &[])?,
        card(&measure, &[], whole(), &[])?,
        card(&measure, &[], whole(), &[book])?,
    ];
    cards.extend(every_card(engine, whole(), &[])?);
    Ok(cards)
}

async fn each_card_of_one_call_answers_as_it_does_alone([engine, _]: [Engine; 2]) -> Outcome {
    take(&engine, &sample()).await?;
    for together in unlike(&engine)?.chunks(MOST_CARDS) {
        let got = ask(&engine, mine(), together).await?;
        for (one, got) in together.iter().zip(got) {
            let alone = ask(&engine, mine(), std::slice::from_ref(one)).await?;
            equal(&vec![got], &alone, &format!("{one:?} among others"))?;
        }
    }
    Ok(())
}

async fn a_card_of_two_splits_has_a_column_for_each([engine, _]: [Engine; 2]) -> Outcome {
    take(&engine, &sample()).await?;
    for measure in engine.catalogue() {
        let Some(pair) = measure.splits.get(..2) else {
            continue;
        };
        let asked = card(&measure, pair, whole(), &[])?;
        let got = ask(&engine, mine(), std::slice::from_ref(&asked)).await?;
        let table = got.first().and_then(|got| got.as_ref().ok());
        let fitting = table.is_some_and(|table| fits(&asked, &measure, table));
        hold(fitting, &format!("{asked:?} gave {got:?}"))?;
    }
    Ok(())
}
